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
// (Rust port of octree.odin. Odin's explicit allocator plumbing — the
// context.allocator parameters and the `allocator` field — is omitted:
// Rust's global allocator owns everything the tree allocates, and query_*
// collect results become owned Vecs instead of caller-deleted slices.
// `box` is a Rust keyword, so the Item field and parameters named `box` are
// spelled with the raw identifier `r#box`.)
//
// (Odin's user_data convention is kept: the visit callback receives the
// user_data as a `&mut U` first argument, so closures cannot capture it and
// all state still flows through the explicit parameter.)

use std::boxed::Box as Heap_Box;

// Default_Item_Capacity is the item bucket size every leaf starts with; a
// leaf splits into 8 children only once it holds this many items. Tune per
// world: bigger buckets mean less subdivision (faster insert, larger linear
// scans), smaller buckets mean finer culling.
#[allow(non_upper_case_globals)]
pub const Default_Item_Capacity: isize = 8;

// Default_Max_Depth caps how deep the tree recurses. With a root of 2^n per
// axis and max_depth 8 the smallest octants are 1/16 of the root on each
// axis. Beyond max_depth, overfull leaves keep their excess items instead of
// allocating more children, so pathological input cannot blow the tree up.
#[allow(non_upper_case_globals)]
pub const Default_Max_Depth: isize = 8;

// Point is a position in world space.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

// Box is an axis-aligned bounding box, min corner inclusive, max corner
// inclusive. Zero-volume boxes (min == max, a pure point) are valid.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Box {
    pub min: Point,
    pub max: Point,
}

// Item is a stored element: a data value plus the AABB it occupies. Items
// are returned by the query_* collect procedures and passed to every visit
// callback so the host gets both the payload and the region it owns.
#[derive(Clone, Debug, PartialEq)]
pub struct Item<T> {
    pub r#box: Box,
    pub data: T,
}

