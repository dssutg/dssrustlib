# dssrustlib

A collection of standalone Rust utility crates. Each directory is an independent
crate in one Cargo workspace, with no dependencies between crates — use only what
you need.

## Crates

| Crate | Description |
|-------|-------------|
| `aabb` | Zero-allocation 2D/3D axis-aligned bounding box math: overlap tests, intersection volumes, MTV and depenetration, plus swept (CCD) collision. |
| `arena` | Virtual-memory bump arena: reserves a large address range up front, commits pages on demand, and supports POSIX and Windows with no dependencies. |
| `binary_builder` | Growable byte buffer for binary resources — headers, strings, little-endian numbers, raw structs — with in-place patching of reserved offsets. |
| `binobj` | Reflection-based binary serialization in the spirit of Go's `gob`: typed `marshal`/`unmarshal`, a dynamic, typed-by-the-stream `Value` decode, and schema evolution by field name. |
| `bnf` | Parser and serializer for BNF grammars: recursive-descent parsing into a typed tree, with canonical re-serialization. |
| `btree` | In-memory B-Tree with reference-counted nodes, copy-on-write cloning, and free-list recycling. Port of [google/btree](https://github.com/google/btree). |
| `colors` | RGB, RGBA, CMYK, HSL/HSV color types with conversions and basic filters (grayscale, sepia, alpha blend). |
| `diamond_square` | Diamond-square terrain generation with configurable roughness, seeded `xoshiro256**` PRNG, and layer wrapping. |
| `dxt` | DXT1/DXT5/BC4/BC5 4x4 block compressors. Pure Rust rewrite of [stb_dxt.h](https://github.com/nothings/stb). |
| `filepos` | Maps byte offsets to human-readable line/column positions for parser error messages. |
| `frame_rater` | FPS/TPS measurement and frame limiting for game loops, with an injectable clock so pacing is testable without sleeping. |
| `grid_buckets` | Generic 2D cell grid as a spatial index: handle-based objects occupy every cell of their rect, and a range query returns each one exactly once. |
| `i18n` | Internationalization basics — plural form dispatch and relative date formatting (English, Russian). |
| `jsonc` | Strip `//` and `/* */` comments from JSON before parsing. |
| `kvcfg` | Parser and serializer for a simple `key = value` config format with comments. |
| `logger` | Configurable leveled logger with optional file output, size-based log rotation, and a mockable filesystem seam. |
| `octree` | Generic loose octree for 3D spatial partitioning: AABB/sphere/point/ray queries for culling, broad-phase, and picking. |
| `rect_pack` | Skyline rectangle bin-packer. Pure Rust rewrite of [stb_rect_pack.h](https://github.com/nothings/stb). |
| `textedit` | Multi-line text-editing state machine (cursor, selection, undo/redo). Pure Rust rewrite of [stb_textedit.h](https://github.com/nothings/stb), with the client text and layout backend supplied by the caller. |
| `tilemap` | Tile-map camera math (isometric + top-down): projection/unprojection, camera focus/zoom (configurable), and viewport tile culling. |
| `utils` | Grab-bag: math, string ops, slice helpers, semver, strftime, vectors/matrices, geometry, ring buffer, fuzzy search, and more. |

## Requirements

- A Rust toolchain with Cargo (edition 2021)
- No external dependencies — the crates use only the Rust standard library and
  the C toolchain for the few `extern "C"` declarations.

## Usage

Add a crate to your project as a path dependency:

```toml
[dependencies]
btree = { path = "path/to/dssrustlib/btree" }
utils = { path = "path/to/dssrustlib/utils" }
```

## Testing

```bash
cargo test                 # every crate in the workspace
cargo test -p aabb         # a single crate
cargo test -p btree test_clone   # a single test by name
```

Every crate keeps its tests inside `src/` as `#[cfg(test)]` modules, next to the
code they exercise. Run `cargo fmt` before committing.

## License

MIT — see [LICENSE](LICENSE). `btree`, `dxt`, `rect_pack`, and `textedit` are
ports of externally-licensed code; attribution lives in their crate headers.
