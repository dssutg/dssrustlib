# SPEC.md — the diamond-square generator

## What the algorithm does

Diamond-square (a.k.a. **midpoint displacement**, the **plasma fractal**) turns a sparse grid of random samples into a smooth `w × h` heightmap. Plain midpoint displacement splits each square cell into four and fills the center with the corner average plus random noise; diamond-square removes the visible "checkerboard" artifacts by also filling the cell **edge midpoints**, averaging across the newly computed centers.

The name comes from the two refinement passes run per octave:

1. **Diamond step** — for every square cell, set the cell center to the average of its four corners plus a random displacement.
2. **Square step** — for every cell edge, set the edge midpoint to the average of the two corners, the two adjacent diamond centers, plus a random displacement.

Each octave halves the step size, so a `feature_size` of `2^n` yields `n` octaves of refinement.

## Inputs

| | meaning |
|---|---|
| `w`, `h` | grid dimensions in samples. The map is **toroidal**: `x`/`y` wrap with `%%`, so a sample on one edge neighbors the opposite edge and `w`/`h` need not be powers of two. |
| `random` | the random-number generator all draws come from — `rand.Generator`, the same type as `context.random_generator`. |
| `feature_size` | spacing (in samples) of the initial random corner grid; **must be a power of two**. `feature_size = 1` performs no refinement and returns raw noise. |
| `$T`  | element type of the returned `[]T`. Must be a floating-point type (`f32`, `f64`, …). Arithmetic is done in `T`. |

Every random value is one draw `rand.float64_range(-1, 1, random)`, uniform in `[-1, 1)`. Pass an explicitly seeded PRNG for reproducible maps (see *Randomness* below).

If `w`/`h` are not exact multiples of `feature_size`, some wrap-seam neighbors in the square step were never written and read as zero — inherent to the original algorithm, left unchanged.

## The math

Let `step = feature_size`, `scale = 1 / w`, and `boost = first_boost`. While `step > 1`, with `half = step / 2`:

```
Diamond: center(x + half, y + half) =
    avg(a, b, c, d) + draw(random) · step · scale · roughness

Square:  horizontal H, vertical G =
    avg(a, b, d, e) + draw(random) · step · scale · square_amplitude · roughness
    avg(a, c, d, f) + draw(random) · step · scale · square_amplitude · roughness

then:  step /= 2
       scale *= persistence + boost
       boost *= boost_decay
```

`a, b, c, d` are a cell's four corners, `e, f` its two neighboring diamond centers (where `draw(random)` stands for one `rand.float64_range(-1, 1, random)` draw). The whole grid is indexed with `%%` so indices wrap.

The four loops of octave 1–2 pass the initial corner values through unchanged (midpoints always land on non-corner coordinates), so the seed corners survive to the final map.

## Config knobs (`Config`)

`generate_with_config` is `generate` with an explicit `Config`. All fields have a **classic default** that reproduces `make_layer` bit-for-bit; `default_config()` returns them.

| field | classic | what it does |
|---|---|---|
| `roughness` | `1.0` | scales **every** displacement. `< 1` flattens hills, `0` makes midpoints exact averages, `> 1` exaggerates relief. |
| `persistence` | `0.8` | the per-octave multiplier the displacement `scale` converges to as steps shrink (the octave-to-octave "fractal-ness"). |
| `first_boost` | `1.0` | extra scale gain applied **only** on the first octave: the first octave multiplies `scale` by `persistence + first_boost = 1.8`. |
| `boost_decay` | `0.3` | shrinks `first_boost` by this factor after each octave, so the multiplier decays `1.8, 1.1, 0.89, 0.827, …` toward `persistence`. |
| `square_amplitude` | `0.5` | displacement amplitude of the square step relative to the diamond step (the "half amplitude" that kills checkerboard artifacts). |

## Randomness

Every public proc takes `random: rand.Generator` — the **same type as `context.random_generator`** — and draws all of its noise from it:

- Every random value is `rand.float64_range(-1, 1, random)` — uniform in `[-1, 1)`, one draw per noise value, exactly one draw per corner and per displacement.
- The generator is passed by value, but its state lives behind the shared `data` pointer, so successive calls that pass the same variable continue the random stream (and two maps from one generator never collide).
- The source is swappable without any API change: `rand.xoshiro256_random_generator(&state)`, `rand.pcg_random_generator(&state)`, or simply `context.random_generator` itself.
- `make_layer(w, h, feature_size, random, allocator)` is the original entry point (kept by name): classic tuning, always `[]f64`. It is exactly `generate(w, h, feature_size, random, allocator, f64)`.

## Determinism

For a fixed deck of random values and fixed dimensions the output is exactly reproducible — the algorithm is purely deterministic given its inputs. Pass an explicitly seeded PRNG (e.g. `rand.reset_u64(seed, gen)` on a `xoshiro256**` generator) as `random` and the same map comes out every time on the same Odin build; see the golden-lock note in `AGENTS.md` for how this is guarded against PRNG drift.

## Output layout and range

The returned slice is row-major: sample `(x, y)` is at `slice[y * w + x]`. Initial corners are drawn from `[-1, 1)`; refinements keep values near that band. With the classic tuning and `feature_size <= w`, values stay comfortably inside `(-4, 4)`; `roughness` scales the spread linearly.