// Ray_Hit is one result of a ray cast: the entry t along the ray, the box
// that was hit, and the item stored in it.
#[derive(Clone, Debug, PartialEq)]
pub struct Ray_Hit<T> {
    pub t: f32,
    pub r#box: Box,
    pub data: T,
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
//
// (Odin's `allocator: mem.Allocator` field maps onto Rust's global allocator
// and is omitted.) `children` is `[Option<Heap_Box<Octree<T>>>; 8]`, standing
// in for Odin's `[8]^Octree(T)` with nil as None.
pub struct Octree<T> {
    pub bounds: Box,         // world space this node covers; children halve it
    pub items: Vec<Item<T>>, // this node's bucket, leaf or loose overflow
    pub children: [Option<Heap_Box<Octree<T>>>; 8], // octant children, nil until subdivided
    pub total: isize,        // item count over the whole tree (root only)
    pub depth: isize,        // 0 at root; every child +1
    pub item_capacity: isize, // bucket size before splitting
    pub max_depth: isize,    // children are never created below this
    pub initialized: bool,   // false until init / subdivision
}

impl<T> Default for Octree<T> {
    fn default() -> Self {
        Octree {
            bounds: Box::default(),
            items: Vec::new(),
            children: [None, None, None, None, None, None, None, None],
            total: 0,
            depth: 0,
            item_capacity: 0,
            max_depth: 0,
            initialized: false,
        }
    }
}

// ---------------------------------------------------------------------------
// Geometry helpers (host-side useful too).
// ---------------------------------------------------------------------------

// box_contains_point reports whether p lies inside b, inclusive of both
// corners.
pub fn box_contains_point(b: Box, p: Point) -> bool {
    b.min.x <= p.x
        && p.x <= b.max.x
        && b.min.y <= p.y
        && p.y <= b.max.y
        && b.min.z <= p.z
        && p.z <= b.max.z
}

// box_contains_box reports whether b fully contains a, inclusive of corners.
pub fn box_contains_box(b: Box, a: Box) -> bool {
    b.min.x <= a.min.x
        && a.max.x <= b.max.x
        && b.min.y <= a.min.y
        && a.max.y <= b.max.y
        && b.min.z <= a.min.z
        && a.max.z <= b.max.z
}

// box_intersects reports whether two boxes overlap (touching edges count).
pub fn box_intersects(a: Box, b: Box) -> bool {
    a.min.x <= b.max.x
        && b.min.x <= a.max.x
        && a.min.y <= b.max.y
        && b.min.y <= a.max.y
        && a.min.z <= b.max.z
        && b.min.z <= a.max.z
}

// ray_hits_box is the slab-method intersection test between the ray
// origin + t*dir and the box, clipped to t in [0, max_t]. ok is false when
// the ray misses or only hits past max_t; t is the entry distance.
pub fn ray_hits_box(origin: Point, dir: Point, b: Box, max_t: f32) -> (f32, bool) {
    const EPS: f32 = 1e-6;
    let mut tmin: f32 = 0.0;
    let mut tmax: f32 = max_t;
    // X axis
    if dir.x.abs() < EPS {
        if origin.x < b.min.x || origin.x > b.max.x {
            return (0.0, false);
        }
    } else {
        let inv: f32 = 1.0 / dir.x;
        let mut t1: f32 = (b.min.x - origin.x) * inv;
        let mut t2: f32 = (b.max.x - origin.x) * inv;
        if t1 > t2 {
            (t1, t2) = (t2, t1);
        }
        tmin = tmin.max(t1);
        tmax = tmax.min(t2);
        if tmin > tmax {
            return (0.0, false);
        }
    }
    // Y axis
    if dir.y.abs() < EPS {
        if origin.y < b.min.y || origin.y > b.max.y {
            return (0.0, false);
        }
    } else {
        let inv: f32 = 1.0 / dir.y;
        let mut t1: f32 = (b.min.y - origin.y) * inv;
        let mut t2: f32 = (b.max.y - origin.y) * inv;
        if t1 > t2 {
            (t1, t2) = (t2, t1);
        }
        tmin = tmin.max(t1);
        tmax = tmax.min(t2);
        if tmin > tmax {
            return (0.0, false);
        }
    }
    // Z axis
    if dir.z.abs() < EPS {
        if origin.z < b.min.z || origin.z > b.max.z {
            return (0.0, false);
        }
    } else {
        let inv: f32 = 1.0 / dir.z;
        let mut t1: f32 = (b.min.z - origin.z) * inv;
        let mut t2: f32 = (b.max.z - origin.z) * inv;
        if t1 > t2 {
            (t1, t2) = (t2, t1);
        }
        tmin = tmin.max(t1);
        tmax = tmax.min(t2);
        if tmin > tmax {
            return (0.0, false);
        }
    }
    (tmin, tmin <= max_t)
}

// ---------------------------------------------------------------------------
// Lifecycle.
// ---------------------------------------------------------------------------

// init prepares octree as the root over bounds using the given bucket
// capacity and depth cap. It re-initializes an already initialized tree,
// freeing the previous structure first. Allocates the root bucket with the
// provided allocator (context.allocator by default).
//
// (Rust has no default arguments: init applies Odin's defaults
// (Default_Item_Capacity, Default_Max_Depth); init_with spells the call with
// the capacity and depth given explicitly.)
pub fn init<T>(o: &mut Octree<T>, bounds: Box) {
    init_with(o, bounds, Default_Item_Capacity, Default_Max_Depth)
}

// init_with is init with Odin's defaulted item_capacity and max_depth
// parameters made explicit.
pub fn init_with<T>(o: &mut Octree<T>, bounds: Box, item_capacity: isize, max_depth: isize) {
    if o.initialized {
        destroy(o);
    }
    *o = Octree::default();
    o.bounds = bounds;
    o.item_capacity = item_capacity;
    o.max_depth = max_depth;
    // make([dynamic]Item(T), 0, item_capacity, allocator): Vec::with_capacity
    // reserves the bucket size up front.
    o.items = Vec::with_capacity(item_capacity as usize);
    o.initialized = true;
}

// destroy frees every node, child, and item in the tree and zeroes octree.
// Safe to call on an already destroyed or never-initialized tree.
pub fn destroy<T>(o: &mut Octree<T>) {
    if !o.initialized {
        return;
    }
    for c in 0..8 {
        if let Some(mut child) = o.children[c].take() {
            destroy(&mut child);
            // free(child, o.allocator): dropping the Box frees the node.
            drop(child);
        }
    }
    // delete(o.items) and o^ = {}: the old Vec and the whole struct drop
    // together as the tree is overwritten with the zero value.
    *o = Octree::default();
}

// clear empties the tree of all items but keeps the already-allocated
// children and root bucket, so a frequently-rebuilt world can refill without
// re-allocating. The tree keeps its bounds, capacity, and depth settings.
pub fn clear<T>(o: &mut Octree<T>) {
    if !o.initialized {
        return;
    }
    for c in 0..8 {
        if let Some(mut child) = o.children[c].take() {
            destroy(&mut child);
            // free(child, o.allocator): dropping the Box frees the node.
            drop(child);
        }
    }
    o.children = [None, None, None, None, None, None, None, None];
    // NB: can't use the `clear` builtin here — it is shadowed by this proc's
    // name inside the package — so drain the bucket by popping.
    while o.items.len() > 0 {
        o.items.pop();
    }
    o.total = 0;
}

// ---------------------------------------------------------------------------
// Insert / remove.
// ---------------------------------------------------------------------------

// insert adds data occupying box to the tree, creating child nodes lazily.
// An item that does not fit inside the root bounds at all is stored loosely
// on the root, so inserts never fail and never go out of bounds.
pub fn insert<T>(o: &mut Octree<T>, r#box: Box, data: T) {
    if !o.initialized {
        return;
    }
    insert_node(o, r#box, data);
    o.total += 1;
}

// insert_item is insert spelled with a ready-made Item.
pub fn insert_item<T>(o: &mut Octree<T>, item: Item<T>) {
    insert(o, item.r#box, item.data)
}

// remove deletes every item for which predicate(data) is true and returns
// how many were removed. Pruned: children whose whole subtree is empty are
// freed, so removing done with the same predicate the lifecycle uses keeps
// the tree compact.
pub fn remove<T>(o: &mut Octree<T>, predicate: impl FnMut(&T) -> bool) -> isize {
    if !o.initialized {
        return 0;
    }
    let mut predicate = predicate;
    let removed = remove_node(o, &mut predicate);
    o.total -= removed;
    removed
}

// count returns how many items the tree currently holds (O(1)).
pub fn count<T>(o: &Octree<T>) -> isize {
    o.total
}

// node_count returns how many octree nodes exist including the root,
// counting the partitioned structure itself (O(nodes)).
pub fn node_count<T>(o: &Octree<T>) -> isize {
    if !o.initialized {
        return 0;
    }
    node_count_node(o)
}

// ---------------------------------------------------------------------------
// Traversal: for_each_* with a user_data callback.
//
// visit is called as visit(user_data, data, box) and may return false to
// stop the traversal early. for_each* return nothing; the host learns how
// many items it saw from its own counters in user_data.
// ---------------------------------------------------------------------------

// for_each visits every item in the tree, in no particular order.
pub fn for_each<T, U, F>(o: &Octree<T>, user_data: &mut U, visit: F)
where
    F: FnMut(&mut U, &T, Box) -> bool,
{
    if !o.initialized {
        return;
    }
    let mut visit = visit;
    for_each_node(o, user_data, &mut visit);
}

// for_each_box visits every item whose box intersects query.
pub fn for_each_box<T, U, F>(o: &Octree<T>, query: Box, user_data: &mut U, visit: F)
where
    F: FnMut(&mut U, &T, Box) -> bool,
{
    if !o.initialized {
        return;
    }
    let mut visit = visit;
    query_node(o, query, user_data, &mut visit);
}

// for_each_sphere visits every item whose box intersects the sphere centered
// at center with the given radius. The tree culls with the sphere's AABB and
// refines each candidate with the exact sphere-vs-box test.
pub fn for_each_sphere<T, U, F>(
    o: &Octree<T>,
    center: Point,
    radius: f32,
    user_data: &mut U,
    visit: F,
) where
    F: FnMut(&mut U, &T, Box) -> bool,
{
    if !o.initialized {
        return;
    }
    let sbox = Box {
        min: Point {
            x: center.x - radius,
            y: center.y - radius,
            z: center.z - radius,
        },
        max: Point {
            x: center.x + radius,
            y: center.y + radius,
            z: center.z + radius,
        },
    };
    let mut visit = visit;
    sphere_node(o, center, radius, sbox, user_data, &mut visit);
}

// for_each_point visits every item whose box contains point (inclusive).
pub fn for_each_point<T, U, F>(o: &Octree<T>, point: Point, user_data: &mut U, visit: F)
where
    F: FnMut(&mut U, &T, Box) -> bool,
{
    if !o.initialized {
        return;
    }
    let mut visit = visit;
    point_node(o, point, user_data, &mut visit);
}

// for_each_ray visits every item the ray origin + t*dir intersects for t in
// [0, max_t], visiting visit(user_data, data, box, t) with the entry t. The
// tree culls with the ray's bounding AABB over the segment and refines each
// candidate with the exact slab test. Hits are visited in tree order, not
// sorted by t; pick the smallest t yourself (or use query_ray).
pub fn for_each_ray<T, U, F>(
    o: &Octree<T>,
    origin: Point,
    dir: Point,
    max_t: f32,
    user_data: &mut U,
    visit: F,
) where
    F: FnMut(&mut U, &T, Box, f32) -> bool,
{
    if !o.initialized {
        return;
    }
    let end = point_add(origin, point_scale(dir, max_t));
    let seg = Box {
        min: Point {
            x: f32::min(origin.x, end.x),
            y: f32::min(origin.y, end.y),
            z: f32::min(origin.z, end.z),
        },
        max: Point {
            x: f32::max(origin.x, end.x),
            y: f32::max(origin.y, end.y),
            z: f32::max(origin.z, end.z),
        },
    };
    let mut visit = visit;
    ray_node(o, seg, origin, dir, max_t, user_data, &mut visit);
}

// ---------------------------------------------------------------------------
// Collect: query_* return a fresh slice of results allocated with the given
// allocator (context.allocator by default); callers delete it.
// (Rust: a fresh owned Vec; simply dropping it stands in for delete.)
// ---------------------------------------------------------------------------

// query_box returns every item whose box intersects query.
pub fn query_box<T: Clone>(o: &Octree<T>, query: Box) -> Vec<Item<T>> {
    let mut items: Vec<Item<T>> = Vec::new();
    for_each_box(
        o,
        query,
        &mut items,
        |items: &mut Vec<Item<T>>, data: &T, r#box: Box| -> bool {
            items.push(Item {
                r#box,
                data: data.clone(),
            });
            true
        },
    );
    items
}

// query_sphere returns every item whose box intersects the sphere.
pub fn query_sphere<T: Clone>(o: &Octree<T>, center: Point, radius: f32) -> Vec<Item<T>> {
    let mut items: Vec<Item<T>> = Vec::new();
    for_each_sphere(
        o,
        center,
        radius,
        &mut items,
        |items: &mut Vec<Item<T>>, data: &T, r#box: Box| -> bool {
            items.push(Item {
                r#box,
                data: data.clone(),
            });
            true
        },
    );
    items
}

// query_point returns every item whose box contains point.
pub fn query_point<T: Clone>(o: &Octree<T>, point: Point) -> Vec<Item<T>> {
    let mut items: Vec<Item<T>> = Vec::new();
    for_each_point(
        o,
        point,
        &mut items,
        |items: &mut Vec<Item<T>>, data: &T, r#box: Box| -> bool {
            items.push(Item {
                r#box,
                data: data.clone(),
            });
            true
        },
    );
    items
}

