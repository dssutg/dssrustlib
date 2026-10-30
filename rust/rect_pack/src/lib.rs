// Package rect_pack is a skyline rectangle packer.
//
// This is a pure rewrite of stb_rect_pack.h (Skyline Bottom-Left /
// Best-Fit skyline algorithm, v1.01) by Sean Barrett, released under the
// MIT / public-domain licenses. The algorithm and its linked-list node
// handling are transliterated faithfully from the original C; the site's
// public API has been reshaped into an allocator-friendly Odin package.
//
//   Credit:
//     Library  - Sean Barrett
//     Minor    - Martins Mozeiko, github:IntellectualKitty
//     Bugfixes - Jeremy Jaussaud, Fabian Giesen
//     Port     - this Odin port by the dssodinlib maintainers
//
// The Skyline algorithm
//
// The bin is imagined as a city skyline viewed from the left: a sequence of
// horizontal "steps" from y=0 on the left to the right edge. Each step is a
// skyline node: {x, y, next} where x is where the step starts and y is its
// height. The sentinel node at the right edge has y = INFINITY so the
// iterator always terminates.
//
// To place a rectangle of width w at x0 the algorithm walks the skyline
// from x0 to x0+w, finds the maximum y in that range (the rectangle's
// bottom edge), and records it. It then rewrites the skyline to include a
// new step at x0 with height = max_y + h (the rectangle's top), pruning
// any existing steps that fall entirely under the rectangle.
//
// The "Bottom-Left" heuristic (Skyline_default) picks the placement with
// the lowest y over all valid x positions; the "Best-Fit" heuristic
// (Skyline_BF_sortHeight) additionally prefers placements with the least
// wasted area beneath the rectangle, and tries right-aligning each
// rectangle against every skyline node (at the cost of ~2x time).
//
// Node pool
//
// The skyline nodes live in a flat Vec<Node> pool of length >= max_rects + 2.
// Nodes 0 and 1 are the active-chain sentinel pair (see below). Nodes
// 2 ..< len are initially threaded into a free list via their .next field.
// When a rectangle is placed, one node is popped from the free list, its x
// and y are set to the rectangle's top edge, and it is spliced into the
// active chain. When a skyline step becomes redundant it is recycled back
// into the free list. The free list never grows; it can only shrink, so
// capacity is bounded by the initial allocation.
//
// Two sentinel nodes (extra[2] in the original C code, nodes[0..1] here)
// are required so the optimal user-node-count is `width` rather than
// `width + 2`.  Node 0 covers the full bin width at y=0 (the initial
// flat skyline). Node 1 is the right-edge terminator with y = INFINITY;
// its x position is stored but we never need to scan past it, so it
// also serves as the proof the scan loop always terminates.
//
// The link indirection trick
//
// The active chain is singly-linked, but we frequently need to rewrite
// the *owner* of a link (e.g. the active-head or a node's .next) without
// knowing whether the owner is the global head or a previous node.  To
// avoid special-casing, we pass a "link owner" index: the special value
// HEAD_LINK means "the packer's active_head field", and any other value
// means "the .next field of nodes[link]".  link_next / link_set perform
// this indirection so the rest of the code stays clean.
//
// Width quantization
//
// Each placed rectangle consumes at most one skyline node. The skyline
// for a bin of width W can grow to at most W+1 nodes, but the free list
// only has `free_count` nodes available.  To guarantee the algorithm
// never runs out of temporary storage, request widths are quantized to
// multiples of `align`, which is ceil(width / free_count).  Setting
// align = 1 (via setup_allow_out_of_mem) disables quantization for
// tighter packing at the risk of running out of nodes.
//
// Typical usage:
//
//   (Odin original:)
//     packer: rect_pack.Packer
//     rect_pack.init(&packer, atlas_width, atlas_height, len(sizes))
//     defer rect_pack.destroy(&packer)
//
//     results, all_packed := rect_pack.pack(&packer, sizes)
//     defer delete(results)
//     for r, i in results {
//         if !r.was_packed {
//             continue // did not fit into the bin
//         }
//         draw_at(r.x, r.y, r.w, r.h)
//     }
//
// Results are index-aligned with requests: results[i] describes requests[i].
// Coordinates are pixel offsets in the target bin; each packed rectangle
// occupies [x, x+w) x [y, y+h).
#![allow(non_upper_case_globals, non_camel_case_types)]

pub mod rect_pack;

#[cfg(test)]
mod rect_pack_test;

pub use rect_pack::*;
