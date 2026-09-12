# AGENTS.md

## What this is

In-memory generic B-Tree (`BTree($T)`) under `package btree`. An Odin port of the generic `BTreeG` from `github.com/google/btree` (the non-generic Item-interface variant was **not** ported). No GC means memory is managed explicitly:

- Each tree owns its nodes through a per-tree **free list** (default `Default_Free_List_Size = 32`).
- Nodes and `Copy_On_Write_Context`s carry reference counts; everything is recycled as soon as the last reference drops, which is what makes the lazy copy-on-write clone in `btree_clone` safe.
- The tree's `less: proc(a, b: $T) -> bool` comparison function lives in the COW context shared by a tree family.

## File layout

- `btree.odin` — the whole implementation (~980 lines)
- `btree_test.odin` — tests

Keep everything in `btree.odin`; it is a single self-contained translation unit.

## Type quirks

- `Node` must always satisfy one of two invariants: `len(children) == 0` (items unconstrained) or `len(children) == len(items) + 1`. Any node surgery must preserve this.
- `BTree` write operations are **not** safe for concurrent mutation from multiple threads; read operations are. Two trees sharing a free list (e.g. clones) **are** safe for concurrent writes.
- Iteration range bounds are wrapped in `Optional_Item($T)` (`{item, valid}`) so a valid zero value is distinguishable from "no bound".
- Never bypass the destructors: `btree_destroy` for trees, `free_list_destroy` for free lists created with `free_list_new`.

## Testing

```bash
odin test btree    # from the repo root
```

- 17 tests, incl. the `@(test)` ordering helpers: basic ops, replace/delete, min/max, clone (incl. concurrent), empty ops, 6 ascend/descend range variants, clear-reuse, shared free list, and `test_allocator_respected`.
- `test_no_leaks` uses `mem.Tracking_Allocator` and fails on leaks — a failure there usually means an allocator/refcount bug, not a logic bug.
- Run a single test: `odin test btree -define:ODIN_TEST_NAMES=btree.test_clone`.