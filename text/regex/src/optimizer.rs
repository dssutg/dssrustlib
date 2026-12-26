//! Optimizer for the regular expression AST.
//! It transforms the parsed AST without compiling it, reducing branching where possible:
//! Rust ownership makes each optimization step consume a node and return its replacement, with the same resulting tree shape.
//! - Class simplification, class reduction and range construction/merging - Alternation to optional, alternation reduction and alternation to class - Class union and wildcard reduction - Common suffix and common prefix elimination - `.*$` and `.+$` composition into the match-all escape node

use crate::common;
use crate::parser;
pub use crate::parser::{
    Node, Node_Alternation, Node_Anchor, Node_Concatenation, Node_Group, Node_Match_All_And_Escape,
    Node_Optional, Node_Optional_Non_Greedy, Node_Repeat_N, Node_Repeat_One,
    Node_Repeat_One_Non_Greedy, Node_Repeat_Zero, Node_Repeat_Zero_Non_Greedy, Node_Rune,
    Node_Rune_Class, Node_Wildcard, Node_Word_Boundary, Rune_Class_Data, Rune_Class_Range,
};

/// Returns true when `node` is a wildcard.
fn is_wildcard(node: &Node) -> bool {
    match node {
        Some(boxed) => return matches!(&**boxed, parser::Node_Kind::Wildcard(_)),
        None => return false,
    }
}

/// Returns true when `node` is a wildcard.
fn is_rune(node: &Node) -> bool {
    match node {
        Some(boxed) => return matches!(&**boxed, parser::Node_Kind::Rune(_)),
        None => return false,
    }
}

/// Returns true when `node` is a rune class.
fn is_class(node: &Node) -> bool {
    match node {
        Some(boxed) => return matches!(&**boxed, parser::Node_Kind::Rune_Class(_)),
        None => return false,
    }
}

/// Returns true when `node` is a concatenation.
fn is_concatenation(node: &Node) -> bool {
    match node {
        Some(boxed) => return matches!(&**boxed, parser::Node_Kind::Concatenation(_)),
        None => return false,
    }
}

/// Returns true when `node` is a `.*` node.
fn is_repeat_zero_wildcard(node: &Node) -> bool {
    match node {
        Some(boxed) => {
            return matches!(&**boxed, parser::Node_Kind::Repeat_Zero(repeat) if is_wildcard(&repeat.inner));
        }
        None => return false,
    }
}

/// Returns true when `node` is a `.+` node.
fn is_repeat_one_wildcard(node: &Node) -> bool {
    match node {
        Some(boxed) => {
            return matches!(&**boxed, parser::Node_Kind::Repeat_One(repeat) if is_wildcard(&repeat.inner));
        }
        None => return false,
    }
}

/// Returns true when `node` is a `$` anchor.
fn is_anchor_end(node: &Node) -> bool {
    match node {
        Some(boxed) => {
            return matches!(&**boxed, parser::Node_Kind::Anchor(anchor) if !anchor.start)
        }
        None => return false,
    }
}

/// Returns the rune data of a rune node, if `node` is one.
fn rune_data(node: &Node) -> Option<i32> {
    let Some(boxed) = node else {
        return None;
    };
    let parser::Node_Kind::Rune(rune) = &**boxed else {
        return None;
    };
    return Some(rune.data);
}

/// Borrows the concatenation payload when `node` is one.
fn concatenation_ref(node: &Node) -> Option<&Node_Concatenation> {
    let Some(boxed) = node else {
        return None;
    };
    let parser::Node_Kind::Concatenation(concat) = &**boxed else {
        return None;
    };
    return Some(concat);
}

/// Takes the boxed payload of a node that is known to be present.
fn take_boxed(node: Node) -> Box<parser::Node_Kind> {
    let Some(boxed) = node else {
        unreachable!("expected present node");
    };
    return boxed;
}

/// Sorts rune values in ascending order with insertion sort.
fn sort_runes(runes: &mut [i32]) {
    let mut i = 1usize;
    while i < runes.len() {
        let key = runes[i];
        let mut j = i;
        while j > 0 && key < runes[j - 1] {
            runes[j] = runes[j - 1];
            j -= 1;
        }
        runes[j] = key;
        i += 1;
    }
    return;
}

/// Returns true when `i` sorts before `j` by lower bound.
fn class_range_sorter(i: &Rune_Class_Range, j: &Rune_Class_Range) -> bool {
    return i.lower < j.lower;
}