// query_ray returns every item the ray intersects, each as a Ray_Hit with its
// entry t. Results are in tree order, not sorted by t.
pub fn query_ray<T: Clone>(
    o: &Octree<T>,
    origin: Point,
    dir: Point,
    max_t: f32,
) -> Vec<Ray_Hit<T>> {
    let mut hits: Vec<Ray_Hit<T>> = Vec::new();
    for_each_ray(
        o,
        origin,
        dir,
        max_t,
        &mut hits,
        |hits: &mut Vec<Ray_Hit<T>>, data: &T, r#box: Box, t: f32| -> bool {
            hits.push(Ray_Hit {
                t,
                r#box,
                data: data.clone(),
            });
            true
        },
    );
    hits
}

// at_point returns the first item whose box contains point (inclusive), or
// ok == false when nothing is there. "First" is tree order, so only use this
// when at most one item can occupy the point.
//
// (Odin zero-initializes the hit to T{}; the port needs T: Default to
// reproduce the miss case.)
pub fn at_point<T: Clone + Default>(o: &Octree<T>, point: Point) -> (T, bool) {
    let mut ctx = (T::default(), false);
    for_each_point(
        o,
        point,
        &mut ctx,
        |ctx: &mut (T, bool), data: &T, _b: Box| -> bool {
            ctx.0 = data.clone();
            ctx.1 = true;
            false
        },
    );
    ctx
}

