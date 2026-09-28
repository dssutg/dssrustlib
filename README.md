# dssodinlib

A collection of standalone Odin utility packages. Each subdirectory is an independent package with no inter-package dependencies — use only what you need.

## Packages

| Package | Description |
|---------|-------------|
| `aabb` | Zero-allocation 2D/3D axis-aligned bounding box math: overlap tests, intersection volumes, MTV and depenetration, plus swept (CCD) collision. |
| `binobj` | Reflection-based binary serialization in the spirit of Go's `gob`: typed `marshal`/`unmarshal`, a dynamic typed-by-the-stream `Value` decode, and schema evolution by field name. |
| `btree` | In-memory B-Tree with reference-counted nodes, COW cloning, and free-list recycling. Port of [google/btree](https://github.com/google/btree). |
| `colors` | RGB, RGBA, CMYK, HSL/HSV color types with conversions and basic filters (grayscale, sepia, alpha blend). |
| `dxt` | DXT1/DXT5/BC4/BC5 4x4 block compressors. Pure Odin rewrite of [stb_dxt.h](https://github.com/nothings/stb). |
| `filepos` | Maps byte offsets to human-readable line/column positions for parser error messages. |
| `grid_buckets` | Generic 2D cell grid as a spatial index: handle-based objects occupy every cell of their rect, and a range query returns each one exactly once. |
| `i18n` | Internationalization basics — plural form dispatch and relative date formatting (English, Russian). |
| `jsonc` | Strip `//` and `/* */` comments from JSON before parsing. |
| `kvcfg` | Parser and serializer for a simple `key = value` config format with comments. |
| `logger` | Configurable leveled logger with optional file output, size-based log rotation, and a mockable filesystem seam. |
| `octree` | Generic loose octree for 3D spatial partitioning: AABB/sphere/point/ray queries for culling, broad-phase, and picking. |
| `rect_pack` | Skyline rectangle bin-packer. Pure Odin rewrite of [stb_rect_pack.h](https://github.com/nothings/stb). |
| `tilemap` | Tile-map camera math (isometric + top-down): projection/unprojection, camera focus/zoom (configurable), and viewport tile culling. |
| `utils` | Grab-bag: math, string ops, slice helpers, semver, strftime, vectors/matrices, geometry, ring buffer, fuzzy search, and more. |

## Requirements

- [Odin](https://odin-lang.org/) compiler (July 2025 or newer)
- No external dependencies — only `core:*` and `base:*` standard library imports

## Usage

Import any package by path:

```odin
import "path/to/dssodinlib/btree"
import "path/to/dssodinlib/utils"
```

Add the repository root to your project's import path via `-I` or `ODIN_ROOT`.

## Testing

```bash
odin test aabb         # run all tests for a single package
odin test binobj
odin test btree
odin test colors
odin test dxt
odin test filepos
odin test grid_buckets
odin test i18n
odin test jsonc
odin test kvcfg
odin test logger
odin test octree
odin test rect_pack
odin test tilemap
odin test utils
```

All packages include `_test.odin` files using `core:testing`. The `aabb`, `binobj`, `btree`, `dxt`, `grid_buckets`, `logger`, `octree`, and `rect_pack` tests use `mem.Tracking_Allocator` to verify zero memory leaks.

## License

See individual package headers for attribution. `btree`, `dxt`, and `rect_pack` are ports of externally-licensed code.
