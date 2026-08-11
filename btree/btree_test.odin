package btree

import "core:testing"
import "core:math/rand"
import "core:mem"

int_less :: proc(a, b: int) -> bool {
	return a < b
}

int_range :: proc(s: int, reverse: bool, allocator := context.allocator) -> []int {
	out := make([]int, s, allocator)
	for i in 0 ..< s {
		v := i
		if reverse {
			v = s - i - 1
		}
		out[i] = v
	}
	return out
}

int_all :: proc(t: ^BTree(int), allocator := context.allocator) -> []int {
	out := make([dynamic]int, allocator)
	context.user_ptr = &out
	btree_ascend(t, proc(v: int) -> bool {
		arr := cast(^[dynamic]int)context.user_ptr
		append(arr, v)
		return true
	})
	return out[:]
}

int_all_rev :: proc(t: ^BTree(int), allocator := context.allocator) -> []int {
	out := make([dynamic]int, allocator)
	context.user_ptr = &out
	btree_descend(t, proc(v: int) -> bool {
		arr := cast(^[dynamic]int)context.user_ptr
		append(arr, v)
		return true
	})
	return out[:]
}

slice_equal :: proc(a, b: []int) -> bool {
	if len(a) != len(b) do return false
	for i in 0 ..< len(a) {
		if a[i] != b[i] do return false
	}
	return true
}

@(test)
test_basic :: proc(t: ^testing.T) {
	tr := btree_new(2, int_less)
	defer btree_destroy(tr)
	for i in 0 ..< 100 {
		x, replaced := btree_replace_or_insert(tr, i)
		testing.expect(t, !replaced && x == 0, "insert should not replace")
	}
	testing.expect(t, btree_len(tr) == 100, "length")
	for i in 0 ..< 100 {
		v, ok := btree_get(tr, i)
		testing.expect(t, ok && v == i, "get")
	}
	v, ok := btree_min(tr)
	testing.expect(t, ok && v == 0, "min")
	v, ok = btree_max(tr)
	testing.expect(t, ok && v == 99, "max")
	got := int_all(tr)
	defer delete(got)
	want := int_range(100, false)
	defer delete(want)
	testing.expect(t, slice_equal(got, want), "ascend order")
	got2 := int_all_rev(tr)
	defer delete(got2)
	want2 := int_range(100, true)
	defer delete(want2)
	testing.expect(t, slice_equal(got2, want2), "descend order")
}

@(test)
test_replace_and_delete :: proc(t: ^testing.T) {
	tr := btree_new_ordered(int, 2)
	defer btree_destroy(tr)
	for i in 0 ..< 100 {
		btree_replace_or_insert(tr, i)
	}
	for i in 0 ..< 100 {
		x, replaced := btree_replace_or_insert(tr, i)
		testing.expect(t, replaced && x == i, "replace should return old")
	}
	for i in 0 ..< 100 {
		v, ok := btree_delete(tr, i)
		testing.expect(t, ok && v == i, "delete should return item")
	}
	testing.expect(t, btree_len(tr) == 0, "empty after delete")
}

@(test)
test_delete_min_max :: proc(t: ^testing.T) {
	tr := btree_new_ordered(int, 3)
	defer btree_destroy(tr)
	p := rand.perm(100)
	defer delete(p)
	for v in p {
		btree_replace_or_insert(tr, v)
	}
	got := make([dynamic]int, context.allocator)
	defer delete(got)
	for {
		v, ok := btree_delete_min(tr)
		if !ok do break
		append(&got, v)
	}
	want := int_range(100, false)
	defer delete(want)
	testing.expect(t, slice_equal(got[:], want), "delete min order")
}

@(test)
test_clone :: proc(t: ^testing.T) {
	tr := btree_new_ordered(int, 2)
	defer btree_destroy(tr)
	for i in 0 ..< 1000 {
		btree_replace_or_insert(tr, i)
	}
	clone := btree_clone(tr)
	defer btree_destroy(clone)
	for i in 0 ..< 1000 {
		btree_delete(tr, i)
	}
	testing.expect(t, btree_len(tr) == 0, "original emptied")
	testing.expect(t, btree_len(clone) == 1000, "clone keeps items")
	for i in 0 ..< 1000 {
		v, ok := btree_get(clone, i)
		testing.expect(t, ok && v == i, "clone get")
	}
}

