# AGENTS.md (binobj)

## What this is

A reflection-based binary serializer in the spirit of Go's `encoding/gob`. Types
are described on the wire the first time they are used; every later value refers
to its type by index, so a type is never resent. Reads and writes share no code:
the wire format is fully specified in `SPEC.md`, and the decoder is a reader that
does not peek at the encoder.

Two independent decode surfaces:

- **Typed**: `unmarshal`/`decode` reflect the destination's Odin type and check
  every transmitted value against it. Intended for schema-and-schema round trips.
- **Dynamic**: `unmarshal_value`/`decode_next` return a `Value` union tree built
  purely from the stream's descriptors, with `destroy_value` as the destructor.

## File layout

- `binobj.odin` — wire kinds (`Wire_Kind`, `WIRE_KIND_MAX`), `Options`/`default_options`,
  the `Error` union, stream constants (`MAGIC`, `FORMAT_VERSION`).
- `varint.odin` — LEB128 uvarint / zig-zag svarint, `clone_string`/`clone_bytes`
  (string_data helpers), the envvar constants `MAX_VARINT_BYTES`/`MAX_COUNT`.
- `writer.odin` / `reader.odin` — growable buffer (`Writer`) and cursor (`Reader`),
  raw byte access, `read_count` (bounds a length against bytes remaining).
- `api.odin` — `encoder_init`/`encode`/`take_stream`, `decoder_init`/`decode`/
  `decode_next`/`at_end`, the `Decoder` (incl. the rollback list) and its
  entry points, and the `read_value` dynamic Value path (`read_struct`,
  `read_map`, `read_variant`).
- `encode.odin` — `encode_value` (reflection driver for every wire kind), the
  byte-level `put_integer`/`put_float`/`load_bits`, and the encoding of `rawptr`.
- `decode.odin` — `decode_value` (typed driver), `decode_struct` (name-matched
  field reconciliation), `decode_sequence`/`decode_run` (slice and dynamic-array
  runs, allocated through runtime constructors), `decode_map`, `skip_value`.
- `store.odin` — `store_string`/`store_bytes`/`store_integer`/`store_bool`, the
  runtime-header helpers (`slice_storage`, `as_dynamic_array`, `as_string`,
  `as_cstring`, `as_bytes`, `as_pointer`), `allocate_pointee`.
- `descriptor.odin` — `write_description`/`read_description` (the exact wire
  field order), `read_table`.
- `wire.odin` — the shared `Type_Table` (descriptor + runtime-type index), builds
  `Wire_Type` from Odin type infos (`build_struct`, `build_union_variants`,
  `release_fields`, `free_description`), and persists it across messages.
- `value.odin` — `Value` and its variants, `value_kind`/`value_is_nil`/
  `value_equal`/`value_to_string`, `clone_value`, `destroy_value`.
- `alias.odin` — `Type_Info` aliases and the `as_*` raw-header accessors shared
  by encode and decode; keep the namespace flat (no methods in Odin).
- `binobj_test.odin` — 43 tests; leak-checked via `mem.Tracking_Allocator`.

## Type quirks and invariants

- **No identities, no cycles, by design.** Pointers transmit *values*: a
  presence byte then a full copy. `destroy_value`/rollback therefore free plain
  trees; `Value` shares no nodes and `clone_value` is a deep copy.
- **`any` is refused.** A stream has to say what a value is; boxing type
  `any` has no wire shape. `test_value_variants` checks the resulting
  `Unsupported_Type_Error{name = "Any"}`.
- **`rawptr` is a `.Int` with `size_bits = 0`.** It travels as an unsigned 64-bit
  int; the typed decoder only accepts it into a destination pointer without an
  element. Signed travels illegal; see `store_integer`.
- **Structs match by name, never position.** A transmitted field with no
  destination home is `Unknown_Field_Error` (unless `skip_unknown_fields`); a
  pre-set, untransmitted, non-zero destination field is `Missing_Field_Error`
  (no silent merge); a missing zero field silently stays zero. `read_struct`
  builds `Struct_Value` with exact-size slices filled by index, in transmitted
  order.
- **Slices are zeroed before fill, allocated through the runtime's own writers.**
  `decode_sequence` uses `runtime._make_aligned_type_erased` /
  `runtime._make_dynamic_array_len_cap` so the destination's header records the
  right allocator and size, then zeros each element (a `string` in a partially
  filled run must not look set). A zero-length run decodes to `nil`.
- **`cstring` is an 8-byte pointer** (not a `{data,len}` header) in this
  compiler. Decoding makes an owned, NUL-terminated copy in a `len+1` block;
  `len(cstring)` reads to the terminator.
- **Complex/quaternion encode as component reads**, `component_count(kind)` = 2
  and 4, each `size_bits/8` bytes; never step a byte-sized loop over a
  multi-byte component or you over-read into the next field.
- **Decoded ownership** (see `SPEC.md`): caller frees with
  `runtime.delete_string/cstring/slice(_, allocator)`; a `[dynamic]` frees with
  plain `delete` (it records its allocator). Plain `delete` on a string/slice
  would free with `context.allocator` and brake a tracking-allocator test.

### Failure rollback

The `Decoder.rollback` list (`Alloc_Record{block, size, allocator}`) is the
contract for partial decodes: every block a decode places in its destination is
recorded, `release_rollback` frees them all on any error, `clear_rollback` is
called at the start of each message, and `decoder_destroy` only clears (the last
successful message's blocks belong to the caller). **A failed decode leaves the
destination dangling — never read, release, or repair it.** Two consequences when
touching this code:

- A store proc that allocates must call `record_list_alloc(rollback, allocator,
  block, size)` with the exact requested size, or its block escapes the rollback
  (that is how the truncated-stream leak was caught).
- The `Value` path records *every* allocation (`read_value`'s own string/bytes
  clones, list blocks, struct name/value blocks, pointer and variant boxes, map
  key clones); a discarded pair or box is **not** also freed inline, or
  `release_rollback` double-frees it.

## Testing

```bash
odin test binobj            # typecheck + all 43 tests, zero leaks expected
odin test binobj -define:ODIN_TEST_NAMES=binobj.test_string_round_trip
```

- Every test but `test_matrix_normalizes_to_array` and the pure schema tests is
  a leak test on a `mem.Tracking_Allocator`; `expect_no_leaks` in the `defer`
  fails the suite on any un-freed block.
- The failing-fixture traps to remember: `test_invalid_type_id_reported` must
  varint-encode kind `WIRE_KIND_MAX+1` (a bare `0xFF` is a multi-byte varint and
  reads EOF); `test_schema_evolution_added_field` only tolerates an *unsent*
  field that arrives zero, and asserts the merge-refusal for a pre-set one;
  `test_matrix_normalizes_to_array` relies on Odin's column-major memory layout,
  so the "row-major" literal is written column-wise to arrive in flat order.
- `test_truncated_stream_rejected` cuts a stream at every byte and demands an
  error; classically exercised the rollback freeing a decoded name that the test
  was not allowed to `destroy_nested` afterwards.