/// Sorts class ranges by lower bound with a stable insertion sort.
fn sort_ranges(ranges: &mut [Rune_Class_Range]) {
    let mut i = 1usize;
    while i < ranges.len() {
        let key = ranges[i];
        let mut j = i;
        while j > 0 && class_range_sorter(&key, &ranges[j - 1]) {
            ranges[j] = ranges[j - 1];
            j -= 1;
        }
        ranges[j] = key;
        i += 1;
    }
    return;
}

/// Optimizes one subtree, returning the replacement node and change count.
pub fn optimize_subtree(tree: Node, flags: common::Flags) -> (Node, usize) {
    let boxed = match tree {
        Some(value) => value,
        None => return (None, 0),
    };

    let mut changes: usize = 0;

    match *boxed {
        // No direct optimization possible on these nodes:
        parser::Node_Kind::Rune(node) => {
            return (Some(Box::new(parser::Node_Kind::Rune(node))), 0);
        }
        parser::Node_Kind::Wildcard(node) => {
            return (Some(Box::new(parser::Node_Kind::Wildcard(node))), 0);
        }
        parser::Node_Kind::Anchor(node) => {
            return (Some(Box::new(parser::Node_Kind::Anchor(node))), 0);
        }
        parser::Node_Kind::Word_Boundary(node) => {
            return (Some(Box::new(parser::Node_Kind::Word_Boundary(node))), 0);
        }
        parser::Node_Kind::Match_All_And_Escape(node) => {
            return (
                Some(Box::new(parser::Node_Kind::Match_All_And_Escape(node))),
                0,
            );
        }

        parser::Node_Kind::Concatenation(mut concat) => {
            // Composition: Consume All to Anchored End
            // `.*$` => <special opcode> `.+$` => `.` <special opcode>
            if !flags.has(common::Flag::Multiline) && concat.nodes.len() >= 2 {
                let i = concat.nodes.len() - 2;

                if is_repeat_zero_wildcard(&concat.nodes[i]) && is_anchor_end(&concat.nodes[i + 1])
                {
                    concat.nodes[i] = Some(Box::new(parser::Node_Kind::Match_All_And_Escape(
                        Node_Match_All_And_Escape {},
                    )));
                    concat.nodes.remove(i + 1);
                    changes += 1;
                } else if is_repeat_one_wildcard(&concat.nodes[i])
                    && is_anchor_end(&concat.nodes[i + 1])
                {
                    let old = match concat.nodes[i].take() {
                        Some(value) => value,
                        None => unreachable!(),
                    };
                    let parser::Node_Kind::Repeat_One(repeat) = *old else {
                        unreachable!();
                    };
                    concat.nodes[i] = repeat.inner;
                    concat.nodes[i + 1] = Some(Box::new(parser::Node_Kind::Match_All_And_Escape(
                        Node_Match_All_And_Escape {},
                    )));
                    changes += 1;
                }
            }

            // Only recursive optimizations:
            let mut i = 0usize;
            while i < concat.nodes.len() {
                let subnode = concat.nodes[i].take();
                let (new_subnode, subnode_changes) = optimize_subtree(subnode, flags);
                changes += subnode_changes;
                if new_subnode.is_none() {
                    concat.nodes.remove(i);
                    changes += 1;
                } else {
                    concat.nodes[i] = new_subnode;
                    i += 1;
                }
            }

            if concat.nodes.len() == 1 {
                let only = concat.nodes.remove(0);
                return (only, changes + 1);
            } else if concat.nodes.is_empty() {
                return (None, changes + 1);
            }
            return (
                Some(Box::new(parser::Node_Kind::Concatenation(concat))),
                changes,
            );
        }

        parser::Node_Kind::Repeat_Zero(mut repeat) => {
            let (inner, inner_changes) = optimize_subtree(repeat.inner, flags);
            changes = inner_changes;
            if inner.is_none() {
                return (None, changes + 1);
            }
            repeat.inner = inner;
            return (
                Some(Box::new(parser::Node_Kind::Repeat_Zero(repeat))),
                changes,
            );
        }
        parser::Node_Kind::Repeat_Zero_Non_Greedy(mut repeat) => {
            let (inner, inner_changes) = optimize_subtree(repeat.inner, flags);
            changes = inner_changes;
            if inner.is_none() {
                return (None, changes + 1);
            }
            repeat.inner = inner;
            return (
                Some(Box::new(parser::Node_Kind::Repeat_Zero_Non_Greedy(repeat))),
                changes,
            );
        }
        parser::Node_Kind::Repeat_One(mut repeat) => {
            let (inner, inner_changes) = optimize_subtree(repeat.inner, flags);
            changes = inner_changes;
            if inner.is_none() {
                return (None, changes + 1);
            }
            repeat.inner = inner;
            return (
                Some(Box::new(parser::Node_Kind::Repeat_One(repeat))),
                changes,
            );
        }
        parser::Node_Kind::Repeat_One_Non_Greedy(mut repeat) => {
            let (inner, inner_changes) = optimize_subtree(repeat.inner, flags);
            changes = inner_changes;
            if inner.is_none() {
                return (None, changes + 1);
            }
            repeat.inner = inner;
            return (
                Some(Box::new(parser::Node_Kind::Repeat_One_Non_Greedy(repeat))),
                changes,
            );
        }
        parser::Node_Kind::Repeat_N(mut repeat) => {
            let (inner, inner_changes) = optimize_subtree(repeat.inner, flags);
            changes = inner_changes;
            if inner.is_none() {
                return (None, changes + 1);
            }
            repeat.inner = inner;
            return (Some(Box::new(parser::Node_Kind::Repeat_N(repeat))), changes);
        }
        parser::Node_Kind::Optional(mut optional) => {
            let (inner, inner_changes) = optimize_subtree(optional.inner, flags);
            changes = inner_changes;
            if inner.is_none() {
                return (None, changes + 1);
            }
            optional.inner = inner;
            return (
                Some(Box::new(parser::Node_Kind::Optional(optional))),
                changes,
            );
        }
        parser::Node_Kind::Optional_Non_Greedy(mut optional) => {
            let (inner, inner_changes) = optimize_subtree(optional.inner, flags);
            changes = inner_changes;
            if inner.is_none() {
                return (None, changes + 1);
            }
            optional.inner = inner;
            return (
                Some(Box::new(parser::Node_Kind::Optional_Non_Greedy(optional))),
                changes,
            );
        }

        parser::Node_Kind::Group(mut group) => {
            let (inner, inner_changes) = optimize_subtree(group.inner, flags);
            changes = inner_changes;

            if inner.is_none() {
                return (None, changes + 1);
            }
            group.inner = inner;

            if !group.capture {
                return (group.inner, changes + 1);
            }
            return (Some(Box::new(parser::Node_Kind::Group(group))), changes);
        }

        parser::Node_Kind::Rune_Class(mut class) => {
            // Class Simplification: `[aab]` => `[ab]`, `[aa]` => `[a]`
            let mut seen: Vec<i32> = Vec::with_capacity(class.data.runes.len());
            let mut ri = 0usize;
            while ri < class.data.runes.len() {
                let r = class.data.runes[ri];
                let mut found = false;
                let mut j = 0usize;
                while j < seen.len() {
                    if seen[j] == r {
                        found = true;
                        break;
                    }
                    j += 1;
                }
                if !found {
                    seen.push(r);
                }
                ri += 1;
            }

            if seen.len() != class.data.runes.len() {
                class.data.runes = seen;
                changes += 1;
            }

            // Class Reduction: `[a]` => `a`
            if !class.negating && class.data.runes.len() == 1 && class.data.ranges.is_empty() {
                let only_rune = class.data.runes[0];
                let node = Node_Rune { data: only_rune };
                return (Some(Box::new(parser::Node_Kind::Rune(node))), changes + 1);
            }

            // Range Construction: `[abc]` => `[a-c]`
            sort_runes(&mut class.data.runes);
            if class.data.runes.len() > 1 {
                let mut new_range = Rune_Class_Range {
                    lower: class.data.runes[0],
                    upper: class.data.runes[0],
                };

                let mut i = 1usize;
                while i < class.data.runes.len() {
                    let r = class.data.runes[i];
                    if new_range.lower == -1 {
                        new_range = Rune_Class_Range { lower: r, upper: r };
                        i += 1;
                        continue;
                    }

                    if r == new_range.lower - 1 {
                        new_range.lower -= 1;
                        class.data.runes.remove(i);
                        changes += 1;
                    } else if r == new_range.upper + 1 {
                        new_range.upper += 1;
                        class.data.runes.remove(i);
                        changes += 1;
                    } else if new_range.lower != new_range.upper {
                        class.data.ranges.push(new_range);
                        new_range = Rune_Class_Range {
                            lower: -1,
                            upper: -1,
                        };
                        changes += 1;
                        i += 1;
                    } else {
                        i += 1;
                    }
                }

                if new_range.lower != new_range.upper {
                    class.data.ranges.push(new_range);
                    changes += 1;
                }
            }

            // Rune Merging into Range: `[aa-c]` => `[a-c]`
            let ranges_len = class.data.ranges.len();
            let mut k = 0usize;
            while k < ranges_len {
                let lower = class.data.ranges[k].lower;
                let upper = class.data.ranges[k].upper;
                let mut i = 0usize;
                while i < class.data.runes.len() {
                    let r = class.data.runes[i];
                    if lower <= r && r <= upper {
                        class.data.runes.remove(i);
                        changes += 1;
                    } else {
                        i += 1;
                    }
                }
                k += 1;
            }

            // Range Merging: `[a-cc-e]` => `[a-e]` `[a-cd-e]` => `[a-e]` `[a-cb-e]` => `[a-e]`
            sort_ranges(&mut class.data.ranges);
            if class.data.ranges.len() > 1 {
                let mut i = 0usize;
                while i + 1 < class.data.ranges.len() {
                    let j = i + 1;
                    while j < class.data.ranges.len() {
                        let left_upper = class.data.ranges[i].upper;
                        let left_lower = class.data.ranges[i].lower;
                        let right_lower = class.data.ranges[j].lower;
                        let right_upper = class.data.ranges[j].upper;

                        if left_upper == right_lower
                            || left_upper == right_lower - 1
                            || (left_lower <= right_lower && right_lower <= left_upper)
                        {
                            if right_upper > class.data.ranges[i].upper {
                                class.data.ranges[i].upper = right_upper;
                            }
                            class.data.ranges.remove(j);
                            changes += 1;
                        } else {
                            break;
                        }
                    }
                    i += 1;
                }
            }

            if class.data.ranges.is_empty() {
                class.data.ranges = Vec::new();
            }
            if class.data.runes.is_empty() {
                class.data.runes = Vec::new();
            }

            // NOP: `[]` => <nil>
            if class.data.ranges.len() + class.data.runes.len() == 0 {
                return (None, 1);
            }

            sort_runes(&mut class.data.runes);
            sort_ranges(&mut class.data.ranges);
            return (
                Some(Box::new(parser::Node_Kind::Rune_Class(class))),
                changes,
            );
        }

        parser::Node_Kind::Alternation(alternation) => {
            // Perform recursive optimization first.
            let (left, left_changes) = optimize_subtree(alternation.left, flags);
            let (right, right_changes) = optimize_subtree(alternation.right, flags);
            changes += left_changes + right_changes;

            let left_some = left.is_some();
            let right_some = right.is_some();

            // Alternation to Optional: `a|` => `a?`
            if left_some && !right_some {
                let node = Node_Optional { inner: left };
                return (Some(Box::new(parser::Node_Kind::Optional(node))), 1);
            }

            // Alternation to Optional Non-Greedy: `|a` => `a??`
            if right_some && !left_some {
                let node = Node_Optional_Non_Greedy { inner: right };
                return (
                    Some(Box::new(parser::Node_Kind::Optional_Non_Greedy(node))),
                    1,
                );
            }

            // NOP: `|` => <nil>
            if !left_some && !right_some {
                return (None, 1);
            }

            let left_is_rune = is_rune(&left);
            let right_is_rune = is_rune(&right);

            if left_is_rune && right_is_rune {
                let left_node = take_boxed(left);
                let right_node = take_boxed(right);
                let parser::Node_Kind::Rune(left_rune) = *left_node else {
                    unreachable!();
                };
                let parser::Node_Kind::Rune(right_rune) = *right_node else {
                    unreachable!();
                };

                if left_rune.data == right_rune.data {
                    // Alternation Reduction: `a|a` => `a`
                    return (Some(Box::new(parser::Node_Kind::Rune(left_rune))), 1);
                }

                // Alternation to Class: `a|b` => `[ab]`
                let node = Node_Rune_Class {
                    negating: false,
                    data: Rune_Class_Data {
                        runes: vec![left_rune.data, right_rune.data],
                        ranges: Vec::new(),
                    },
                };
                return (Some(Box::new(parser::Node_Kind::Rune_Class(node))), 1);
            }

            let left_is_wildcard = is_wildcard(&left);
            let right_is_wildcard = is_wildcard(&right);
            let left_is_class = is_class(&left);
            let right_is_class = is_class(&right);

            // Class Union: `[a0]|[b1]` => `[a0b1]`
            if left_is_class && right_is_class {
                let left_node = take_boxed(left);
                let right_node = take_boxed(right);
                let parser::Node_Kind::Rune_Class(mut left_class) = *left_node else {
                    unreachable!();
                };
                let parser::Node_Kind::Rune_Class(right_class) = *right_node else {
                    unreachable!();
                };
                let mut i = 0usize;
                while i < right_class.data.runes.len() {
                    left_class.data.runes.push(right_class.data.runes[i]);
                    i += 1;
                }
                i = 0;
                while i < right_class.data.ranges.len() {
                    left_class.data.ranges.push(right_class.data.ranges[i]);
                    i += 1;
                }
                return (Some(Box::new(parser::Node_Kind::Rune_Class(left_class))), 1);
            }

            // Class Union: `[a-b]|c` => `[a-bc]`
            if left_is_class && right_is_rune {
                let left_node = take_boxed(left);
                let right_node = take_boxed(right);
                let parser::Node_Kind::Rune_Class(mut left_class) = *left_node else {
                    unreachable!();
                };
                let parser::Node_Kind::Rune(right_rune) = *right_node else {
                    unreachable!();
                };
                left_class.data.runes.push(right_rune.data);
                return (Some(Box::new(parser::Node_Kind::Rune_Class(left_class))), 1);
            }

            // Class Union: `a|[b-c]` => `[b-ca]`
            if left_is_rune && right_is_class {
                let left_node = take_boxed(left);
                let right_node = take_boxed(right);
                let parser::Node_Kind::Rune(left_rune) = *left_node else {
                    unreachable!();
                };
                let parser::Node_Kind::Rune_Class(mut right_class) = *right_node else {
                    unreachable!();
                };
                right_class.data.runes.push(left_rune.data);
                return (
                    Some(Box::new(parser::Node_Kind::Rune_Class(right_class))),
                    1,
                );
            }

            // Wildcard Reduction: `a|.` => `.`
            if left_is_rune && right_is_wildcard {
                let node = take_boxed(right);
                return (Some(node), 1);
            }

            // `.|a` => `.`
            if left_is_wildcard && right_is_rune {
                let node = take_boxed(left);
                return (Some(node), 1);
            }

            // `[ab]|.` => `.`
            if left_is_class && right_is_wildcard {
                let node = take_boxed(right);
                return (Some(node), 1);
            }

            // `.|[ab]` => `.`
            if left_is_wildcard && right_is_class {
                let node = take_boxed(left);
                return (Some(node), 1);
            }

            let left_is_concatenation = is_concatenation(&left);
            let right_is_concatenation = is_concatenation(&right);

            if left_is_concatenation && right_is_concatenation {
                // Common Suffix Elimination: `blueberry|strawberry` => `(?:blue|straw)berry`
                let mut suffix_same_len = 0usize;
                {
                    let left_cat = match concatenation_ref(&left) {
                        Some(value) => value,
                        None => unreachable!(),
                    };
                    let right_cat = match concatenation_ref(&right) {
                        Some(value) => value,
                        None => unreachable!(),
                    };
                    let left_len = left_cat.nodes.len();
                    let right_len = right_cat.nodes.len();
                    let least_len = if left_len < right_len {
                        left_len
                    } else {
                        right_len
                    };
                    let mut i = 1usize;
                    while i <= least_len {
                        let left_data = rune_data(&left_cat.nodes[left_len - i]);
                        let right_data = rune_data(&right_cat.nodes[right_len - i]);
                        if left_data.is_none() || right_data.is_none() {
                            break;
                        }
                        if left_data == right_data {
                            suffix_same_len += 1;
                        } else {
                            break;
                        }
                        i += 1;
                    }
                }

                if suffix_same_len > 0 {
                    let mut left_box = take_boxed(left);
                    let mut right_box = take_boxed(right);
                    let mut suffix_nodes: Vec<Node>;
                    {
                        let parser::Node_Kind::Concatenation(left_cat) = &mut *left_box else {
                            unreachable!();
                        };
                        let parser::Node_Kind::Concatenation(right_cat) = &mut *right_box else {
                            unreachable!();
                        };
                        let left_len = left_cat.nodes.len();
                        let right_len = right_cat.nodes.len();
                        suffix_nodes = left_cat.nodes.split_off(left_len - suffix_same_len);
                        right_cat.nodes.truncate(right_len - suffix_same_len);
                    }

                    let mut cat_nodes: Vec<Node> = Vec::with_capacity(suffix_nodes.len() + 1);
                    cat_nodes.push(None);

                    let mut i = 0usize;
                    while i < suffix_nodes.len() {
                        let node = suffix_nodes[i].take();
                        cat_nodes.push(node);
                        i += 1;
                    }

                    let alternation_node = Node_Alternation {
                        left: Some(left_box),
                        right: Some(right_box),
                    };
                    let group_node = Node_Group {
                        inner: Some(Box::new(parser::Node_Kind::Alternation(alternation_node))),
                        capture_id: 0,
                        capture: false,
                    };
                    cat_nodes[0] = Some(Box::new(parser::Node_Kind::Group(group_node)));
                    let concat = Node_Concatenation { nodes: cat_nodes };
                    return (Some(Box::new(parser::Node_Kind::Concatenation(concat))), 1);
                }

                // Common Prefix Elimination: `abi|abe` => `ab(?:i|e)`
                let mut prefix_same_len = 0usize;
                {
                    let left_cat = match concatenation_ref(&left) {
                        Some(value) => value,
                        None => unreachable!(),
                    };
                    let right_cat = match concatenation_ref(&right) {
                        Some(value) => value,
                        None => unreachable!(),
                    };
                    let left_len = left_cat.nodes.len();
                    let right_len = right_cat.nodes.len();
                    let least_len = if left_len < right_len {
                        left_len
                    } else {
                        right_len
                    };
                    let mut i = 0usize;
                    while i < least_len {
                        let left_data = rune_data(&left_cat.nodes[i]);
                        let right_data = rune_data(&right_cat.nodes[i]);
                        if left_data.is_none() || right_data.is_none() {
                            break;
                        }
                        if left_data == right_data {
                            prefix_same_len = i + 1;
                        } else {
                            break;
                        }
                        i += 1;
                    }
                }

                if prefix_same_len > 0 {
                    let mut left_box = take_boxed(left);
                    let mut right_box = take_boxed(right);
                    let mut cat_nodes: Vec<Node> = Vec::with_capacity(prefix_same_len + 1);
                    {
                        let parser::Node_Kind::Concatenation(left_cat) = &mut *left_box else {
                            unreachable!();
                        };
                        let parser::Node_Kind::Concatenation(right_cat) = &mut *right_box else {
                            unreachable!();
                        };
                        let mut i = 0usize;
                        while i < prefix_same_len {
                            let node = left_cat.nodes.remove(0);
                            cat_nodes.push(node);
                            let _ = right_cat.nodes.remove(0);
                            i += 1;
                        }
                    }

                    let alternation_node = Node_Alternation {
                        left: Some(left_box),
                        right: Some(right_box),
                    };
                    let group_node = Node_Group {
                        inner: Some(Box::new(parser::Node_Kind::Alternation(alternation_node))),
                        capture_id: 0,
                        capture: false,
                    };
                    cat_nodes.push(Some(Box::new(parser::Node_Kind::Group(group_node))));
                    let concat = Node_Concatenation { nodes: cat_nodes };
                    return (Some(Box::new(parser::Node_Kind::Concatenation(concat))), 1);
                }
            }

            let node = Node_Alternation { left, right };
            return (
                Some(Box::new(parser::Node_Kind::Alternation(node))),
                changes,
            );
        }
    }
}

/// Repeatedly optimizes `tree` until no changes remain.
/// Returns the optimized tree and the total number of recorded changes.
pub fn optimize(tree: Node, flags: common::Flags) -> (Node, usize) {
    let mut result = tree;
    let mut changes: usize = 0;

    loop {
        let (next, new_changes) = optimize_subtree(result, flags);
        result = next;
        changes += new_changes;
        if new_changes == 0 {
            break;
        }
    }

    return (result, changes);
}
