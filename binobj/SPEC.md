# binobj wire format (SPEC.md)

`binobj` is a reflection-based binary serializer in the spirit of Go's `encoding/gob`.
A writer and a reader share nothing at runtime: every type is described on the
wire the first time it is used, and values refer to their types by a monotonically
growing index, so a type is never sent twice.

All multi-byte quantities on the wire are little-endian. Lengths and counts are
`uvarint` (LEB128). Signed integers are zig-zag encoded (`svarint`) so small
magnitudes stay short. Floats travel as their raw IEEE-754 bit patterns,
normalized to little-endian, at their exact width (`f16` = 2 bytes, `f32` = 4,
`f64` = 8).

`MAGIC :: "BOBJ"` and `FORMAT_VERSION :: u64(1)` open every stream. Nothing in
this document may change without incrementing `FORMAT_VERSION`; the descriptor
field order is load-bearing and is documented in `descriptor.odin` next to
`write_description`.

## Layout of a stream

```
stream     := magic version message* EOF
magic      := "BOBJ"              (4 raw bytes)
version    := uvarint             (1)
message    := descriptor* type_id value
descriptor := uvarint kind, then a kind payload (below)
type_id    := uvarint             (index of this message's top-level type)
value      := kind-specific encoding (below)
```

A second message of the same type resends no descriptor: the reader's type table
persists across messages, and `descriptor*` carries only types added since the
previous message. A type whose index is referenced after its descriptor may be a
gap in the table only while a descriptor is still being built (recursive types);
the encoding of a *value* never references a gap.

`read_count` bounds every length against both an absolute maximum and the bytes
remaining in the stream, so a corrupt varint can never request a huge allocation.

## Wire kinds and their descriptors

Each descriptor is a `uvarint` kind code (`Wire_Kind`) followed by a payload:

| Kind | Payload | Value encoding |
|------|---------|----------------|
| `.Bool` | none | one byte, `0` or `1` |
| `.Int` | `size_bits` (uvarint), `signed` (1 byte), `big_endian` (1 byte) | zig-zag varint; `size_bits = 0` means `rawptr`, transmitted as a 64-bit unsigned int |
| `.Float` | `size_bits`, `signed`, `big_endian` | `size_bits/8` raw little-endian bytes |
| `.Complex` | `size_bits`, `signed`, `big_endian` | two `.Float` values, real first, each `size_bits/8` bytes |
| `.Quaternion` | `size_bits`, `signed`, `big_endian` | four `.Float` values (w, x, y, z), each `size_bits/8` bytes |
| `.String` | `is_cstring` (1 byte) | length varint, then the UTF-8 bytes verbatim |
| `.Bytes` | none | length varint, then the raw bytes verbatim |
| `.Array` | `count`, `elem` | `count` elements in memory order (no padding) |
| `.Slice` | `elem` | length varint, then that many elements |
| `.Dynamic_Array` | `elem` | as `.Slice` |
| `.Fixed_Capacity_Dynamic_Array` | `count`, `elem` | `count` is the wire capacity; the *transmitted* length is the value's own length varint, then elements |
| `.Map` | `key`, `val` | length varint, then that many `(key, value)` pairs; order is unspecified |
| `.Struct` | `count`, then per field: name length, name bytes, field type index | field-count varint, then `(field-delta, value)` pairs |
| `.Pointer` | `elem` | one presence byte (`1` present / `0` nil); when present, the pointee's value follows |
| `.Variant` | `count`, `no_nil` (1 byte), then `count` type indices | one byte: `1` when the nil variant, else `0`, then a variant-index varint and that variant's value |
| `.Enum` | `elem` (the backing integer's type) | exactly the backing integer as a `.Int` |
| `.Bit_Set` | `size_bits`, `elem` (the enumerator type) | one unsigned varint of the loaded bits |

`WIRE_KIND_MAX :: 17`. A descriptor naming anything larger is a corrupt or
future stream and is rejected as `Invalid_Format_Error` rather than guessed at;
keep it in step with the last enumerator of `Wire_Kind`.

### Structs reconcile by name

A struct value is written as `field_count`, then for each transmitted field a
`field_delta` (the number of declaration positions since the previous field,
first delta at least 1) followed by that field's value. `Options.skip_zero_fields`
(on by default) omits fields whose value equals the zero value of their type.

On decode the destination field is found *by name*, never by position or delta
count. Consequences:

- A field the writer did not send arrives as the destination's zero value.
- A field the writer sent that the destination does not have is
  `Unknown_Field_Error` unless `Options.skip_unknown_fields` is set, in which
  case the value is skipped and the cursor stays correct.
- A destination field that was pre-set to a non-zero value and was not sent
  implies a silent merge, so it is a `Missing_Field_Error` naming that field.
- Zero-field names are omitted only by the skip-zero option; names are always
  transmitted for the fields that are. A decoded `Struct_Value` therefore lists
  only the transmitted fields, in transmitted order.

### Type normalization

Every Odin type maps to one wire kind. The normalizations that matter:

- `matrix`, SIMD vectors and fixed arrays all collapse to `.Array`; a matrix is
  scanned in memory order, which is column-major for Odin matrices, and the flat
  wire order is what a `[N]f32` destination receives.
- `[]u8` and `[dynamic]u8` are `.Bytes`, never `.Slice`, so byte blobs cost one
  length prefix on the wire regardless of size.
- `rawptr` is a `.Int` with `size_bits = 0`, carried as a 64-bit unsigned int.
- Any pointer transmits by value: nil is a presence byte, and a present pointee
  is fully copied. There is no identity and no cycle support.
- `any` is not transmittable — a stream must say what a value is — and is
  refused with `Unsupported_Type_Error{name = "Any"}`.
- An Odin `map` shape is refused on a concrete destination (`Unsupported_Type_Error{name = "Map"}`);
  maps only decode through the dynamic `Value` path as a list of `Map_Entry`.

## Ownership

Everything a decode allocates comes from the allocator passed to `unmarshal` /
`decoder_init`, and the caller owns the result:

- decoded `string` → `runtime.delete_string(s, allocator)`
- decoded `cstring` → `runtime.delete_cstring(cs, allocator)`
- decoded slice / byte blob → `runtime.delete_slice(sl, allocator)`
- decoded dynamic array → `delete(map_or_array)` (a `[dynamic]` records its own
  allocator, so plain `delete` is correct)
- a `Value` tree → `destroy_value(&v, allocator)`

Plain `delete` on a `string` or a slice frees with `context.allocator`, so it
would corrupt the tracking in a leak-checked allocator: always name the
allocator for rows 1–3.

**A failed decode leaves the destination garbage and hands over nothing.** The
`Decoder` keeps a live rollback list of every block a decode places in its
destination; on any error it frees those blocks, then clears the list. The
destination's string/slice fields now dangle and must not be read, released, or
have been relied on. On success the list is abandoned (a subsequent `decode`
clears it) and ownership transfers to the caller exactly as above.

## Errors

`Error` is a union of the documented errors — `Bad_Magic_Error`,
`Bad_Version_Error`, `Invalid_Format_Error`, `Unexpected_EOF_Error`,
`Unknown_Type_Error`, `Unsupported_Type_Error`, `Type_Mismatch_Error`,
`Out_Of_Range_Error`, `Unknown_Field_Error`, `Missing_Field_Error` — plus
`runtime.Allocator_Error` (forwarded unwrapped) and `io.Error`. Compare it with
`nil`; this compiler rejects `#shared_nil` on a union with payloads.

## Public surface

Encode:

```odin
e := binobj.encoder_init(allocator)          // streaming writer
binobj.encode(&e, value)                     // one value per call
data := binobj.take_stream(&e)               // finished stream; resets e
binobj.destroy_encoder(&e)

data, err := binobj.marshal(value, allocator) // one-shot encode
```

Decode:

```odin
d := binobj.decoder_init(data, allocator, default_options())
binobj.decode(&d, &dst)                       // typed next message
value, err := binobj.decode_next(&d)          // dynamic next message
binobj.at_end(&d)
binobj.decoder_destroy(&d)

binobj.unmarshal(data, &dst, allocator)        // one-shot typed
value, err := binobj.unmarshal_value(data, allocator) // one-shot dynamic
```

Value helpers: `value_kind`, `value_is_nil`, `value_to_string`, `value_equal`,
`clone_value`, `destroy_value`.