// Package octree is a generic axis-aligned loose octree for spatial
// partitioning in 3D game worlds: frustum/AABB culling, broad-phase
// collision, proximity queries, point lookup, and ray casts.
//
// The octree partitions one root Box into up to 8 child octants at each
// node. Items are stored together with their Axis-Aligned Bounding Box so
// anything from a particle to a building can be indexed by extent, not just
// by a center point. The tree is *loose*: an item that straddles a node's
// splitting plane, or that is simply too large to fit cleanly inside one
// child octant, is stored directly on the internal node instead of being
// forced down a path it does not actually fit into. Loose storage keeps the
// tree shallow (insertion is O(depth) at worst) and guarantees a query can
// never miss an item the way a strict octree can when a fat item would only
// fit in a branch that was never taken.
//
// Buckets subdivide lazily: a leaf starts as a plain array of items and only
// allocates its 8 children once it overflows capacity and is not yet at
// max_depth. Sparse scenes therefore never pay for subtrees they do not use.
//
// Memory is managed explicitly, Odin-style. init captures the caller's
// allocator once and every node, child allocation, and internal dynamic
// array is allocated with it. destroy frees every node and item; clear
// empties the tree but keeps the allocated children so a frequently-rebuilt
// world (an arena respawn, a streaming chunk) does not re-allocate per
// frame. The query_* / collect procedures that hand storage back to the
// caller allocate it with context.allocator unless one is passed explicitly.
//
// The traversal procedures are callback-driven with a generic user_data, in
// the same convention as the tilemap iterators: Odin has no closures, so the
// host pushes all mutable state (its world, a counter, a result slice)
// through user_data. A visit that returns false stops the traversal early.
//
// Classic workflows map to the query procedures:
//
//   - Culling / broad-phase: query_box or query_sphere (a frustum AABB, a
//     nearby radius) and draw the returned items.
//   - Nearest item: query_sphere, or query_ray and take the hit with the
//     smallest t.
//   - Point lookup: query_point / at_point ("what is sitting on this
//     voxel?").
//   - Dynamic worlds: remove with a predicate (an entity that died), clear,
//     and re-insert each frame.
//
// Typical usage:
//
//	world: octree.Octree(Entity)
//	octree.init(&world, octree.Box{min = {-500, -500, -500}, max = {500, 500, 500}})
//	defer octree.destroy(&world)
//
//	octree.insert(&world, octree.Box{min = {10, 10, 10}, max = {12, 12, 12}}, tower)
//
//	visible := octree.query_box(&world, view_aabb) // []octree.Item(Entity)
//	defer delete(visible)                          // context.allocator by default
//	for it in visible {
//	    draw(it.data, it.box)
//	}
//
// Or traverse with a callback to stop early / avoid the allocation:
//
//	ctx := struct{ count: int }{}
//	octree.for_each_sphere(
//	    &world, {0, 0, 0}, 50,
//	    &ctx,
//	    proc(ctx: ^struct{ count: int }, data: Entity, box: octree.Box) -> bool {
//	        ctx.count += 1
//	        return ctx.count < 1000
//	    },
//	)
package octree

import "core:math"
import "core:mem"

// Default_Item_Capacity is the item bucket size every leaf starts with; a
// leaf splits into 8 children only once it holds this many items. Tune per
// world: bigger buckets mean less subdivision (faster insert, larger linear
// scans), smaller buckets mean finer culling.
Default_Item_Capacity :: 8

// Default_Max_Depth caps how deep the tree recurses. With a root of 2^n per
// axis and max_depth 8 the smallest octants are 1/16 of the root on each
// axis. Beyond max_depth, overfull leaves keep their excess items instead of
// allocating more children, so pathological input cannot blow the tree up.
Default_Max_Depth :: 8

// Point is a position in world space.
Point :: struct {
	x, y, z: f32,
}