@(test)
test_clone_concurrent :: proc(t: ^testing.T) {
	tr := btree_new_ordered(int, 4)
	trees := make([dynamic]^BTree(int), context.allocator)
	defer {
		for tree in trees {
			btree_destroy(tree)
		}
		delete(trees)
	}
	p := rand.perm(2000)
	defer delete(p)
	append(&trees, tr)
	for i in 0 ..< 2000 {
		btree_replace_or_insert(tr, p[i])
		if i % 400 == 0 && i != 0 {
			append(&trees, btree_clone(tr))
		}
	}
	want := int_range(2000, false)
	defer delete(want)
	for idx in 0 ..< len(trees) {
		tree := trees[idx]
		want_this := make([dynamic]int, context.allocator)
		for v in want {
			_, ok := btree_get(tree, v)
			if ok {
				append(&want_this, v)
			}
		}
		got := int_all(tree)
		ok := slice_equal(got, want_this[:])
		delete(got)
		delete(want_this)
		testing.expect(t, ok, "clone contents equal")
	}
}

// ---------------------------------------------------------------------------
// Ranged and early-terminating iteration helpers.
// ---------------------------------------------------------------------------

int_iter_ctx :: struct {
	arr:      [dynamic]int,
	stop:     int,
	has_stop: bool,
}

asc_cb :: proc(v: int) -> bool {
	c := cast(^int_iter_ctx)context.user_ptr
	if c.has_stop && v > c.stop {
		return false
	}
	append(&c.arr, v)
	return true
}

desc_cb :: proc(v: int) -> bool {
	c := cast(^int_iter_ctx)context.user_ptr
	if c.has_stop && v < c.stop {
		return false
	}
	append(&c.arr, v)
	return true
}

// lo is the lower bound (inclusive for greater-or-equal, exclusive for
// greater-than), hi is the upper bound (exclusive for less-than, inclusive for
// less-or-equal).
Ascend_Variant :: enum {
	All,
	Range,
	Less_Than,
	Greater_Or_Equal,
}

collect_asc :: proc(
	t: ^BTree(int),
	variant: Ascend_Variant,
	lo, hi: int,
	stop_at: int,
	has_stop: bool,
	allocator := context.allocator,
) -> []int {
	c := int_iter_ctx{arr = make([dynamic]int, allocator), stop = stop_at, has_stop = has_stop}
	context.user_ptr = &c
	switch variant {
	case .All:
		btree_ascend(t, asc_cb)
	case .Range:
		btree_ascend_range(t, lo, hi, asc_cb)
	case .Less_Than:
		btree_ascend_less_than(t, hi, asc_cb)
	case .Greater_Or_Equal:
		btree_ascend_greater_or_equal(t, lo, asc_cb)
	}
	return c.arr[:]
}

Descend_Variant :: enum {
	All,
	Range,
	Less_Or_Equal,
	Greater_Than,
}

collect_desc :: proc(
	t: ^BTree(int),
	variant: Descend_Variant,
	lo, hi: int,
	stop_at: int,
	has_stop: bool,
	allocator := context.allocator,
) -> []int {
	c := int_iter_ctx{arr = make([dynamic]int, allocator), stop = stop_at, has_stop = has_stop}
	context.user_ptr = &c
	switch variant {
	case .All:
		btree_descend(t, desc_cb)
	case .Range:
		btree_descend_range(t, hi, lo, desc_cb)
	case .Less_Or_Equal:
		btree_descend_less_or_equal(t, hi, desc_cb)
	case .Greater_Than:
		btree_descend_greater_than(t, lo, desc_cb)
	}
	return c.arr[:]
}

want_range :: proc(lo, hi: int, allocator := context.allocator) -> []int {
	out := make([]int, hi - lo, allocator)
	for i in 0 ..< hi - lo {
		out[i] = lo + i
	}
	return out
}

want_range_rev :: proc(lo, hi: int, allocator := context.allocator) -> []int {
	out := make([]int, hi - lo, allocator)
	for i in 0 ..< hi - lo {
		out[i] = hi - i - 1
	}
	return out
}

@(test)
test_delete_max :: proc(t: ^testing.T) {
	tr := btree_new_ordered(int, 3)
	defer btree_destroy(tr)
	p := rand.perm(100)
	defer delete(p)
	for v in p {
		btree_replace_or_insert(tr, v)
	}
	got := make([dynamic]int, context.allocator)
	defer delete(got)
	for {
		v, ok := btree_delete_max(tr)
		if !ok do break
		append(&got, v)
	}
	for i in 0 ..< len(got)/2 {
		got[i], got[len(got)-i-1] = got[len(got)-i-1], got[i]
	}
	want := int_range(100, false)
	defer delete(want)
	testing.expect(t, slice_equal(got[:], want), "delete max order")
}

