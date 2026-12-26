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
field order is load-bearing and is documented in `descriptor.rs` next to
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

Every source type maps to one wire kind. The normalizations that matter:

- `matrix`, SIMD vectors and fixed arrays all collapse to `.Array`; a matrix is
  scanned in memory order, which is column-major for a matrix, and the flat
  wire order is what a `[N]f32` destination receives.
- Byte slices (`&[u8]`) and growable byte arrays (`Vec<u8>`) are `.Bytes`, never
  `.Slice`, so byte blobs cost one
  length prefix on the wire regardless of size.
- `rawptr` is a `.Int` with `size_bits = 0`, carried as a 64-bit unsigned int.
- Any pointer transmits by value: nil is a presence byte, and a present pointee
  is fully copied. There is no identity and no cycle support.
- A dynamically typed value is not transmittable — a stream must say what a
  value is — and is refused with `Unsupported_Type_Error { name: "Any" }`.
- A map shape is refused on a concrete destination (`Unsupported_Type_Error { name: "Map" }`);
  maps only decode through the dynamic `Value` path as a list of `Map_Entry`.

## Ownership

The typed decode path writes raw blocks into the destination and books each one
on the `Decoder`'s rollback list with its `(size, align)`. On any error the
decode calls `release_rollback`, which frees those blocks and clears the list; on
success the list is abandoned (a subsequent `decode` clears it) and the caller
owns each block, releasing it with the layout the rollback record carried.
Managed decode (`unmarshal_value`/`decode_next`) returns a `Value` tree that owns
its memory and drops as a whole; `destroy_value` is the explicit destructor.

**A failed typed decode hands over nothing.** Because the rollback list frees
every block the decode placed in the destination, any string/slice field it had
written dangles after the error; do not read or release the destination.

## Errors

`Error` is an enum of the documented errors — `Bad_Magic_Error`,
`Bad_Version_Error`, `Invalid_Format_Error`, `Unexpected_EOF_Error`,
`Unknown_Type_Error`, `Unsupported_Type_Error`, `Type_Mismatch_Error`,
`Out_Of_Range_Error`, `Unknown_Field_Error`, `Missing_Field_Error` — plus
allocator and IO variants. Every fallible entry point returns
`Result<T, Error>`; `Err` is the error, `Ok` is the success path.

## Public surface

Encode:

```rust
let mut e = binobj::encoder_init();              // streaming writer
binobj::encode(&mut e, value, &info)?;           // one value per call
let data = binobj::take_stream(&mut e);          // finished stream; resets e

let data = binobj::marshal(value, &info)?;       // one-shot encode
```

Decode:

```rust
let mut d = binobj::decoder_init(data, binobj::default_options());
binobj::decode(&mut d, dst, &info)?;             // typed next message
let value = binobj::decode_next(&mut d)?;        // dynamic next message
binobj::at_end(&d);

binobj::unmarshal(data, dst, &info)?;            // one-shot typed
let value = binobj::unmarshal_value(data)?;      // one-shot dynamic
```

`value`/`dst` are raw pointers to the value's storage, and `info` is the
mirrored `alias::Type_Info` record (`Rc<Type_Info>`) that describes it — the pair
that a compile-time type parameter would supply in a language with runtime
reflection.

Value helpers: `value_kind`, `value_is_nil`, `value_to_string`, `value_equal`,
`clone_value`, `destroy_value`.