// Box is an axis-aligned bounding box, min corner inclusive, max corner
// inclusive. Zero-volume boxes (min == max, a pure point) are valid.
Box :: struct {
	min, max: Point,
}

// Item is a stored element: a data value plus the AABB it occupies. Items
// are returned by the query_* collect procedures and passed to every visit
// callback so the host gets both the payload and the region it owns.
Item :: struct($T: typeid) {
	box:  Box,
	data: T,
}

// Ray_Hit is one result of a ray cast: the entry t along the ray, the box
// that was hit, and the item stored in it.
Ray_Hit :: struct($T: typeid) {
	t:    f32,
	box:  Box,
	data: T,
}

// Octree is a spatial index over a fixed root Box. It is a per-node struct:
// the root holds the world bounds, each non-nil child narrows the space by
// half. All memory is owned by the tree and freed by destroy; callers never
// touch the children directly.
//
// A node is a leaf while all eight children are nil (its items live in
// .items) and an internal node once it has children. Internal nodes may also
// hold a few .items: the "loose" overflow items too big or too straddling to
// fit a single child octant.
Octree :: struct($T: typeid) {
	bounds:        Box,  // world space this node covers; children halve it
	items:         [dynamic]Item(T), // this node's bucket, leaf or loose overflow
	children:      [8]^Octree(T),    // octant children, nil until subdivided
	total:         int,              // item count over the whole tree (root only)
	depth:         int,              // 0 at root; every child +1
	item_capacity: int,              // bucket size before splitting
	max_depth:     int,              // children are never created below this
	allocator:     mem.Allocator,    // allocator every allocation uses
	initialized:   bool,             // false until init / subdivision
}

// ---------------------------------------------------------------------------
// Geometry helpers (host-side useful too).
// ---------------------------------------------------------------------------

// box_contains_point reports whether p lies inside b, inclusive of both
// corners.
box_contains_point :: proc(b: Box, p: Point) -> bool {
	return b.min.x <= p.x && p.x <= b.max.x &&
	       b.min.y <= p.y && p.y <= b.max.y &&
	       b.min.z <= p.z && p.z <= b.max.z
}

// box_contains_box reports whether b fully contains a, inclusive of corners.
box_contains_box :: proc(b, a: Box) -> bool {
	return b.min.x <= a.min.x && a.max.x <= b.max.x &&
	       b.min.y <= a.min.y && a.max.y <= b.max.y &&
	       b.min.z <= a.min.z && a.max.z <= b.max.z
}

// box_intersects reports whether two boxes overlap (touching edges count).
box_intersects :: proc(a, b: Box) -> bool {
	return a.min.x <= b.max.x && b.min.x <= a.max.x &&
	       a.min.y <= b.max.y && b.min.y <= a.max.y &&
	       a.min.z <= b.max.z && b.min.z <= a.max.z
}

// ray_hits_box is the slab-method intersection test between the ray
// origin + t*dir and the box, clipped to t in [0, max_t]. ok is false when
// the ray misses or only hits past max_t; t is the entry distance.
ray_hits_box :: proc(origin, dir: Point, b: Box, max_t: f32) -> (t: f32, ok: bool) {
	EPS :: 1e-6
	tmin := f32(0.0)
	tmax := max_t
	// X axis
	if math.abs(dir.x) < EPS {
		if origin.x < b.min.x || origin.x > b.max.x {
			return 0, false
		}
	} else {
		inv := 1.0 / dir.x
		t1 := (b.min.x - origin.x) * inv
		t2 := (b.max.x - origin.x) * inv
		if t1 > t2 {
			t1, t2 = t2, t1
		}
		tmin = max(tmin, t1)
		tmax = min(tmax, t2)
		if tmin > tmax {
			return 0, false
		}
	}
	// Y axis
	if math.abs(dir.y) < EPS {
		if origin.y < b.min.y || origin.y > b.max.y {
			return 0, false
		}
	} else {
		inv := 1.0 / dir.y
		t1 := (b.min.y - origin.y) * inv
		t2 := (b.max.y - origin.y) * inv
		if t1 > t2 {
			t1, t2 = t2, t1
		}
		tmin = max(tmin, t1)
		tmax = min(tmax, t2)
		if tmin > tmax {
			return 0, false
		}
	}
	// Z axis
	if math.abs(dir.z) < EPS {
		if origin.z < b.min.z || origin.z > b.max.z {
			return 0, false
		}
	} else {
		inv := 1.0 / dir.z
		t1 := (b.min.z - origin.z) * inv
		t2 := (b.max.z - origin.z) * inv
		if t1 > t2 {
			t1, t2 = t2, t1
		}
		tmin = max(tmin, t1)
		tmax = min(tmax, t2)
		if tmin > tmax {
			return 0, false
		}
	}
	return tmin, tmin <= max_t
}