@(test)
test_empty_operations :: proc(t: ^testing.T) {
	tr := btree_new_ordered(int, 2)
	defer btree_destroy(tr)
	_, ok := btree_min(tr)
	testing.expect(t, !ok, "min empty")
	_, ok = btree_max(tr)
	testing.expect(t, !ok, "max empty")
	_, ok = btree_delete_min(tr)
	testing.expect(t, !ok, "delete min empty")
	_, ok = btree_delete_max(tr)
	testing.expect(t, !ok, "delete max empty")
	_, ok = btree_delete(tr, 5)
	testing.expect(t, !ok, "delete empty")
	testing.expect(t, btree_len(tr) == 0, "len zero")
}

@(test)
test_ascend_range :: proc(t: ^testing.T) {
	tr := btree_new(2, int_less)
	defer btree_destroy(tr)
	p := rand.perm(100)
	defer delete(p)
	for v in p {
		btree_replace_or_insert(tr, v)
	}
	got := collect_asc(tr, .Range, 40, 60, -1, false)
	defer delete(got)
	want := want_range(40, 60)
	defer delete(want)
	testing.expect(t, slice_equal(got, want), "ascend range")

	got2 := collect_asc(tr, .Range, 40, 60, 50, true)
	defer delete(got2)
	want2 := want_range(40, 51)
	defer delete(want2)
	testing.expect(t, slice_equal(got2, want2), "ascend range early stop")
}

@(test)
test_descend_range :: proc(t: ^testing.T) {
	tr := btree_new(2, int_less)
	defer btree_destroy(tr)
	p := rand.perm(100)
	defer delete(p)
	for v in p {
		btree_replace_or_insert(tr, v)
	}
	got := collect_desc(tr, .Range, 40, 60, -1, false)
	defer delete(got)
	want := want_range_rev(41, 61)
	defer delete(want)
	testing.expect(t, slice_equal(got, want), "descend range")

	got2 := collect_desc(tr, .Range, 40, 60, 50, true)
	defer delete(got2)
	want2 := want_range_rev(50, 61)
	defer delete(want2)
	testing.expect(t, slice_equal(got2, want2), "descend range early stop")
}

@(test)
test_ascend_less_than :: proc(t: ^testing.T) {
	tr := btree_new_ordered(int, 3)
	defer btree_destroy(tr)
	p := rand.perm(100)
	defer delete(p)
	for v in p {
		btree_replace_or_insert(tr, v)
	}
	got := collect_asc(tr, .Less_Than, -1, 60, -1, false)
	defer delete(got)
	want := want_range(0, 60)
	defer delete(want)
	testing.expect(t, slice_equal(got, want), "ascend less than")

	got2 := collect_asc(tr, .Less_Than, -1, 60, 50, true)
	defer delete(got2)
	want2 := want_range(0, 51)
	defer delete(want2)
	testing.expect(t, slice_equal(got2, want2), "ascend less than early stop")
}

@(test)
test_descend_less_or_equal :: proc(t: ^testing.T) {
	tr := btree_new_ordered(int, 3)
	defer btree_destroy(tr)
	p := rand.perm(100)
	defer delete(p)
	for v in p {
		btree_replace_or_insert(tr, v)
	}
	got := collect_desc(tr, .Less_Or_Equal, -1, 40, -1, false)
	defer delete(got)
	want := want_range_rev(0, 41)
	defer delete(want)
	testing.expect(t, slice_equal(got, want), "descend less or equal")

	got2 := collect_desc(tr, .Less_Or_Equal, -1, 60, 50, true)
	defer delete(got2)
	want2 := want_range_rev(50, 61)
	defer delete(want2)
	testing.expect(t, slice_equal(got2, want2), "descend less or equal early stop")
}

@(test)
test_ascend_greater_or_equal :: proc(t: ^testing.T) {
	tr := btree_new_ordered(int, 3)
	defer btree_destroy(tr)
	p := rand.perm(100)
	defer delete(p)
	for v in p {
		btree_replace_or_insert(tr, v)
	}
	got := collect_asc(tr, .Greater_Or_Equal, 40, -1, -1, false)
	defer delete(got)
	want := want_range(40, 100)
	defer delete(want)
	testing.expect(t, slice_equal(got, want), "ascend greater or equal")

	got2 := collect_asc(tr, .Greater_Or_Equal, 40, -1, 50, true)
	defer delete(got2)
	want2 := want_range(40, 51)
	defer delete(want2)
	testing.expect(t, slice_equal(got2, want2), "ascend greater or equal early stop")
}

