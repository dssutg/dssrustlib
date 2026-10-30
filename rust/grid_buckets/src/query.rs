// (Rust port of query.odin.)
//
// ---------------------------------------------------------------------------
// Range queries.
//
// for_each is the workhorse: it allocates nothing, takes no allocator, and
// a visit returning false stops the scan immediately. query and query_into
// are thin wrappers over it, because that is the only way to hand results
// back without closures.
//
// All three share one rule: an object is yielded iff the part of it that
// lies in the cell field intersects the part of the query that lies in the
// cell field, and it is yielded at most once. Both rects are clamped to the
// field, which makes the answer the same however far either of them hangs
// off the edge: an object is found by the cells it actually occupies, and a
// query that reaches past the edge is pulled back to it. Uniqueness comes
// from the per-run stamp, so it costs one compare per candidate and works
// no matter what order the cells are walked in.
//
// An object entirely outside the field has no in-grid part, so no query ever
// reports it. It is still counted, still has a handle, and can still be
// moved back in — the field is a view of the world, not the world.
//
// The visit callback must not mutate the grid — no attach, detach, move, or
// clear — because the scan holds the chain position it is walking. Collect
// into a buffer and mutate after the query returns.
//
// (Rust port note: Odin's visit passes the payload by value; this port
// passes it as a `&T` borrow, so the scan itself has no Clone bound on T.
// `for_each` mutates the runs' dedup stamps, hence `&mut Grid`, while the
// collected buffers are owned Vecs instead of Odin's allocator-owned
// dynamic arrays.)
// ---------------------------------------------------------------------------

use crate::grid_buckets::{
    begin_query, cell_rect_intersects, clamp_rect, nil_index, Cell_Rect, Coord, Grid,
};

// for_each visits every object whose cell rect intersects rect, exactly
// once, in no particular order. visit is called as
// visit(user_data, data, handle) and may return false to stop the scan
// early; the host learns how many objects it saw from its own state in
// user_data, since Odin has no closures.
//
// The handle passed to visit is the same value attach returned and the
// same one detach and move take, so a host that wants to act on an object
// it just found does not have to search for it.
//
// The query rect is clamped to the cell field, as is the rect of any object
// too large to be linked into cells, so the two are always compared on the
// same footing. An inverted or empty rect, and a query that misses the
// field entirely, yield nothing.
pub fn for_each<C: Coord, T, U, F>(
    g: &mut Grid<C, T>,
    rect: Cell_Rect<C>,
    user_data: &mut U,
    mut visit: F,
) where
    F: FnMut(&mut U, &T, C) -> bool,
{
    if !g.initialized {
        return;
    }
    let stamp = begin_query(g);

    // Both rects live inside the field from here on, so an object that
    // hangs off an edge is matched on the part of it that is indexed, and a
    // query that hangs off an edge is pulled back to the edge.
    let window = clamp_rect(g, rect);
    let x0 = window.min.x;
    let y0 = window.min.y;
    let x1 = window.max.x;
    let y1 = window.max.y;

    let (x0, y0, x1, y1) = (x0.to_i64(), y0.to_i64(), x1.to_i64(), y1.to_i64());
    let width = g.width.to_i64();

    if x0 <= x1 && y0 <= y1 {
        let mut cy = y0;
        while cy <= y1 {
            let row = cy * width;
            let mut cx = x0;
            while cx <= x1 {
                let slot = row + cx;
                let mut e = g.cells[slot as usize];
                while e != nil_index::<C>() {
                    // Read the link before the visit so the walk stays
                    // valid even if a host ignores the no-mutation rule
                    // for something that does not touch this cell.
                    let next = g.entries[e.to_i64() as usize].next;
                    let handle = g.entries[e.to_i64() as usize].run;
                    if g.runs[handle.to_i64() as usize].mark != stamp {
                        g.runs[handle.to_i64() as usize].mark = stamp;
                        if !visit(user_data, &g.entries[e.to_i64() as usize].data, handle) {
                            return;
                        }
                    }
                    e = next;
                }
                cx += 1;
            }
            cy += 1;
        }
    }

    if x0 > x1 || y0 > y1 {
        // The query misses the cell field entirely, so it can only ever
        // match an object that misses it too, and such an object is not
        // reported.
        return;
    }

    // Objects covering more than max_span cells — or none at all — hold a
    // single entry and live on the overflow list instead of in a cell, so
    // they are intersected explicitly here. An object with no in-grid part
    // clamps to an empty rect, which intersects nothing, so it is skipped
    // by the same call that handles every other overflow object.
    let mut i: usize = 0;
    while i < g.overflow.len() {
        let handle = g.overflow[i];
        if g.runs[handle.to_i64() as usize].mark == stamp {
            i += 1;
            continue;
        }
        let run_rect = g.runs[handle.to_i64() as usize].rect;
        if !cell_rect_intersects(clamp_rect(g, run_rect), window) {
            i += 1;
            continue;
        }
        g.runs[handle.to_i64() as usize].mark = stamp;
        let first = g.runs[handle.to_i64() as usize].first;
        if !visit(user_data, &g.entries[first.to_i64() as usize].data, handle) {
            return;
        }
        i += 1;
    }
}

// query returns a freshly allocated slice of every object whose cell rect
// intersects rect, each once. The caller owns it and must release it with
// delete(results, allocator) — the same allocator that was passed in, and
// context.allocator when the default was used. Use query_into instead when
// the result is consumed every frame, to keep the render loop allocation
// free.
//
// (Rust port: the result is an owned Vec — dropping it releases the buffer;
// there is no allocator argument.)
pub fn query<C: Coord, T: Clone>(g: &mut Grid<C, T>, rect: Cell_Rect<C>) -> Vec<T> {
    let mut results: Vec<T> = Vec::new();
    query_into(g, rect, &mut results);
    results
}

// query_into appends every object whose cell rect intersects rect, each
// once, to out and returns the grown slice. It allocates only if out runs
// out of capacity, and it never frees out, so a host keeps one buffer for
// the lifetime of its loop:
//
//	scratch: [dynamic]^Entity
//	grid_buckets.query_into(&world, visible_range, &scratch)
//	for entity in scratch { draw(entity) }
//	resize(&scratch, 0)
//
// The buffer is appended to, not overwritten, so reset it between queries
// (resize(&scratch, 0)). It carries its own allocator, so unlike query this
// takes no allocator argument — and because the returned slice is a view into
// that buffer rather than memory of its own, it must not be deleted. Free
// `out`, never the returned slice.
//
// (Rust port: `out` is passed as a &mut Vec<T> and the return value is a
// view slice into it — Odin's []T return — so like the Odin view it must
// never be deleted; the buffer itself is freed by dropping the Vec.)
pub fn query_into<'a, C: Coord, T: Clone>(
    g: &mut Grid<C, T>,
    rect: Cell_Rect<C>,
    out: &'a mut Vec<T>,
) -> &'a [T] {
    for_each(g, rect, out, |out, data, _handle| {
        out.push(data.clone());
        true
    });
    out
}
