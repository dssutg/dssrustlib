package btree

import "core:testing"
import "core:math/rand"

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