// ---------------------------------------------------------------------------
// Lifecycle.
// ---------------------------------------------------------------------------

// init prepares octree as the root over bounds using the given bucket
// capacity and depth cap. It re-initializes an already initialized tree,
// freeing the previous structure first. Allocates the root bucket with the
// provided allocator (context.allocator by default).
init :: proc(
	o: ^Octree($T),
	bounds: Box,
	item_capacity := Default_Item_Capacity,
	max_depth := Default_Max_Depth,
	allocator := context.allocator,
) {
	if o.initialized {
		destroy(o)
	}
	o^ = Octree(T){}
	o.bounds = bounds
	o.item_capacity = item_capacity
	o.max_depth = max_depth
	o.items = make([dynamic]Item(T), 0, item_capacity, allocator)
	o.allocator = allocator
	o.initialized = true
}

// destroy frees every node, child, and item in the tree and zeroes octree.
// Safe to call on an already destroyed or never-initialized tree.
destroy :: proc(o: ^Octree($T)) {
	if !o.initialized {
		return
	}
	for c in 0 ..< 8 {
		child := o.children[c]
		if child != nil {
			destroy(child)
			free(child, o.allocator)
		}
	}
	delete(o.items)
	o^ = {}
}

// clear empties the tree of all items but keeps the already-allocated
// children and root bucket, so a frequently-rebuilt world can refill without
// re-allocating. The tree keeps its bounds, capacity, and depth settings.
clear :: proc(o: ^Octree($T)) {
	if !o.initialized {
		return
	}
	for c in 0 ..< 8 {
		child := o.children[c]
		if child != nil {
			destroy(child)
			free(child, o.allocator)
		}
	}
	o.children = {}
	// NB: can't use the `clear` builtin here — it is shadowed by this proc's
	// name inside the package — so drain the bucket by popping.
	for len(o.items) > 0 {
		pop(&o.items)
	}
	o.total = 0
}

// ---------------------------------------------------------------------------
// Insert / remove.
// ---------------------------------------------------------------------------

// insert adds data occupying box to the tree, creating child nodes lazily.
// An item that does not fit inside the root bounds at all is stored loosely
// on the root, so inserts never fail and never go out of bounds.
insert :: proc(o: ^Octree($T), box: Box, data: T) {
	if !o.initialized {
		return
	}
	insert_node(o, box, data)
	o.total += 1
}

// insert_item is insert spelled with a ready-made Item.
insert_item :: proc(o: ^Octree($T), item: Item(T)) {
	insert(o, item.box, item.data)
}

// remove deletes every item for which predicate(data) is true and returns
// how many were removed. Pruned: children whose whole subtree is empty are
// freed, so removing done with the same predicate the lifecycle uses keeps
// the tree compact.
remove :: proc(o: ^Octree($T), predicate: proc(data: T) -> bool) -> int {
	if !o.initialized {
		return 0
	}
	removed := remove_node(o, predicate)
	o.total -= removed
	return removed
}