@(test)
test_descend_greater_than :: proc(t: ^testing.T) {
	tr := btree_new_ordered(int, 3)
	defer btree_destroy(tr)
	p := rand.perm(100)
	defer delete(p)
	for v in p {
		btree_replace_or_insert(tr, v)
	}
	got := collect_desc(tr, .Greater_Than, 40, -1, -1, false)
	defer delete(got)
	want := want_range_rev(41, 100)
	defer delete(want)
	testing.expect(t, slice_equal(got, want), "descend greater than")

	got2 := collect_desc(tr, .Greater_Than, 40, -1, 50, true)
	defer delete(got2)
	want2 := want_range_rev(50, 100)
	defer delete(want2)
	testing.expect(t, slice_equal(got2, want2), "descend greater than early stop")
}

@(test)
test_clear_reuse :: proc(t: ^testing.T) {
	tr := btree_new_ordered(int, 3)
	defer btree_destroy(tr)
	p := rand.perm(500)
	defer delete(p)
	for v in p {
		btree_replace_or_insert(tr, v)
	}
	testing.expect(t, btree_len(tr) == 500, "len before clear")
	btree_clear(tr, true)
	testing.expect(t, btree_len(tr) == 0, "len after clear")
	_, ok := btree_min(tr)
	testing.expect(t, !ok, "min empty after clear")
	for i in 0 ..< 500 {
		btree_replace_or_insert(tr, i)
	}
	testing.expect(t, btree_len(tr) == 500, "len after refill")
	for i in 0 ..< 500 {
		v, ok := btree_get(tr, i)
		testing.expect(t, ok && v == i, "get after refill")
	}
}

@(test)
test_free_list_shared :: proc(t: ^testing.T) {
	fl := free_list_new(int, 2000)
	tr := btree_new_with_free_list(2, int_less, fl)
	for i in 0 ..< 500 {
		btree_replace_or_insert(tr, i)
	}
	cl := btree_clone(tr)
	btree_delete(tr, 250)
	testing.expect(t, btree_len(tr) == 499, "original len after delete")
	testing.expect(t, btree_len(cl) == 500, "clone len unchanged")
	v, ok := btree_get(cl, 250)
	testing.expect(t, ok && v == 250, "clone retains deleted item")
	btree_clear(tr, true)
	testing.expect(t, btree_len(tr) == 0, "clear original")
	testing.expect(t, btree_len(cl) == 500, "clone unaffected by clear")
	btree_destroy(tr)
	btree_destroy(cl)
	free_list_destroy(fl)
}

@(test)
test_no_leaks :: proc(t: ^testing.T) {
	track: mem.Tracking_Allocator
	mem.tracking_allocator_init(&track, context.allocator)
	defer mem.tracking_allocator_destroy(&track)
	context.allocator = mem.tracking_allocator(&track)

	for deg in 2 ..< 6 {
		tr := btree_new(deg, int_less)
		for i in 0 ..< 1000 {
			btree_replace_or_insert(tr, i)
		}
		cl := btree_clone(tr)
		for i in 0 ..< 1000 {
			btree_delete(tr, i)
		}
		btree_destroy(cl)
		btree_destroy(tr)
	}

	fl := free_list_new(int, 500)
	tr2 := btree_new_with_free_list(3, int_less, fl)
	for i in 0 ..< 1000 {
		btree_replace_or_insert(tr2, i)
	}
	btree_clear(tr2, true)
	for i in 0 ..< 1000 {
		btree_replace_or_insert(tr2, i)
	}
	btree_destroy(tr2)
	free_list_destroy(fl)

	leaked := 0
	for _, leak in track.allocation_map {
		leaked += 1
	}
	testing.expectf(t, leaked == 0, "%v allocations leaked", leaked)
}

@(test)
test_allocator_respected :: proc(t: ^testing.T) {
	tree_track: mem.Tracking_Allocator
	mem.tracking_allocator_init(&tree_track, context.allocator)
	defer mem.tracking_allocator_destroy(&tree_track)
	tree_alloc := mem.tracking_allocator(&tree_track)

	other_track: mem.Tracking_Allocator
	mem.tracking_allocator_init(&other_track, tree_alloc)
	defer mem.tracking_allocator_destroy(&other_track)
	other_alloc := mem.tracking_allocator(&other_track)

	tr := btree_new_ordered(int, 3, tree_alloc)

	context.allocator = other_alloc
	for i in 0 ..< 300 {
		btree_replace_or_insert(tr, i)
	}
	for i in 0 ..< 300 {
		btree_delete(tr, i)
	}
	for i in 0 ..< 300 {
		btree_replace_or_insert(tr, i)
	}
	cl := btree_clone(tr, other_alloc)
	for i in 0 ..< 300 {
		btree_delete(tr, i)
	}
	btree_destroy(cl)
	context.allocator = tree_alloc
	btree_destroy(tr)

	leaked := 0
	for _, leak in other_track.allocation_map {
		leaked += 1
	}
	testing.expectf(t, leaked == 0, "tree storage allocated %v times from ambient context", leaked)
}