// ---------------------------------------------------------------------------
// Internals.
// ---------------------------------------------------------------------------

pub fn point_add(a: Point, b: Point) -> Point {
    Point {
        x: a.x + b.x,
        y: a.y + b.y,
        z: a.z + b.z,
    }
}

pub fn point_sub(a: Point, b: Point) -> Point {
    Point {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

pub fn point_scale(a: Point, s: f32) -> Point {
    Point {
        x: a.x * s,
        y: a.y * s,
        z: a.z * s,
    }
}

// is_leaf reports whether the node has no children yet.
pub fn is_leaf<T>(node: &Octree<T>) -> bool {
    for c in 0..8 {
        if node.children[c].is_some() {
            return false;
        }
    }
    true
}

// is_empty_subtree reports whether the node and everything below it holds no
// items, used to prune dead branches on remove.
pub fn is_empty_subtree<T>(node: &Octree<T>) -> bool {
    if !node.items.is_empty() {
        return false;
    }
    for c in 0..8 {
        if let Some(child) = &node.children[c] {
            if !is_empty_subtree(child) {
                return false;
            }
        }
    }
    true
}

// fits_in_child returns the index (0..7) of the child octant that fully
// contains box, or -1 when the box straddles this node's center planes (a
// loose item) or lies outside the node entirely (out-of-bounds at the root).
// The x bit selects the max-side half on x, the y bit on y, the z bit on z.
pub fn fits_in_child<T>(node: &Octree<T>, r#box: Box) -> isize {
    let half = point_scale(point_sub(node.bounds.max, node.bounds.min), 0.5);
    let cx = node.bounds.min.x + half.x;
    let cy = node.bounds.min.y + half.y;
    let cz = node.bounds.min.z + half.z;

    let mut child: usize = 0;
    if r#box.max.x <= cx {
        if r#box.min.x < node.bounds.min.x {
            return -1;
        }
    } else if r#box.min.x >= cx {
        if r#box.max.x > node.bounds.max.x {
            return -1;
        }
        child |= 1;
    } else {
        return -1;
    }
    if r#box.max.y <= cy {
        if r#box.min.y < node.bounds.min.y {
            return -1;
        }
    } else if r#box.min.y >= cy {
        if r#box.max.y > node.bounds.max.y {
            return -1;
        }
        child |= 2;
    } else {
        return -1;
    }
    if r#box.max.z <= cz {
        if r#box.min.z < node.bounds.min.z {
            return -1;
        }
    } else if r#box.min.z >= cz {
        if r#box.max.z > node.bounds.max.z {
            return -1;
        }
        child |= 4;
    } else {
        return -1;
    }
    child as isize
}