// count returns how many items the tree currently holds (O(1)).
count :: proc(o: ^Octree($T)) -> int {
	return o.total
}

// node_count returns how many octree nodes exist including the root,
// counting the partitioned structure itself (O(nodes)).
node_count :: proc(o: ^Octree($T)) -> int {
	if !o.initialized {
		return 0
	}
	return node_count_node(o)
}

// ---------------------------------------------------------------------------
// Traversal: for_each_* with a user_data callback.
//
// visit is called as visit(user_data, data, box) and may return false to
// stop the traversal early. for_each* return nothing; the host learns how
// many items it saw from its own counters in user_data.
// ---------------------------------------------------------------------------

// for_each visits every item in the tree, in no particular order.
for_each :: proc(o: ^Octree($T), user_data: $U, visit: proc(user_data: U, data: T, box: Box) -> bool) {
	if !o.initialized {
		return
	}
	for_each_node(o, user_data, visit)
}

// for_each_box visits every item whose box intersects query.
for_each_box :: proc(
	o: ^Octree($T),
	query: Box,
	user_data: $U,
	visit: proc(user_data: U, data: T, box: Box) -> bool,
) {
	if !o.initialized {
		return
	}
	query_node(o, query, user_data, visit)
}

// for_each_sphere visits every item whose box intersects the sphere centered
// at center with the given radius. The tree culls with the sphere's AABB and
// refines each candidate with the exact sphere-vs-box test.
for_each_sphere :: proc(
	o: ^Octree($T),
	center: Point,
	radius: f32,
	user_data: $U,
	visit: proc(user_data: U, data: T, box: Box) -> bool,
) {
	if !o.initialized {
		return
	}
	sbox := Box{min = {center.x - radius, center.y - radius, center.z - radius}, max = {center.x + radius, center.y + radius, center.z + radius}}
	sphere_node(o, center, radius, sbox, user_data, visit)
}

// for_each_point visits every item whose box contains point (inclusive).
for_each_point :: proc(
	o: ^Octree($T),
	point: Point,
	user_data: $U,
	visit: proc(user_data: U, data: T, box: Box) -> bool,
) {
	if !o.initialized {
		return
	}
	point_node(o, point, user_data, visit)
}

// for_each_ray visits every item the ray origin + t*dir intersects for t in
// [0, max_t], visiting visit(user_data, data, box, t) with the entry t. The
// tree culls with the ray's bounding AABB over the segment and refines each
// candidate with the exact slab test. Hits are visited in tree order, not
// sorted by t; pick the smallest t yourself (or use query_ray).
for_each_ray :: proc(
	o: ^Octree($T),
	origin, dir: Point,
	max_t: f32,
	user_data: $U,
	visit: proc(user_data: U, data: T, box: Box, t: f32) -> bool,
) {
	if !o.initialized {
		return
	}
	end := point_add(origin, point_scale(dir, max_t))
	seg := Box{
		min = {min(origin.x, end.x), min(origin.y, end.y), min(origin.z, end.z)},
		max = {max(origin.x, end.x), max(origin.y, end.y), max(origin.z, end.z)},
	}
	ray_node(o, seg, origin, dir, max_t, user_data, visit)
}

// ---------------------------------------------------------------------------
// Collect: query_* return a fresh slice of results allocated with the given
// allocator (context.allocator by default); callers delete it.
// ---------------------------------------------------------------------------

// query_box returns every item whose box intersects query.
query_box :: proc(o: ^Octree($T), query: Box, allocator := context.allocator) -> []Item(T) {
	ctx := struct{ items: [dynamic]Item(T) }{items = make([dynamic]Item(T), allocator)}
	for_each_box(o, query, &ctx, proc(ctx: ^struct{ items: [dynamic]Item(T) }, data: T, box: Box) -> bool {
		append(&ctx.items, Item(T){box = box, data = data})
		return true
	})
	return ctx.items[:]
}

