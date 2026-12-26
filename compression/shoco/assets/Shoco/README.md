# Shoco test document

This document is a sample text used to verify short-string compression and
decompression. It contains ordinary English prose, repeated words, punctuation,
line breaks, and a small amount of technical vocabulary so the default model is
exercised across common character sequences.

Shoco packs the most frequent character runs into compact one, two, or four
byte tokens. Text that the model does not pack is emitted literally, and
non-ASCII bytes are preceded by a zero sentinel so a compressed stream remains
self-delimiting. The format is intended for short strings rather than general
purpose file compression, and its main use is to reduce the size of small
identifiers and labels while keeping decompression simple and fast.

The test suite compares both directions of the round trip. Compressing the
normalized document must produce exactly the golden bytes stored beside this
file, and decompressing those bytes must recover the document byte for byte.
Truncated streams must be rejected with the appropriate short-stream error
instead of returning partial data.

## Sample vocabulary

alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu nu xi
omicron pi rho sigma tau upsilon phi chi psi omega. The quick brown fox jumps
over the lazy dog while the five boxing wizards jump quickly. Pack my box with
five dozen liquor jugs. How vexingly quick daft zebras jump. Sphinx of black
quartz, judge my vow. The job requires extra pluck and zeal from every young
wage earner.

Compression models work best when the input resembles the text used to train
them. This sample mixes short common words with longer technical terms and
keeps the formatting simple so repeated fragments and punctuation are easy to
observe in the encoded output. The golden file is generated with the default
model and should be updated only when the model or the compression format is
intentionally changed.

Additional paragraphs provide enough material for stream-boundary checks,
buffer-size checks, and shortest-pack checks without relying on any external
corpus. Each sentence is ordinary text, and the document has no binary data or
locale-specific characters. The result is a stable, self-contained fixture
that builds and tests cleanly in every environment.
