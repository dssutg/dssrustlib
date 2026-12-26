# dssrustlib

**Massive zero-dependency, batteries-included library for Rust.**

Built for people who are sick of Cargo cult: no transitive dependency tree, no
framework lock-in, no build ceremony. Pick any of the 112 independent crates you
need — each uses only the Rust standard library and is game-dev ready. From math,
geometry and image codecs to crypto, archives, compression, text, time, CLI and
SDL3 bindings, this library gives you production-oriented building blocks without
dragging in an ecosystem of dependencies.

## Feature showcase

- **Game dev ready:** 2D/3D math, linear algebra, AABB collision, spatial grids, octrees, rectangle packing, tilemaps, DXT texture compression, PNG/JPEG/QOI/TGA/BMP/BNG/Netpbm codecs, frame pacing, and SDL3 bindings.
- **Crypto and security:** AES, ChaCha20, authenticated encryption, hashes, MACs, HKDF/PBKDF2/Argon2id, RSA, ECDSA, Ed25519, X25519/X448, Ristretto255, ML-KEM, ML-DSA, X.509, TLS 1.3, Noise, and SipHash.
- **Compression and archives:** Deflate, gzip, zlib, bzip2, LZ4, LZMA, xz, PPMd, shoco, stream filters, ZIP, TAR and 7z.
- **Text and encoding:** regex, diffing, Unicode classification/folding/graphemes, BNF, CSV, XML, CBOR, JSONC, INI, key/value config, ASN.1, PEM, Base32/64, hex, UUID, varint, entity tables and HxA.
- **Data and memory:** virtual-memory arena, TLSF allocator, object pool, LRU cache, B-tree, binary serialization, and growable byte builders.
- **System and CLI:** typed flags, ANSI terminal helpers, logging, Gregorian datetime arithmetic, time zones, ISO-8601/RFC-3339, and frame/clock utilities.
- **Zero dependency policy:** no external Cargo dependencies and no coupling between workspace crates — every crate is standalone.

## Crates

Crates are organised by category. When a category and crate share the same name,
the crate lives directly in the category directory (`terminal/`, `image/`).

| Category | Crates | Purpose |
|----------|--------|---------|
| `archive/` | 3 | Archive containers and extract/update support. |
| `compression/` | 11 | Compression codecs, stream filters and decompressors. |
| `crypto/` | 38 | Hashes, MACs, KDFs, ciphers, curves, signatures, PQC, TLS and X.509. |
| `data/` | 7 | Memory management, data structures and binary serialization. |
| `encoding/` | 15 | Text, binary and network data encodings and formats. |
| `graphics/` | 4 | Colour types, texture compression, tilemaps and SDL3 bindings. |
| `image/` | 8 | Shared image types and image codecs. |
| `math/` | 12 | Geometry, numerics, linear algebra, procedural generation and RNGs. |
| `system/` | 4 | CLI parsing, time/date support, frame pacing and logging. |
| `terminal/` | 2 | Terminal capability queries and ANSI escape helpers. |
| `text/` | 7 | Parsing, diffing, regular expressions, editing and Unicode. |
| `util/` | 1 | General-purpose utility helpers. |

### Crate index

#### `archive/`

| Crate | Description |
|-------|-------------|
| `sevenz` | 7z archive reader, writer and updater with solid blocks, filters, codecs, encryption, SFX and VFS access. |
| `tar` | Tar reader and writer (v7, ustar, pax, GNU): long names, pax records, GNU/pax sparse files, gzip/bzip2/LZ4/LZMA/lzip/XZ compression, and deterministic/directory writing. |
| `zip` | ZIP reader, writer and updater (Store, Deflate/Deflate64, BZip2, LZMA, PPMd, XZ and legacy Shrink/Reduce/Implode; ZipCrypto and WinZip AES): ZIP64, data descriptors, metadata and safe updates. |

#### `compression/`