// query_sphere returns every item whose box intersects the sphere.
query_sphere :: proc(o: ^Octree($T), center: Point, radius: f32, allocator := context.allocator) -> []Item(T) {
	ctx := struct{ items: [dynamic]Item(T) }{items = make([dynamic]Item(T), allocator)}
	for_each_sphere(o, center, radius, &ctx, proc(ctx: ^struct{ items: [dynamic]Item(T) }, data: T, box: Box) -> bool {
		append(&ctx.items, Item(T){box = box, data = data})
		return true
	})
	return ctx.items[:]
}

// query_point returns every item whose box contains point.
query_point :: proc(o: ^Octree($T), point: Point, allocator := context.allocator) -> []Item(T) {
	ctx := struct{ items: [dynamic]Item(T) }{items = make([dynamic]Item(T), allocator)}
	for_each_point(o, point, &ctx, proc(ctx: ^struct{ items: [dynamic]Item(T) }, data: T, box: Box) -> bool {
		append(&ctx.items, Item(T){box = box, data = data})
		return true
	})
	return ctx.items[:]
}

// query_ray returns every item the ray intersects, each as a Ray_Hit with its
// entry t. Results are in tree order, not sorted by t.
query_ray :: proc(o: ^Octree($T), origin, dir: Point, max_t: f32, allocator := context.allocator) -> []Ray_Hit(T) {
	ctx := struct{ hits: [dynamic]Ray_Hit(T) }{hits = make([dynamic]Ray_Hit(T), allocator)}
	for_each_ray(o, origin, dir, max_t, &ctx, proc(ctx: ^struct{ hits: [dynamic]Ray_Hit(T) }, data: T, box: Box, t: f32) -> bool {
		append(&ctx.hits, Ray_Hit(T){t = t, box = box, data = data})
		return true
	})
	return ctx.hits[:]
}

// at_point returns the first item whose box contains point (inclusive), or
// ok == false when nothing is there. "First" is tree order, so only use this
// when at most one item can occupy the point.
at_point :: proc(o: ^Octree($T), point: Point) -> (hit: T, found: bool) {
	ctx := struct{ hit: T, found: bool }{}
	for_each_point(o, point, &ctx, proc(ctx: ^struct{ hit: T, found: bool }, data: T, box: Box) -> bool {
		ctx.hit = data
		ctx.found = true
		return false
	})
	return ctx.hit, ctx.found
}

// ---------------------------------------------------------------------------
// Internals.
// ---------------------------------------------------------------------------

point_add :: proc(a, b: Point) -> Point {
	return {a.x + b.x, a.y + b.y, a.z + b.z}
}

point_sub :: proc(a, b: Point) -> Point {
	return {a.x - b.x, a.y - b.y, a.z - b.z}
}

point_scale :: proc(a: Point, s: f32) -> Point {
	return {a.x * s, a.y * s, a.z * s}
}

// is_leaf reports whether the node has no children yet.
is_leaf :: proc(node: ^Octree($T)) -> bool {
	for c in 0 ..< 8 {
		if node.children[c] != nil {
			return false
		}
	}
	return true
}

// is_empty_subtree reports whether the node and everything below it holds no
// items, used to prune dead branches on remove.
is_empty_subtree :: proc(node: ^Octree($T)) -> bool {
	if len(node.items) > 0 {
		return false
	}
	for c in 0 ..< 8 {
		child := node.children[c]
		if child != nil && !is_empty_subtree(child) {
			return false
		}
	}
	return true
}

