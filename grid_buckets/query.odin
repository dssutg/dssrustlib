package grid_buckets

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
// ---------------------------------------------------------------------------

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
for_each :: proc(
	g: ^Grid($C, $T),
	rect: Cell_Rect(C),
	user_data: $U,
	visit: proc(user_data: U, data: T, handle: C) -> bool,
) {
	if !g.initialized {
		return
	}
	stamp := begin_query(g)

	// Both rects live inside the field from here on, so an object that
	// hangs off an edge is matched on the part of it that is indexed, and a
	// query that hangs off an edge is pulled back to the edge.
	window := clamp_rect(g, rect)
	x0 := window.min.x
	y0 := window.min.y
	x1 := window.max.x
	y1 := window.max.y

	if x0 <= x1 && y0 <= y1 {
		for cy in y0 ..= y1 {
			row := int(cy) * int(g.width)
			for cx in x0 ..= x1 {
				slot := row + int(cx)
				e := g.cells[slot]
				for e != nil_index(C) {
					// Read the link before the visit so the walk stays
					// valid even if a host ignores the no-mutation rule
					// for something that does not touch this cell.
					next := g.entries[e].next
					handle := g.entries[e].run
					run := &g.runs[handle]
					if run.mark != stamp {
						run.mark = stamp
						if !visit(user_data, g.entries[e].data, handle) {
							return
						}
					}
					e = next
				}
			}
		}
	}

	if x0 > x1 || y0 > y1 {
		// The query misses the cell field entirely, so it can only ever
		// match an object that misses it too, and such an object is not
		// reported.
		return
	}

	// Objects covering more than max_span cells — or none at all — hold a
	// single entry and live on the overflow list instead of in a cell, so
	// they are intersected explicitly here. An object with no in-grid part
	// clamps to an empty rect, which intersects nothing, so it is skipped
	// by the same call that handles every other overflow object.
	for handle in g.overflow {
		run := &g.runs[handle]
		if run.mark == stamp {
			continue
		}
		if !cell_rect_intersects(clamp_rect(g, run.rect), window) {
			continue
		}
		run.mark = stamp
		if !visit(user_data, g.entries[run.first].data, handle) {
			return
		}
	}
}

// query returns a freshly allocated slice of every object whose cell rect
// intersects rect, each once. The caller owns it and must release it with
// delete(results, allocator) — the same allocator that was passed in, and
// context.allocator when the default was used. Use query_into instead when
// the result is consumed every frame, to keep the render loop allocation
// free.
query :: proc(g: ^Grid($C, $T), rect: Cell_Rect(C), allocator := context.allocator) -> []T {
	results := make([dynamic]T, allocator)
	query_into(g, rect, &results)
	return results[:]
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
query_into :: proc(g: ^Grid($C, $T), rect: Cell_Rect(C), out: ^[dynamic]T) -> []T {
	for_each(g, rect, out, proc(out: ^[dynamic]T, data: T, handle: C) -> bool {
		append(out, data)
		return true
	})
	return out[:]
}