| Crate | Description |
|-------|-------------|
| `bzip2` | BZip2 compressor and decompressor derived from libbzip2, with streaming reader/writer, concatenated streams, and progress/limit options. |
| `deflate` | Raw Deflate, zlib and gzip compression/inflation plus Deflate64, streaming writers/readers, and an optimal DP encoder. |
| `filters` | Reversible BCJ branch converters, Delta, byte-swap and four-stream BCJ2 filters with one-shot and streaming APIs. |
| `gzip` | Small gzip unpacker forwarding to an inlined Deflate implementation. |
| `lz4` | LZ4 block and frame compressor/decompressor with block checksums, content checksum/size, dictionaries, skippable and legacy frames, and streaming readers/writers. |
| `lzma` | LZMA and LZMA2 encoder/decoder plus `.lzma`, raw LZMA/LZMA2 and lzip containers, with one-shot and streaming APIs. |
| `pkzip_legacy` | PKZIP legacy decoders: Shrink (1), Reduce (2-5) and Implode (6), with one-shot and streaming APIs. |
| `ppmd` | PPMd var.H and var.I compression and decompression with one-shot, writer and reader APIs. |
| `shoco` | Short-string compression using Christian Schramm's shoco and its English word model. |
| `xz` | `.xz` container encoder/decoder built on LZMA2 with Delta/branch filters, CRC32/CRC64/SHA-256 checks, concatenated streams, and index-based random access. |
| `zlib` | Raw Deflate and zlib stream inflation. |

#### `crypto/`