// fits_in_child returns the index (0..7) of the child octant that fully
// contains box, or -1 when the box straddles this node's center planes (a
// loose item) or lies outside the node entirely (out-of-bounds at the root).
// The x bit selects the max-side half on x, the y bit on y, the z bit on z.
fits_in_child :: proc(node: ^Octree($T), box: Box) -> int {
	half := point_scale(point_sub(node.bounds.max, node.bounds.min), 0.5)
	cx := node.bounds.min.x + half.x
	cy := node.bounds.min.y + half.y
	cz := node.bounds.min.z + half.z

	child := 0
	if box.max.x <= cx {
		if box.min.x < node.bounds.min.x {
			return -1
		}
	} else if box.min.x >= cx {
		if box.max.x > node.bounds.max.x {
			return -1
		}
		child |= 1
	} else {
		return -1
	}
	if box.max.y <= cy {
		if box.min.y < node.bounds.min.y {
			return -1
		}
	} else if box.min.y >= cy {
		if box.max.y > node.bounds.max.y {
			return -1
		}
		child |= 2
	} else {
		return -1
	}
	if box.max.z <= cz {
		if box.min.z < node.bounds.min.z {
			return -1
		}
	} else if box.min.z >= cz {
		if box.max.z > node.bounds.max.z {
			return -1
		}
		child |= 4
	} else {
		return -1
	}
	return child
}

subdivide :: proc(node: ^Octree($T)) {
	bounds := node.bounds
	center := point_scale(point_add(bounds.min, bounds.max), 0.5)
	for c in 0 ..< 8 {
		min := Point{
			x = c & 1 == 1 ? center.x : bounds.min.x,
			y = c & 2 == 2 ? center.y : bounds.min.y,
			z = c & 4 == 4 ? center.z : bounds.min.z,
		}
		child := new(Octree(T), node.allocator)
		child.bounds = Box{min = min, max = {
			x = c & 1 == 1 ? bounds.max.x : center.x,
			y = c & 2 == 2 ? bounds.max.y : center.y,
			z = c & 4 == 4 ? bounds.max.z : center.z,
		}}
		child.depth = node.depth + 1
		child.item_capacity = node.item_capacity
		child.max_depth = node.max_depth
		child.allocator = node.allocator
		child.initialized = true
		child.items = make([dynamic]Item(T), 0, node.item_capacity, node.allocator)
		node.children[c] = child
	}
}

// insert_node descends the tree placing box+data. On a full leaf it first
// subdivides, drains its overflow items down the new children (straddlers
// stay on the node), and then places the new item the same way.
insert_node :: proc(node: ^Octree($T), box: Box, data: T) {
	if is_leaf(node) {
		if len(node.items) < node.item_capacity || node.depth >= node.max_depth {
			append(&node.items, Item(T){box = box, data = data})
			return
		}
		subdivide(node)
		// Drain the bucket top-down. Items that fit a child descend; items
		// that straddle this node's center planes (loose) are collected and
		// re-stored after the loop — pushing them straight back into
		// node.items would re-pop them forever.
		overflow: [dynamic]Item(T)
		for len(node.items) > 0 {
			item := node.items[len(node.items) - 1]
			pop(&node.items)
			if c := fits_in_child(node, item.box); c >= 0 {
				insert_node(node.children[c], item.box, item.data)
			} else {
				append(&overflow, item)
			}
		}
		for it in overflow {
			append(&node.items, it)
		}
		delete(overflow)
	}
	if c := fits_in_child(node, box); c >= 0 {
		insert_node(node.children[c], box, data)
	} else {
		append(&node.items, Item(T){box = box, data = data})
	}
}

remove_node :: proc(node: ^Octree($T), predicate: proc(data: T) -> bool) -> int {
	removed := 0
	i := 0
	for i < len(node.items) {
		if predicate(node.items[i].data) {
			unordered_remove(&node.items, i)
			removed += 1
		} else {
			i += 1
		}
	}
	for c in 0 ..< 8 {
		child := node.children[c]
		if child == nil {
			continue
		}
		removed += remove_node(child, predicate)
		if is_empty_subtree(child) {
			destroy(child)
			free(child, node.allocator)
			node.children[c] = nil
		}
	}
	return removed
}

