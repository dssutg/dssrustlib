# xz test fixtures

These small fixtures were generated locally with the system `xz` utility so the
format, checks, filters, concatenation, and hostile-input tests remain
self-contained:

- `empty.xz`: 32-byte empty stream used for exact encoder output.
- `text_plain.bin` / `text_*.xz`: 3,000-byte text plaintext encoded with CRC32,
  CRC64, SHA-256, no check, and the Delta filter (distance 4).
- `code_plain.bin` / `code_*.xz`: 4,096-byte synthetic code plaintext encoded with
  x86, ARM64, PowerPC (start offset 4), and a chained Delta/x86/ARM64 filter
  chain.
- `concat_padding.xz`: the text and code streams concatenated with stream
  padding.

Crafted streams live in `xz_hostile_test.rs` alongside these generated fixtures.