pub fn subdivide<T>(node: &mut Octree<T>) {
    let bounds = node.bounds;
    let center = point_scale(point_add(bounds.min, bounds.max), 0.5);
    for c in 0..8usize {
        let min = Point {
            x: if c & 1 == 1 { center.x } else { bounds.min.x },
            y: if c & 2 == 2 { center.y } else { bounds.min.y },
            z: if c & 4 == 4 { center.z } else { bounds.min.z },
        };
        let mut child = Heap_Box::new(Octree::default());
        child.bounds = Box {
            min,
            max: Point {
                x: if c & 1 == 1 { bounds.max.x } else { center.x },
                y: if c & 2 == 2 { bounds.max.y } else { center.y },
                z: if c & 4 == 4 { bounds.max.z } else { center.z },
            },
        };
        child.depth = node.depth + 1;
        child.item_capacity = node.item_capacity;
        child.max_depth = node.max_depth;
        child.initialized = true;
        child.items = Vec::with_capacity(node.item_capacity as usize);
        node.children[c] = Some(child);
    }
}

// insert_node descends the tree placing box+data. On a full leaf it first
// subdivides, drains its overflow items down the new children (straddlers
// stay on the node), and then places the new item the same way.
pub fn insert_node<T>(node: &mut Octree<T>, r#box: Box, data: T) {
    if is_leaf(node) {
        if (node.items.len() as isize) < node.item_capacity || node.depth >= node.max_depth {
            node.items.push(Item { r#box, data });
            return;
        }
        subdivide(node);
        // Drain the bucket top-down. Items that fit a child descend; items
        // that straddle this node's center planes (loose) are collected and
        // re-stored after the loop — pushing them straight back into
        // node.items would re-pop them forever.
        let mut overflow: Vec<Item<T>> = Vec::new();
        while !node.items.is_empty() {
            let item = node.items.pop().unwrap();
            let c = fits_in_child(node, item.r#box);
            if c >= 0 {
                if let Some(child) = &mut node.children[c as usize] {
                    insert_node(child, item.r#box, item.data);
                }
            } else {
                overflow.push(item);
            }
        }
        for it in overflow {
            node.items.push(it);
        }
    }
    let c = fits_in_child(node, r#box);
    if c >= 0 {
        if let Some(child) = &mut node.children[c as usize] {
            insert_node(child, r#box, data);
        }
    } else {
        node.items.push(Item { r#box, data });
    }
}

pub fn remove_node<T, F>(node: &mut Octree<T>, predicate: &mut F) -> isize
where
    F: FnMut(&T) -> bool,
{
    let mut removed: isize = 0;
    let mut i: usize = 0;
    while i < node.items.len() {
        if predicate(&node.items[i].data) {
            // unordered_remove: swap the last element into the hole.
            node.items.swap_remove(i);
            removed += 1;
        } else {
            i += 1;
        }
    }
    for c in 0..8usize {
        if let Some(mut child) = node.children[c].take() {
            removed += remove_node(&mut child, predicate);
            if is_empty_subtree(&child) {
                destroy(&mut child);
                // free(child, node.allocator): dropping the Box frees the
                // node; the already-taken slot is the `children[c] = nil`.
                drop(child);
                continue;
            }
            node.children[c] = Some(child);
        }
    }
    removed
}

pub fn node_count_node<T>(node: &Octree<T>) -> isize {
    let mut total: isize = 1;
    for c in 0..8usize {
        if let Some(child) = &node.children[c] {
            total += node_count_node(child);
        }
    }
    total
}

pub fn for_each_node<T, U, F>(node: &Octree<T>, user_data: &mut U, visit: &mut F)
where
    F: FnMut(&mut U, &T, Box) -> bool,
{
    for item in &node.items {
        if !visit(user_data, &item.data, item.r#box) {
            return;
        }
    }
    for c in 0..8usize {
        if let Some(child) = &node.children[c] {
            for_each_node(child, user_data, visit);
        }
    }
}

// query_node visits items in node or any child whose bounds intersect query.
// Returns false to stop the whole traversal when visit says so.
pub fn query_node<T, U, F>(node: &Octree<T>, query: Box, user_data: &mut U, visit: &mut F) -> bool
where
    F: FnMut(&mut U, &T, Box) -> bool,
{
    for item in &node.items {
        if box_intersects(item.r#box, query) {
            if !visit(user_data, &item.data, item.r#box) {
                return false;
            }
        }
    }
    for c in 0..8usize {
        if let Some(child) = &node.children[c] {
            if !box_intersects(child.bounds, query) {
                continue;
            }
            if !query_node(child, query, user_data, visit) {
                return false;
            }
        }
    }
    true
}

// sphere_box_intersects is the exact sphere-vs-AABB test: the sphere center
// clamped onto the box surface must be within radius.
pub fn sphere_box_intersects(center: Point, radius: f32, b: Box) -> bool {
    let closest = Point {
        x: center.x.clamp(b.min.x, b.max.x),
        y: center.y.clamp(b.min.y, b.max.y),
        z: center.z.clamp(b.min.z, b.max.z),
    };
    let dx = closest.x - center.x;
    let dy = closest.y - center.y;
    let dz = closest.z - center.z;
    dx * dx + dy * dy + dz * dz <= radius * radius
}

pub fn sphere_node<T, U, F>(
    node: &Octree<T>,
    center: Point,
    radius: f32,
    sbox: Box,
    user_data: &mut U,
    visit: &mut F,
) -> bool
where
    F: FnMut(&mut U, &T, Box) -> bool,
{
    for item in &node.items {
        if box_intersects(item.r#box, sbox) && sphere_box_intersects(center, radius, item.r#box) {
            if !visit(user_data, &item.data, item.r#box) {
                return false;
            }
        }
    }
    for c in 0..8usize {
        if let Some(child) = &node.children[c] {
            if !box_intersects(child.bounds, sbox) {
                continue;
            }
            if !sphere_node(child, center, radius, sbox, user_data, visit) {
                return false;
            }
        }
    }
    true
}

pub fn point_node<T, U, F>(node: &Octree<T>, p: Point, user_data: &mut U, visit: &mut F) -> bool
where
    F: FnMut(&mut U, &T, Box) -> bool,
{
    for item in &node.items {
        if box_contains_point(item.r#box, p) {
            if !visit(user_data, &item.data, item.r#box) {
                return false;
            }
        }
    }
    for c in 0..8usize {
        if let Some(child) = &node.children[c] {
            if !box_contains_point(child.bounds, p) {
                continue;
            }
            if !point_node(child, p, user_data, visit) {
                return false;
            }
        }
    }
    true
}

pub fn ray_node<T, U, F>(
    node: &Octree<T>,
    seg: Box,
    origin: Point,
    dir: Point,
    max_t: f32,
    user_data: &mut U,
    visit: &mut F,
) -> bool
where
    F: FnMut(&mut U, &T, Box, f32) -> bool,
{
    for item in &node.items {
        if box_intersects(item.r#box, seg) {
            let (t, ok) = ray_hits_box(origin, dir, item.r#box, max_t);
            if ok {
                if !visit(user_data, &item.data, item.r#box, t) {
                    return false;
                }
            }
        }
    }
    for c in 0..8usize {
        if let Some(child) = &node.children[c] {
            if !box_intersects(child.bounds, seg) {
                continue;
            }
            if !ray_node(child, seg, origin, dir, max_t, user_data, visit) {
                return false;
            }
        }
    }
    true
}