node_count_node :: proc(node: ^Octree($T)) -> int {
	total := 1
	for c in 0 ..< 8 {
		child := node.children[c]
		if child != nil {
			total += node_count_node(child)
		}
	}
	return total
}

for_each_node :: proc(node: ^Octree($T), user_data: $U, visit: proc(user_data: U, data: T, box: Box) -> bool) {
	for item in node.items {
		if !visit(user_data, item.data, item.box) {
			return
		}
	}
	for c in 0 ..< 8 {
		child := node.children[c]
		if child == nil {
			continue
		}
		for_each_node(child, user_data, visit)
	}
}

// query_node visits items in node or any child whose bounds intersect query.
// Returns false to stop the whole traversal when visit says so.
query_node :: proc(node: ^Octree($T), query: Box, user_data: $U, visit: proc(user_data: U, data: T, box: Box) -> bool) -> bool {
	for item in node.items {
		if box_intersects(item.box, query) {
			if !visit(user_data, item.data, item.box) {
				return false
			}
		}
	}
	for c in 0 ..< 8 {
		child := node.children[c]
		if child == nil {
			continue
		}
		if !box_intersects(child.bounds, query) {
			continue
		}
		if !query_node(child, query, user_data, visit) {
			return false
		}
	}
	return true
}

// sphere_box_intersects is the exact sphere-vs-AABB test: the sphere center
// clamped onto the box surface must be within radius.
sphere_box_intersects :: proc(center: Point, radius: f32, b: Box) -> bool {
	closest := Point{
		x = clamp(center.x, b.min.x, b.max.x),
		y = clamp(center.y, b.min.y, b.max.y),
		z = clamp(center.z, b.min.z, b.max.z),
	}
	dx := closest.x - center.x
	dy := closest.y - center.y
	dz := closest.z - center.z
	return dx * dx + dy * dy + dz * dz <= radius * radius
}

sphere_node :: proc(
	node: ^Octree($T),
	center: Point,
	radius: f32,
	sbox: Box,
	user_data: $U,
	visit: proc(user_data: U, data: T, box: Box) -> bool,
) -> bool {
	for item in node.items {
		if box_intersects(item.box, sbox) && sphere_box_intersects(center, radius, item.box) {
			if !visit(user_data, item.data, item.box) {
				return false
			}
		}
	}
	for c in 0 ..< 8 {
		child := node.children[c]
		if child == nil {
			continue
		}
		if !box_intersects(child.bounds, sbox) {
			continue
		}
		if !sphere_node(child, center, radius, sbox, user_data, visit) {
			return false
		}
	}
	return true
}

point_node :: proc(node: ^Octree($T), p: Point, user_data: $U, visit: proc(user_data: U, data: T, box: Box) -> bool) -> bool {
	for item in node.items {
		if box_contains_point(item.box, p) {
			if !visit(user_data, item.data, item.box) {
				return false
			}
		}
	}
	for c in 0 ..< 8 {
		child := node.children[c]
		if child == nil {
			continue
		}
		if !box_contains_point(child.bounds, p) {
			continue
		}
		if !point_node(child, p, user_data, visit) {
			return false
		}
	}
	return true
}

ray_node :: proc(
	node: ^Octree($T),
	seg: Box,
	origin, dir: Point,
	max_t: f32,
	user_data: $U,
	visit: proc(user_data: U, data: T, box: Box, t: f32) -> bool,
) -> bool {
	for item in node.items {
		if box_intersects(item.box, seg) {
			if t, ok := ray_hits_box(origin, dir, item.box, max_t); ok {
				if !visit(user_data, item.data, item.box, t) {
					return false
				}
			}
		}
	}
	for c in 0 ..< 8 {
		child := node.children[c]
		if child == nil {
			continue
		}
		if !box_intersects(child.bounds, seg) {
			continue
		}
		if !ray_node(child, seg, origin, dir, max_t, user_data, visit) {
			return false
		}
	}
	return true
}