| Crate | Description |
|-------|-------------|
| `aead` | Authenticated encryption for AES-GCM, ChaCha20-Poly1305/XChaCha20-Poly1305, AEGIS and Deoxys-II with one-shot and context interfaces. |
| `aegis` | AEGIS-128L and AEGIS-256 authenticated encryption with 128/256-bit tags. |
| `aes` | AES block cipher with ECB, CTR and GCM modes and a portable bitsliced backend. |
| `argon2id` | Argon2id password hashing (RFC 9106) with RFC-recommended and OWASP parameter sets. |
| `blake2b` | BLAKE2b cryptographic hash (keyed and unkeyed) with incremental context. |
| `blake2s` | BLAKE2s cryptographic hash (keyed and unkeyed) with incremental context. |
| `cert_store` | Trusted root certificate store: DER/PEM loading and X.509 server-chain verification with inlined X.509 and PEM support. |
| `chacha20` | ChaCha20 and XChaCha20 stream ciphers with 96-bit IETF and 192-bit XChaCha nonces. |
| `chacha20poly1305` | ChaCha20-Poly1305 and XChaCha20-Poly1305 authenticated encryption (RFC 8439). |
| `deoxysii` | Deoxys-II-256 nonce-misuse-resistant authenticated encryption. |
| `ecdh` | Elliptic-curve Diffie-Hellman over secp256r1, secp384r1, X25519 and X448. |
| `ecdsa` | ECDSA over secp256r1/secp384r1: key generation, raw and ASN.1 DER signing/verification (RFC 6979), with the `_weierstrass` and fiat field backends inlined privately. |
| `ed25519` | `Ed25519` EdDSA signature algorithm: key generation/parsing, signing, and cofactored verification (RFC 8032). |
| `hash` | Non-cryptographic hashes: Adler-32, CRC-16/32/64, DJB2, FNV, Jenkins, Murmur2/3, SDBM, Ginger, and xxHash (XXH32/64, XXH3 64/128, streaming). |
| `hkdf` | HMAC-based Extract-and-Expand Key Derivation Function (RFC 5869) with all hash algorithms inlined privately. |
| `hmac` | HMAC message authentication with all hash algorithm variants inlined privately. |
| `keccak` | Legacy Keccak-224/256/384/512 hash family (pre-SHA-3 padding). |
| `kmac` | KMAC128/KMAC256 message authentication code (NIST SP 800-185) over cSHAKE. |
| `md5` | Legacy MD5 hash algorithm (insecure; for legacy interoperability only) with incremental update, clone, and reset. |
| `mldsa` | ML-DSA (FIPS 204) post-quantum digital signatures at 44/65/87 levels. |
| `mlkem` | ML-KEM (FIPS 203) post-quantum key encapsulation at 512/768/1024 levels. |
| `noise` | Noise Protocol Framework (revision 34) handshake and transport cipher states with all supported handshake/PSK patterns and inlined crypto primitives. |
| `pbkdf2` | PBKDF2 password-based key derivation (RFC 2898/8018) with all hash algorithms inlined privately. |
| `poly1305` | Poly1305 one-time authenticator (RFC 8439) with portable field arithmetic. |
| `ristretto255` | Ristretto255 prime-order group (RFC 9496) with canonical encoding, one-way map and group/scalar arithmetic. |
| `rsa` | RSA cryptosystem: key generation, PKCS#1 v1.5 and PSS signatures, OAEP encryption/decryption, and TLS premaster-secret decryption. |
| `sha1` | Legacy SHA-1 hash algorithm (insecure; for legacy interoperability only), portable implementation. |
| `sha2` | SHA-2 family (SHA-224/256/384/512/512-256) hash contexts and one-shot helpers. |
| `sha3` | SHA3 family (SHA3-224/256/384/512) sponge hash contexts and one-shot helpers. |
| `shake` | SHAKE128/256 and cSHAKE128/256 extendable-output functions (FIPS 202 / SP 800-185). |
| `siphash` | SipHash-1-3, SipHash-2-4, and SipHash-4-8 keyed hashing (MAC) with incremental context and verify helpers. |
| `sm3` | SM3 cryptographic hash algorithm (Chinese national standard / draft-sca-cfrg-sm3). |
| `tls` | TLS 1.3 client handshake, record encryption/decryption (AES-GCM, ChaCha20-Poly1305), key schedule, X25519/X448/P-256/P-384/ML-KEM-768 key shares, and inlined X.509/cert_store verification. |
| `tuplehash` | TupleHash and TupleHashXOF (NIST SP 800-185) tuple hashing over the cSHAKE core. |
| `turboshake` | TurboSHAKE128/256 extendable-output functions with configurable domain separation (RFC 9861). |
| `x25519` | `X25519` (curve25519) Elliptic-Curve Diffie-Hellman scalar multiplication and basepoint multiplication (RFC 7748). |
| `x448` | `X448` (curve448) Elliptic-Curve Diffie-Hellman scalar multiplication and basepoint multiplication (RFC 7748). |
| `x509` | X.509 v3 certificate parsing, DER marshalling, hostname/signature verification (RSA PKCS#1/PSS, ECDSA P-256/P-384, Ed25519), and chain validation with name constraints. |

#### `data/`

| Crate | Description |
|-------|-------------|
| `arena` | Virtual-memory bump arena: reserves a large address range up front, commits pages on demand, and supports POSIX and Windows with no dependencies. |
| `binary_builder` | Growable byte buffer for binary resources — headers, strings, little-endian numbers, raw structs — with in-place patching of reserved offsets. |
| `binobj` | Reflection-based binary serialization in the spirit of Go's `gob`: typed `marshal`/`unmarshal`, a dynamic, typed-by-the-stream `Value` decode, and schema evolution by field name. |
| `btree` | In-memory B-Tree with reference-counted nodes, copy-on-write cloning, and free-list recycling. |
| `lru` | Least-recently-used (LRU) cache with capacity-bounded insertion, recency refresh, eviction and removal callbacks. |
| `pool` | Thread-safe object pool backed by a lazily committed arena with an intrusive free list, stable handles and live counters. |
| `tlsf` | Two-Level Segregated Fit (TLSF) memory allocator with O(1) alloc/free, pool growth, resize, statistics and fragmentation accounting. |

#### `encoding/`

| Crate | Description |
|-------|-------------|
| `asn1` | Strict DER reader and writer for PKIX ASN.1, including OID/time handling and canonical SET OF ordering. |
| `base32` | RFC 4648 Base32 encoding/decoding with standard and Extended Hex alphabets, validation and streaming writers. |
| `base64` | RFC 4648 Base64 and Base64url encoding/decoding with padded/raw modes, validation and streaming writers. |
| `cbor` | CBOR (RFC 8949) encoder/decoder with diagnostic notation, JSON conversion, big integers and tags, plus typed marshal/unmarshal traits. |
| `csv` | RFC 4180 CSV reader and writer with streaming, comments, custom delimiters, lazy quotes, and configurable field counts. |
| `entity` | XML/HTML entity encoding/decoding, character references, HTML escaping/unescaping, and URL percent encoding/decoding. |
| `hex` | Lowercase and uppercase hex encoding/decoding with buffer and writer APIs. |
| `hxa` | Reader and writer for Eskil Steenberg's HxA 3D asset interchange format: metadata, geometry layer stacks, and image buffers. |
| `ini` | Reader and writer for `key = value` INI sections with quoting, comments, key folding, and empty-section retention. |
| `jsonc` | Strip `//` and `/* */` comments from JSON before parsing. |
| `kvcfg` | Parser and serializer for a simple `key = value` config format with comments. |
| `pem` | RFC 7468 PEM block encoder/decoder with labels, CRLF/CR/LF handling and base64 support. |
| `uuid` | RFC 4122/9562 UUID generation (v1/v3/v4/v5/v6/v7/v8), parsing, formatting, timestamp and node/clock-sequence accessors. |
| `varint` | LEB128 unsigned and signed variable-length integer encoding and decoding. |
| `xml` | XML 1.0 parser and debug printer with entities, CDATA, comments, processing instructions, whitespace options, and well-formedness diagnostics. |

Also contains `encoding/json/`, the separate `tinyjson` crate (JSON parser,
printer/formatting tool and path selector). It has its own `Cargo.toml` and
is intentionally excluded from the root workspace.

#### `graphics/`

| Crate | Description |
|-------|-------------|
| `colors` | RGB, RGBA, CMYK, HSL/HSV color types with conversions and basic filters (grayscale, sepia, alpha blend). |
| `dxt` | DXT1/DXT5/BC4/BC5 4x4 block compressors. Pure Rust rewrite of [stb_dxt.h](https://github.com/nothings/stb). |
| `sdl3` | No SDL libraries are bundled or linked; consumers link/load SDL3 separately. |
| `tilemap` | Tile-map camera math (isometric + top-down): projection/unprojection, camera focus/zoom (configurable), and viewport tile culling. |

#### `image/`

| Crate | Description |
|-------|-------------|
| `bmp` | Windows BMP decoder/encoder with OS/2, V3/V4/V5 headers, palettes, bitfields, RLE4/RLE8 and 24/32-bit pixels. |
| `bng` | BNG image decoder/encoder with prefix-code tables, YCoCg transform, median predictor and raw fallback. |
| `image` | General 2D image types, headers, option flags, error enums, format detection, and pixel helpers (blending, alpha conversion, grayscale expansion, palettes). |
| `jpeg` | JPEG reader/writer supporting baseline, extended, progressive and lossless DCT, 12-bit, arithmetic/hierarchical coding, multiple colour spaces, metadata, optimized Huffman and restart intervals. |
| `netpbm` | PBM, PGM, PPM, PAM and PFM image codecs. |
| `png` | PNG reader and writer (W3C PNG Third Edition, excluding APNG frames): all colour types, bit depths, Adam7 interlacing, metadata chunk helpers, colour-space resolution, and saving with chunk ordering, filter strategies, palette/low-bit output, and Deflate levels. |
| `qoi` | Quite OK Image (QOI) decoder and encoder. |
| `tga` | Targa (TGA) decoder/encoder with colour maps, run-length encoding and TGA 2.0 footer/extension metadata. |

#### `math/`

| Crate | Description |
|-------|-------------|
| `aabb` | Zero-allocation 2D/3D axis-aligned bounding box math: overlap tests, intersection volumes, MTV and depenetration, plus swept (CCD) collision. |
| `big` | Arbitrary precision integers and rationals: arithmetic, radix conversion, modular arithmetic, primality testing, and combinatorics. |
| `cmplx` | Complex number arithmetic and elementary functions for half-, single- and double-precision types. |
| `diamond_square` | Diamond-square terrain generation with configurable roughness, seeded `xoshiro256**` PRNG, and layer wrapping. |
| `ease` | Animation easing families (quadratic through bounce), closed-form inverses and a delta-time tween map. |
| `fixed` | Fixed-point rational numbers over integer backing types with conversion to/from `f64`, wrapping/saturating arithmetic, rounding, and decimal formatting. |
| `grid_buckets` | Generic 2D cell grid as a spatial index: handle-based objects occupy every cell of their rect, and a range query returns each one exactly once. |
| `linalg` | Linear algebra for 2D/3D/4D transforms: generic f16/f32/f64 vectors, matrices, quaternions, inverse/spline helpers, Euler conversions, swizzles and GLSL/HLSL math namespaces. |
| `math_noise` | OpenSimplex2 2D/3D/4D coherent noise with lattice orientation variants and deterministic vectors. |
| `octree` | Generic loose octree for 3D spatial partitioning: AABB/sphere/point/ray queries for culling, broad-phase, and picking. |
| `rand` | Random number generators (ChaCha8Rand, PCG64, xoshiro256**) and distributions. |
| `rect_pack` | Skyline rectangle bin-packer. Pure Rust rewrite of [stb_rect_pack.h](https://github.com/nothings/stb). |

#### `system/`

| Crate | Description |
|-------|-------------|
| `flags` | Command-line argument parser with descriptor schema, UNIX/GNU-style parsing, validation, usage output and colour palettes. |
| `frame_rater` | FPS/TPS measurement and frame limiting for game loops, with an injectable clock so pacing is testable without sleeping. |
| `logger` | Configurable leveled logger with optional file output, size-based log rotation, and a mockable filesystem seam. |
| `time` | Validated Gregorian datetime engine and arithmetic, ISO 8601/RFC 3339 parsing and formatting, TZif/POSIX timezone support, Stopwatch, duration helpers, clock helpers and time/date formatters. |

#### `terminal/`

| Crate | Description |
|-------|-------------|
| `ansi` | ANSI escape-code constants and SGR/colour/cursor-movement helpers. |
| `terminal` | Terminal attachment and window-size queries, environment-derived colour capability and safe termination-handler registration. |

#### `text/`

| Crate | Description |
|-------|-------------|
| `bnf` | Parser and serializer for BNF grammars: recursive-descent parsing into a typed tree, with canonical re-serialization. |
| `diff` | Sequence and text diffing: Myers, Minimal, Histogram and Ratcliff/Obershelp algorithms, pruning, compaction, indentation heuristic, edits/hunks/spans, and unified output with emphasis. |
| `filepos` | Maps byte offsets to human-readable line/column positions for parser error messages. |
| `i18n` | Internationalization basics — plural form dispatch and relative date formatting (English, Russian). |
| `regex` | Regular expressions: Pratt parser, AST optimizer, bytecode compiler, and threaded virtual machine with captures and iterators. |
| `textedit` | Multi-line text-editing state machine (cursor, selection, undo/redo). Pure Rust rewrite of [stb_textedit.h](https://github.com/nothings/stb), with the client text and layout backend supplied by the caller. |
| `unicode` | Unicode character classification, case mapping, case folding, grapheme cluster segmentation, display width and UTF-8 helpers. |

#### `util/`

| Crate | Description |
|-------|-------------|
| `utils` | Grab-bag: math, string ops, slice helpers, semver, strftime, vectors/matrices, geometry, ring buffer, fuzzy search, and more. |

## GitHub topics / tags

`rust`, `rust-library`, `game-development`, `gamedev`, `game-dev-ready`,
`zero-dependencies`, `zero-dependency`, `batteries-included`, `cryptography`,
`compression`, `archive`, `image-codecs`, `regex`, `unicode`, `linear-algebra`,
`math`, `sdl3`, `data-structures`, `serialization`, `cli`

## Requirements

- A Rust toolchain with Cargo (edition 2021)
- No external Cargo dependencies — crates use only the Rust standard library.
- Some crates expose platform/C FFI (`terminal`, `sdl3`); the relevant safety and
  linking requirements are documented in each crate.
- `graphics/sdl3` contains raw SDL3/SDL_image/SDL_mixer/SDL_net/SDL_ttf bindings but
  bundles no SDL libraries and does not link SDL3 by default. It builds and its tests
  pass without SDL3 installed; consumers must link or dynamically load SDL3 themselves.

## Usage

Add a crate to your project as a path dependency. Package names are unchanged by
the category layout, but the path includes the category directory:

```toml
[dependencies]
btree = { path = "path/to/dssrustlib/data/btree" }
sha2 = { path = "path/to/dssrustlib/crypto/sha2" }
diff = { path = "path/to/dssrustlib/text/diff" }
utils = { path = "path/to/dssrustlib/util/utils" }
```

## Documentation

Generate API documentation for every crate plus a local landing page:

```bash
./scripts/docs
# open target/doc/index.html (or $CARGO_TARGET_DIR/doc/index.html)
```

CI runs on every push and pull request in `.github/workflows/ci.yml`. The
`Docs` workflow (`.github/workflows/docs.yml`) builds the same documentation and
deploys it to GitHub Pages on pushes to `main` (enable GitHub Pages with
"GitHub Actions" as the source in the repository settings).

## Testing

```bash
cargo test --workspace          # every crate in the workspace
cargo test -p btree             # one crate by package name
cargo test -p diff test_myers   # tests matching a substring
cargo check --workspace         # typecheck only
cargo fmt --all                 # format the workspace
```

Every crate keeps its tests inside `src/` as `#[cfg(test)]` modules next to the
code they exercise. Run `cargo fmt` before committing.

## License

Dual-licensed under your choice of the MIT License or the Unlicense (public
domain) — see [LICENSE](LICENSE).

Third-party materials retain their original attribution and license notices in
their crate directories. See [ATTRIBUTIONS.md](ATTRIBUTIONS.md) for the full
upstream origins, copyright notices, public-domain acknowledgements, and
license texts, including `data/btree`, `compression/bzip2`,
`compression/{deflate,gzip,zlib}` (zlib-ng notices), `graphics/dxt`,
`math/rect_pack`, `text/textedit`, `data/tlsf`, `encoding/entity`, and
`graphics/sdl3` (SDL zlib license plus SDL_image, SDL_mixer, SDL_net and SDL_ttf
notice files). `graphics/sdl3` bundles no SDL binaries or libraries.
