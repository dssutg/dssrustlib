# Orthodox Rust

Code is written as direct procedural Rust. Data is concrete, control flow is
visible where it happens, and a reader should not need to follow an abstraction,
callback or conversion chain to understand a function. Ownership,
`Result`/`Option`, enums and explicit pattern matching remain part of the
language and the style.

This policy applies to all authored code, including tests. Third-party APIs
still require closures, traits and generics; contain those requirements in
adapters instead of spreading them through application code.

## Control flow

- Every named function exits with an explicit `return` or `return value`.
  Clippy enforces this with `clippy::implicit_return`; functions returning `()`
  should also finish with `return;` when they are edited. Diverging code
  (`panic!`, an infinite loop) needs no trailing return.
- Do not use `?`, `try` blocks. Use a `match` or `let ... else`, then write the
  `return` explicitly.
- Do not use closures for local logic, iteration or callbacks. Use a named
  function or a loop. Closures are allowed only where a third-party API demands
  one, such as UI widget bodies or a thread/event adapter. Such a closure
  delegates to named code and contains no business rules.
- Do not use iterator adapters or chains. This bans `map`, `filter`, `fold`,
  `collect`, `any`, `all`, `find`, `find_map`, `filter_map`, `flat_map`, `zip`,
  `enumerate`, `position`, `partition`, `retain`, `dedup_by`, `for_each` and
  any chained form of these. Use `for`, `while` and indexed loops instead.
  Plain `for value in slice` iteration is fine. A direct `.count()` is allowed
  when a loop's only job is counting, such as `text.chars().count()`; do not
  attach banned adapters such as `filter` to it.
- Do not use `Option`/`Result` combinator chains. This bans `map`, `and_then`,
  `or_else`, `map_err`, `unwrap_or`, `unwrap_or_else`, `unwrap_or_default`,
  `ok_or`, `ok_or_else`, `is_some_and`, `is_none_or`, `then`, `then_some`,
  `find` and `map_or` forms. Replace every one with `match` or `if let` and
  ordinary control flow; do not replace one combinator with another.
- Pass named functions instead of closures to APIs such as sorting or
  comparison, and prefer a direct loop where the callback would contain logic.
- Do not use `async`/`await`, futures or hidden scheduling. Use threads, worker
  queues and explicit frame or tick calls.
- Avoid implicit conversions (`.into()`, `.from()`) in logic code. Use named
  conversion functions. Conversion traits needed by an external contract stay
  at that adapter boundary.

## Naming and layers

Simulation entry points are named `tick`; frame drawing and render-data
production entry points are named `render`. Do not add another `update`,
`simulate`, `draw` or `paint` method for those responsibilities. Command
handlers live under `commands/`, UI code in its own layer, and tests in
`src/tests/`. UI reads state and submits commands; it does not mutate
simulation state directly. External lifecycle contracts and low-level renderer
methods are implementation details of their system boundaries.

## Patterns and data

Enums with `match` are the main branching tool. Use pattern matching sparingly,
as an exhaustive switch over one value:

- Match one enum, `Option` or `Result` at a time. Bind the payload of an arm to
  a plain name and work with its fields by name inside the arm.
- Do not nest patterns, destructure tuples/structs/slices, bind inside patterns
  or destructure in `let`, parameters or `for` loops. Tuples can only be used
  during destructuring of function return values.
- Do not add a wildcard arm to an exhaustive enum match; adding a variant should
  force the switch to be updated.
- Use `if let` / `while let` only for a single simple value (`Some(value)`).
  Anything more involved uses `match`.

Prefer plain structs, arrays, slices and maps. Mutation should happen on an
explicit owner; transient scratch belongs in existing arenas or reusable
buffers. Do not hide behaviour behind visitors, builders, service layers,
event buses, global mutable state or callback tables.

When capacity is known, allocate a vector with `Vec::with_capacity` instead of
starting at `Vec::new` and growing through pushes. Derive the capacity from the
source length or loop bound; keep `Vec::new` for genuinely empty or unknown-size
results. `clippy::vec_init_then_push` is denied as the mechanical guard.

## Abstraction limits

- Traits are allowed only at real boundaries with multiple implementations or
  an external contract (application lifecycle, threaded worker, renderer). Do
  not add traits for code sharing, extension methods, blanket impls,
  default-method libraries or single-implementation indirection. Prefer
  concrete functions and enum dispatch.
- No `dyn Trait` or boxed callbacks in core logic. Dynamic dispatch is confined
  to system boundaries that require it, such as hot reload.
- Generics are limited to:
  - collection and data-structure types (`Arena<T>`, `Grid<T>`, buffers, maps);
  - reusable helper functions where a simple generic annotation supports
    several array types, slices or numeric types without hiding a new
    abstraction.
  Generic domain APIs, generic systems, `impl Trait`, generic algorithm
  frameworks and type-level machinery are not allowed. Concrete lifetimes for
  borrowing are fine.
- Do not add macros or derive macros that generate application logic. Standard
  library macros, logging macros and standard derives on plain data are fine.
- Use direct calls and explicit arguments instead of dependency injection,
  service locators, observers, message buses or ECS frameworks.
- `Rc<RefCell<_>>` and shared `Arc<Mutex<_>>` graphs are not used for
  application state. `Arc`/locks are restricted to thread hand-off at a system
  boundary.

## Readability and review

Anything that requires tracing hidden control flow, nested generic types,
layered traits or clever one-liners is rejected in review. Prefer a longer
direct function over a compact abstraction. There is no custom source checker:
these rules are enforced by the standard Rust/Clippy lints where a direct lint
exists, by module visibility and concrete signatures, and by review against
this document.

## Definition of done

A change is ready when:

- it contains no banned control-flow or abstraction form above;
- new simulation and rendering entry points use `tick` and `render`;
- command handling, UI and tests stay in their existing layers/directories;
- any boundary exception is local, visible and limited to the adapter that
  needs it;
- the project's full check suite passes.
