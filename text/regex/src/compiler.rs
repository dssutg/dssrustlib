//! Bytecode compiler for the regular expression virtual machine.
//! Debug writers append to `Vec<u8>` instead of taking an `io.Writer`.

use std::collections::BTreeMap;

use crate::common;
use crate::parser;
pub use crate::parser::{
    Node, Node_Alternation, Node_Anchor, Node_Concatenation, Node_Group, Node_Match_All_And_Escape,
    Node_Optional, Node_Optional_Non_Greedy, Node_Repeat_N, Node_Repeat_One,
    Node_Repeat_One_Non_Greedy, Node_Repeat_Zero, Node_Repeat_Zero_Non_Greedy, Node_Rune,
    Node_Rune_Class, Node_Wildcard, Node_Word_Boundary, Rune_Class_Data, Rune_Class_Range,
};
use crate::virtual_machine::{
    self, opcode_from_byte, read_i16, read_i32, read_u16, write_i16, write_u16, Opcode,
    Opcode_Iterator,
};

pub use crate::tokenizer::{Token, Token_Kind, Tokenizer};

/// The bytecode program produced by the compiler.
pub type Program = Vec<u8>;

/// Size in bytes of the packed `Jump` instruction.
pub const JUMP_SIZE: usize = 3;

/// Size in bytes of the packed `Split` instruction.
pub const SPLIT_SIZE: usize = 5;

/// Compiler error values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// No error.
    None,
    /// The generated program reached the maximum program size.
    Program_Too_Big,
    /// The pattern used too many distinct rune classes.
    Too_Many_Classes,
}

/// Compiler state.
pub struct Compiler {
    /// Active pattern flags.
    pub flags: common::Flags,
    /// Distinct rune classes referenced by the program.
    pub class_data: Vec<Rune_Class_Data>,
}

/// Returns true when two rune classes have identical contents.
pub fn classes_are_exact(q: &Rune_Class_Data, w: &Rune_Class_Data) -> bool {
    if q.runes.len() != w.runes.len() || q.ranges.len() != w.ranges.len() {
        return false;
    }

    let mut i = 0usize;
    while i < q.runes.len() {
        if q.runes[i] != w.runes[i] {
            return false;
        }
        i += 1;
    }

    i = 0;
    while i < q.ranges.len() {
        if q.ranges[i].lower != w.ranges[i].lower || q.ranges[i].upper != w.ranges[i].upper {
            return false;
        }
        i += 1;
    }

    return true;
}

/// Walks the AST and collects every distinct rune class in source order.
pub fn map_all_classes(tree: &Node, collection: &mut Vec<Rune_Class_Data>) {
    let boxed = match tree {
        Some(value) => value,
        None => return,
    };

    match &**boxed {
        parser::Node_Kind::Rune(_) => {}
        parser::Node_Kind::Wildcard(_) => {}
        parser::Node_Kind::Anchor(_) => {}
        parser::Node_Kind::Word_Boundary(_) => {}
        parser::Node_Kind::Match_All_And_Escape(_) => {}

        parser::Node_Kind::Concatenation(concat) => {
            let mut i = 0usize;
            while i < concat.nodes.len() {
                map_all_classes(&concat.nodes[i], collection);
                i += 1;
            }
        }

        parser::Node_Kind::Repeat_Zero(node) => map_all_classes(&node.inner, collection),
        parser::Node_Kind::Repeat_Zero_Non_Greedy(node) => map_all_classes(&node.inner, collection),
        parser::Node_Kind::Repeat_One(node) => map_all_classes(&node.inner, collection),
        parser::Node_Kind::Repeat_One_Non_Greedy(node) => map_all_classes(&node.inner, collection),
        parser::Node_Kind::Repeat_N(node) => map_all_classes(&node.inner, collection),
        parser::Node_Kind::Optional(node) => map_all_classes(&node.inner, collection),
        parser::Node_Kind::Optional_Non_Greedy(node) => map_all_classes(&node.inner, collection),
        parser::Node_Kind::Group(node) => map_all_classes(&node.inner, collection),

        parser::Node_Kind::Alternation(node) => {
            map_all_classes(&node.left, collection);
            map_all_classes(&node.right, collection);
        }

        parser::Node_Kind::Rune_Class(class) => {
            let mut unseen = true;
            let mut i = 0usize;
            while i < collection.len() {
                if classes_are_exact(&class.data, &collection[i]) {
                    unseen = false;
                    break;
                }
                i += 1;
            }
            if unseen {
                collection.push(class.data.clone());
            }
        }
    }
    return;
}

/// Appends a native-endian `i16` to `code`.
fn append_i16(code: &mut Vec<u8>, value: i16) {
    let bytes = value.to_ne_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        code.push(bytes[i]);
        i += 1;
    }
    return;
}

/// Appends a native-endian `i32` to `code`.
fn append_i32(code: &mut Vec<u8>, value: i32) {
    let bytes = value.to_ne_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        code.push(bytes[i]);
        i += 1;
    }
    return;
}

/// Inserts raw bytes at `start` in `code`.
fn inject_bytes(code: &mut Vec<u8>, start: usize, bytes: &[u8]) {
    let mut i = 0usize;
    while i < bytes.len() {
        code.insert(start + i, bytes[i]);
        i += 1;
    }
    return;
}

/// Generates bytecode for one AST node.
pub fn generate_code(c: &mut Compiler, node: &Node) -> Program {
    let boxed = match node {
        Some(value) => value,
        None => return Vec::new(),
    };

    let mut code: Program = Vec::new();

    match &**boxed {
        // Atomic nodes:
        parser::Node_Kind::Rune(rune) => {
            if !c.flags.has(common::Flag::Unicode) || rune.data < 0xFF {
                code.push(Opcode::Byte as u8);
                code.push(rune.data as u8);
            } else {
                code.push(Opcode::Rune as u8);
                append_i32(&mut code, rune.data);
            }
        }

        parser::Node_Kind::Rune_Class(class) => {
            if class.negating {
                code.push(Opcode::Rune_Class_Negated as u8);
            } else {
                code.push(Opcode::Rune_Class as u8);
            }

            let mut index: isize = -1;
            let mut i = 0usize;
            while i < c.class_data.len() {
                if classes_are_exact(&c.class_data[i], &class.data) {
                    index = i as isize;
                    break;
                }
                i += 1;
            }
            assert!(
                index != -1,
                "Unable to find collected Rune_Class_Data index."
            );

            code.push(index as u8);
        }

        parser::Node_Kind::Wildcard(_) => {
            code.push(Opcode::Wildcard as u8);
        }

        parser::Node_Kind::Anchor(anchor) => {
            if c.flags.has(common::Flag::Multiline) {
                if anchor.start {
                    code.push(Opcode::Assert_Start_Multiline as u8);
                } else {
                    code.push(Opcode::Multiline_Open as u8);
                    code.push(Opcode::Multiline_Close as u8);
                }
            } else if anchor.start {
                code.push(Opcode::Assert_Start as u8);
            } else {
                code.push(Opcode::Assert_End as u8);
            }
        }

        parser::Node_Kind::Word_Boundary(boundary) => {
            if boundary.non_word {
                code.push(Opcode::Assert_Non_Word_Boundary as u8);
            } else {
                code.push(Opcode::Assert_Word_Boundary as u8);
            }
        }

        // Compound nodes:
        parser::Node_Kind::Group(group) => {
            code = generate_code(c, &group.inner);

            if group.capture && !c.flags.has(common::Flag::No_Capture) {
                let save_bytes: [u8; 2] = [Opcode::Save as u8, (2 * group.capture_id) as u8];
                inject_bytes(&mut code, 0, &save_bytes);

                code.push(Opcode::Save as u8);
                code.push((2 * group.capture_id + 1) as u8);
            }
        }

        parser::Node_Kind::Alternation(alternation) => {
            let left = generate_code(c, &alternation.left);
            let right = generate_code(c, &alternation.right);
            let left_len = left.len();

            code = left;

            let left_operand: i16 = SPLIT_SIZE as i16;
            let right_operand: i16 = (SPLIT_SIZE + left_len + JUMP_SIZE) as i16;
            let left_bytes = left_operand.to_ne_bytes();
            let right_bytes = right_operand.to_ne_bytes();
            let split: [u8; 5] = [
                Opcode::Split as u8,
                left_bytes[0],
                left_bytes[1],
                right_bytes[0],
                right_bytes[1],
            ];
            inject_bytes(&mut code, 0, &split);

            code.push(Opcode::Jump as u8);
            append_i16(&mut code, (right.len() + JUMP_SIZE) as i16);

            code.extend_from_slice(&right);
        }

        parser::Node_Kind::Concatenation(concat) => {
            let mut i = 0usize;
            while i < concat.nodes.len() {
                let subnode_code = generate_code(c, &concat.nodes[i]);
                code.extend_from_slice(&subnode_code);
                i += 1;
            }
        }

        parser::Node_Kind::Repeat_Zero(repeat) => {
            code = generate_code(c, &repeat.inner);
            let original_len = code.len();

            let split_value: i16 = (SPLIT_SIZE + original_len + JUMP_SIZE) as i16;
            let left_operand = SPLIT_SIZE as i16;
            let split_bytes = split_value.to_ne_bytes();
            let left_bytes = left_operand.to_ne_bytes();
            let bytes: [u8; 5] = [
                Opcode::Split as u8,
                left_bytes[0],
                left_bytes[1],
                split_bytes[0],
                split_bytes[1],
            ];
            inject_bytes(&mut code, 0, &bytes);

            code.push(Opcode::Jump as u8);
            append_i16(
                &mut code,
                (-(original_len as isize) - SPLIT_SIZE as isize) as i16,
            );
        }

        parser::Node_Kind::Repeat_Zero_Non_Greedy(repeat) => {
            code = generate_code(c, &repeat.inner);
            let original_len = code.len();

            let left_value: i16 = (SPLIT_SIZE + original_len + JUMP_SIZE) as i16;
            let right_value: i16 = SPLIT_SIZE as i16;
            let left_bytes = left_value.to_ne_bytes();
            let right_bytes = right_value.to_ne_bytes();
            let bytes: [u8; 5] = [
                Opcode::Split as u8,
                left_bytes[0],
                left_bytes[1],
                right_bytes[0],
                right_bytes[1],
            ];
            inject_bytes(&mut code, 0, &bytes);

            code.push(Opcode::Jump as u8);
            append_i16(
                &mut code,
                (-(original_len as isize) - SPLIT_SIZE as isize) as i16,
            );
        }

        parser::Node_Kind::Repeat_One(repeat) => {
            code = generate_code(c, &repeat.inner);
            let original_len = code.len();

            code.push(Opcode::Split as u8);
            append_i16(&mut code, (-(original_len as isize)) as i16);
            append_i16(&mut code, SPLIT_SIZE as i16);
        }

        parser::Node_Kind::Repeat_One_Non_Greedy(repeat) => {
            code = generate_code(c, &repeat.inner);
            let original_len = code.len();

            code.push(Opcode::Split as u8);
            append_i16(&mut code, SPLIT_SIZE as i16);
            append_i16(&mut code, (-(original_len as isize)) as i16);
        }

        parser::Node_Kind::Repeat_N(repeat) => {
            let inside = generate_code(c, &repeat.inner);
            let original_len = inside.len();

            if repeat.lower == repeat.upper {
                // {N} ... evaluates to ... e^N
                let mut i = 0isize;
                while i < repeat.upper {
                    code.extend_from_slice(&inside);
                    i += 1;
                }
            } else if repeat.lower == -1 && repeat.upper > 0 {
                // {,M} ... evaluates to ... e?^M
                let mut i = 0isize;
                while i < repeat.upper {
                    code.push(Opcode::Split as u8);
                    append_i16(&mut code, SPLIT_SIZE as i16);
                    append_i16(
                        &mut code,
                        (SPLIT_SIZE as isize + original_len as isize) as i16,
                    );
                    code.extend_from_slice(&inside);
                    i += 1;
                }
            } else if repeat.lower >= 0 && repeat.upper == -1 {
                // {N,} ... evaluates to ... e^N e*
                let mut i = 0isize;
                while i < repeat.lower {
                    code.extend_from_slice(&inside);
                    i += 1;
                }

                code.push(Opcode::Split as u8);
                append_i16(&mut code, SPLIT_SIZE as i16);
                append_i16(
                    &mut code,
                    (SPLIT_SIZE as isize + original_len as isize + JUMP_SIZE as isize) as i16,
                );

                code.extend_from_slice(&inside);

                code.push(Opcode::Jump as u8);
                append_i16(
                    &mut code,
                    (-(original_len as isize) - SPLIT_SIZE as isize) as i16,
                );
            } else if repeat.lower >= 0 && repeat.upper > 0 {
                // e{N,M} evaluates to ... e^N e?^(M-N)
                let mut i = 0isize;
                while i < repeat.lower {
                    code.extend_from_slice(&inside);
                    i += 1;
                }
                i = 0;
                let extra = repeat.upper - repeat.lower;
                while i < extra {
                    code.push(Opcode::Split as u8);
                    append_i16(
                        &mut code,
                        (SPLIT_SIZE as isize + original_len as isize) as i16,
                    );
                    append_i16(&mut code, SPLIT_SIZE as i16);
                    code.extend_from_slice(&inside);
                    i += 1;
                }
            } else {
                panic!("RegEx compiler received invalid repetition group.");
            }
        }

        parser::Node_Kind::Optional(optional) => {
            code = generate_code(c, &optional.inner);
            let original_len = code.len();

            let right_value: i16 = (SPLIT_SIZE + original_len) as i16;
            let left_value: i16 = SPLIT_SIZE as i16;
            let left_bytes = left_value.to_ne_bytes();
            let right_bytes = right_value.to_ne_bytes();
            let bytes: [u8; 5] = [
                Opcode::Split as u8,
                left_bytes[0],
                left_bytes[1],
                right_bytes[0],
                right_bytes[1],
            ];
            inject_bytes(&mut code, 0, &bytes);
        }

        parser::Node_Kind::Optional_Non_Greedy(optional) => {
            code = generate_code(c, &optional.inner);
            let original_len = code.len();

            let left_value: i16 = (SPLIT_SIZE + original_len) as i16;
            let right_value: i16 = SPLIT_SIZE as i16;
            let left_bytes = left_value.to_ne_bytes();
            let right_bytes = right_value.to_ne_bytes();
            let bytes: [u8; 5] = [
                Opcode::Split as u8,
                left_bytes[0],
                left_bytes[1],
                right_bytes[0],
                right_bytes[1],
            ];
            inject_bytes(&mut code, 0, &bytes);
        }

        parser::Node_Kind::Match_All_And_Escape(_) => {
            code.push(Opcode::Match_All_And_Escape as u8);
        }
    }

    return code;
}

/// Returns the encoded byte length of an opcode.
fn opcode_length(opcode: Opcode) -> usize {
    match opcode {
        Opcode::Match => return 1,
        Opcode::Match_And_Exit => return 1,
        Opcode::Byte => return 2,
        Opcode::Rune => return 5,
        Opcode::Rune_Class => return 2,
        Opcode::Rune_Class_Negated => return 2,
        Opcode::Wildcard => return 1,
        Opcode::Jump => return 3,
        Opcode::Split => return 5,
        Opcode::Save => return 2,
        Opcode::Assert_Start => return 1,
        Opcode::Assert_Start_Multiline => return 1,
        Opcode::Assert_End => return 1,
        Opcode::Assert_Word_Boundary => return 1,
        Opcode::Assert_Non_Word_Boundary => return 1,
        Opcode::Multiline_Open => return 1,
        Opcode::Multiline_Close => return 1,
        Opcode::Wait_For_Byte => return 2,
        Opcode::Wait_For_Rune => return 5,
        Opcode::Wait_For_Rune_Class => return 2,
        Opcode::Wait_For_Rune_Class_Negated => return 2,
        Opcode::Match_All_And_Escape => return 1,
    }
}

/// Compiles an AST into bytecode and a rune class table.
pub fn compile(
    tree: &Node,
    flags: common::Flags,
) -> Result<(Program, Vec<Rune_Class_Data>), Error> {
    let mut code: Program = Vec::new();

    if tree.is_none() {
        if !flags.has(common::Flag::No_Capture) {
            code.push(Opcode::Save as u8);
            code.push(0x00);
            code.push(Opcode::Save as u8);
            code.push(0x01);
            code.push(Opcode::Match as u8);
        } else {
            code.push(Opcode::Match_And_Exit as u8);
        }
        return Ok((code, Vec::new()));
    }

    let mut c = Compiler {
        flags,
        class_data: Vec::new(),
    };

    map_all_classes(tree, &mut c.class_data);
    if c.class_data.len() >= common::MAX_CLASSES {
        return Err(Error::Too_Many_Classes);
    }

    code = generate_code(&mut c, tree);

    let mut pc_open = 0usize;

    // Check if the opening to the pattern is predictable. If so, use one of the optimized Wait opcodes; otherwise prepend `.*?`.
    let mut iter = Opcode_Iterator { code: &code, pc: 0 };
    let mut opening_action = 0u8;
    let mut opening_opcode = Opcode::Match;
    let mut opening_pc = 0usize;
    loop {
        let (opcode, pc, ok) = virtual_machine::iterate_opcodes(&mut iter);
        if !ok {
            break;
        }
        match opcode {
            Opcode::Byte => {
                opening_action = 1;
                opening_opcode = opcode;
                opening_pc = pc;
                break;
            }
            Opcode::Rune => {
                opening_action = 1;
                opening_opcode = opcode;
                opening_pc = pc;
                break;
            }
            Opcode::Rune_Class => {
                opening_action = 1;
                opening_opcode = opcode;
                opening_pc = pc;
                break;
            }
            Opcode::Rune_Class_Negated => {
                opening_action = 1;
                opening_opcode = opcode;
                opening_pc = pc;
                break;
            }
            Opcode::Save => {}
            Opcode::Assert_Start | Opcode::Assert_Start_Multiline => {
                opening_action = 2;
                break;
            }
            Opcode::Match
            | Opcode::Match_And_Exit
            | Opcode::Wildcard
            | Opcode::Jump
            | Opcode::Split
            | Opcode::Assert_End
            | Opcode::Assert_Word_Boundary
            | Opcode::Assert_Non_Word_Boundary
            | Opcode::Multiline_Open
            | Opcode::Multiline_Close
            | Opcode::Wait_For_Byte
            | Opcode::Wait_For_Rune
            | Opcode::Wait_For_Rune_Class
            | Opcode::Wait_For_Rune_Class_Negated
            | Opcode::Match_All_And_Escape => {
                break;
            }
        }
    }

    if opening_action == 1 {
        match opening_opcode {
            Opcode::Byte => {
                let operand = code[opening_pc + 1];
                let wait: [u8; 2] = [Opcode::Wait_For_Byte as u8, operand];
                inject_bytes(&mut code, pc_open, &wait);
                pc_open += 2;
            }
            Opcode::Rune => {
                let operand = read_i32(&code, opening_pc + 1);
                let wait: [u8; 5] = [
                    Opcode::Wait_For_Rune as u8,
                    operand.to_ne_bytes()[0],
                    operand.to_ne_bytes()[1],
                    operand.to_ne_bytes()[2],
                    operand.to_ne_bytes()[3],
                ];
                inject_bytes(&mut code, pc_open, &wait);
                pc_open += 5;
            }
            Opcode::Rune_Class => {
                let operand = code[opening_pc + 1];
                let wait: [u8; 2] = [Opcode::Wait_For_Rune_Class as u8, operand];
                inject_bytes(&mut code, pc_open, &wait);
                pc_open += 2;
            }
            Opcode::Rune_Class_Negated => {
                let operand = code[opening_pc + 1];
                let wait: [u8; 2] = [Opcode::Wait_For_Rune_Class_Negated as u8, operand];
                inject_bytes(&mut code, pc_open, &wait);
                pc_open += 2;
            }
            Opcode::Match
            | Opcode::Match_And_Exit
            | Opcode::Wildcard
            | Opcode::Jump
            | Opcode::Split
            | Opcode::Save
            | Opcode::Assert_Start
            | Opcode::Assert_Start_Multiline
            | Opcode::Assert_End
            | Opcode::Assert_Word_Boundary
            | Opcode::Assert_Non_Word_Boundary
            | Opcode::Multiline_Open
            | Opcode::Multiline_Close
            | Opcode::Wait_For_Byte
            | Opcode::Wait_For_Rune
            | Opcode::Wait_For_Rune_Class
            | Opcode::Wait_For_Rune_Class_Negated
            | Opcode::Match_All_And_Escape => {}
        }
    } else if opening_action == 0 {
        // `.*?`
        let split_left: i16 = (SPLIT_SIZE + 1 + JUMP_SIZE) as i16;
        let split_right: i16 = SPLIT_SIZE as i16;
        let jump_value: i16 = (-1i16) - (SPLIT_SIZE as i16);
        let left_bytes = split_left.to_ne_bytes();
        let right_bytes = split_right.to_ne_bytes();
        let jump_bytes = jump_value.to_ne_bytes();
        let pack: [u8; 9] = [
            Opcode::Split as u8,
            left_bytes[0],
            left_bytes[1],
            right_bytes[0],
            right_bytes[1],
            Opcode::Wildcard as u8,
            Opcode::Jump as u8,
            jump_bytes[0],
            jump_bytes[1],
        ];
        inject_bytes(&mut code, pc_open, &pack);
        pc_open += 9;
    }

    if !flags.has(common::Flag::No_Capture) {
        // `(` <generated code>
        let save_open: [u8; 2] = [Opcode::Save as u8, 0x00];
        inject_bytes(&mut code, pc_open, &save_open);

        // `)`
        code.push(Opcode::Save as u8);
        code.push(0x01);

        code.push(Opcode::Match as u8);
    } else {
        code.push(Opcode::Match_And_Exit as u8);
    }

    if code.len() >= common::MAX_PROGRAM_SIZE {
        return Err(Error::Program_Too_Big);
    }

    // NOTE: No further opcode addition beyond this point, as the program size has already been checked. Removal or transformation is fine.

    // Post-Compile Optimizations:

    // * Jump Extension
    // A:RelJmp(1) -> B:RelJmp(2) => A:RelJmp(2)
    if !flags.has(common::Flag::No_Optimization) {
        let mut passes_left: usize = 1;
        while passes_left > 0 {
            passes_left -= 1;
            let mut do_another_pass = false;

            let mut pc = 0usize;
            while pc < code.len() {
                let opcode = opcode_from_byte(code[pc]);
                match opcode {
                    Opcode::Jump => {
                        let jmp_value = read_i16(&code, pc + 1);
                        let target = (pc as i16).wrapping_add(jmp_value) as isize as usize;
                        if code[target] == Opcode::Jump as u8 {
                            let next_jmp = read_i16(&code, target + 1);
                            let new_value = (jmp_value as i32 + next_jmp as i32) as i16;
                            write_i16(&mut code, pc + 1, new_value);
                            do_another_pass = true;
                        }
                    }
                    Opcode::Split => {
                        let jmp_x_value = read_i16(&code, pc + 1);
                        let target_x = (pc as i16).wrapping_add(jmp_x_value) as isize as usize;
                        if code[target_x] == Opcode::Jump as u8 {
                            let next_jmp = read_i16(&code, target_x + 1);
                            let new_value = (jmp_x_value as i32 + next_jmp as i32) as i16;
                            write_i16(&mut code, pc + 1, new_value);
                            do_another_pass = true;
                        }
                        let jmp_y_value = read_i16(&code, pc + 3);
                        let target_y = (pc as i16).wrapping_add(jmp_y_value) as isize as usize;
                        if code[target_y] == Opcode::Jump as u8 {
                            let next_jmp = read_i16(&code, target_y + 1);
                            let new_value = (jmp_y_value as i32 + next_jmp as i32) as i16;
                            write_i16(&mut code, pc + 3, new_value);
                            do_another_pass = true;
                        }
                    }
                    Opcode::Match
                    | Opcode::Match_And_Exit
                    | Opcode::Byte
                    | Opcode::Rune
                    | Opcode::Rune_Class
                    | Opcode::Rune_Class_Negated
                    | Opcode::Wildcard
                    | Opcode::Save
                    | Opcode::Assert_Start
                    | Opcode::Assert_Start_Multiline
                    | Opcode::Assert_End
                    | Opcode::Assert_Word_Boundary
                    | Opcode::Assert_Non_Word_Boundary
                    | Opcode::Multiline_Open
                    | Opcode::Multiline_Close
                    | Opcode::Wait_For_Byte
                    | Opcode::Wait_For_Rune
                    | Opcode::Wait_For_Rune_Class
                    | Opcode::Wait_For_Rune_Class_Negated
                    | Opcode::Match_All_And_Escape => {}
                }
                pc += opcode_length(opcode);
            }

            if do_another_pass {
                passes_left += 1;
            }
        }
    }

    // * Relative Jump to Absolute Jump
    // RelJmp{PC +/- N} => AbsJmp{M}
    {
        let mut pc = 0usize;
        while pc < code.len() {
            let opcode = opcode_from_byte(code[pc]);
            match opcode {
                Opcode::Jump => {
                    let value = read_u16(&code, pc + 1);
                    write_u16(&mut code, pc + 1, value.wrapping_add(pc as u16));
                }
                Opcode::Split => {
                    let value_x = read_u16(&code, pc + 1);
                    write_u16(&mut code, pc + 1, value_x.wrapping_add(pc as u16));
                    let value_y = read_u16(&code, pc + 3);
                    write_u16(&mut code, pc + 3, value_y.wrapping_add(pc as u16));
                }
                Opcode::Match
                | Opcode::Match_And_Exit
                | Opcode::Byte
                | Opcode::Rune
                | Opcode::Rune_Class
                | Opcode::Rune_Class_Negated
                | Opcode::Wildcard
                | Opcode::Save
                | Opcode::Assert_Start
                | Opcode::Assert_Start_Multiline
                | Opcode::Assert_End
                | Opcode::Assert_Word_Boundary
                | Opcode::Assert_Non_Word_Boundary
                | Opcode::Multiline_Open
                | Opcode::Multiline_Close
                | Opcode::Wait_For_Byte
                | Opcode::Wait_For_Rune
                | Opcode::Wait_For_Rune_Class
                | Opcode::Wait_For_Rune_Class_Negated
                | Opcode::Match_All_And_Escape => {}
            }
            pc += opcode_length(opcode);
        }
    }

    return Ok((code, c.class_data));
}

/// Returns a map from jump target program counter to the jump's own PC.
pub fn get_jump_targets(code: &[u8]) -> BTreeMap<usize, usize> {
    let mut jump_targets: BTreeMap<usize, usize> = BTreeMap::new();
    let mut pc = 0usize;
    while pc < code.len() {
        let opcode = opcode_from_byte(code[pc]);
        match opcode {
            Opcode::Jump => {
                let jmp = read_u16(code, pc + 1) as usize;
                jump_targets.insert(jmp, pc);
            }
            Opcode::Split => {
                let jmp_x = read_u16(code, pc + 1) as usize;
                let jmp_y = read_u16(code, pc + 3) as usize;
                jump_targets.insert(jmp_x, pc);
                jump_targets.insert(jmp_y, pc);
            }
            Opcode::Match
            | Opcode::Match_And_Exit
            | Opcode::Byte
            | Opcode::Rune
            | Opcode::Rune_Class
            | Opcode::Rune_Class_Negated
            | Opcode::Wildcard
            | Opcode::Save
            | Opcode::Assert_Start
            | Opcode::Assert_Start_Multiline
            | Opcode::Assert_End
            | Opcode::Assert_Word_Boundary
            | Opcode::Assert_Non_Word_Boundary
            | Opcode::Multiline_Open
            | Opcode::Multiline_Close
            | Opcode::Wait_For_Byte
            | Opcode::Wait_For_Rune
            | Opcode::Wait_For_Rune_Class
            | Opcode::Wait_For_Rune_Class_Negated
            | Opcode::Match_All_And_Escape => {}
        }
        pc += opcode_length(opcode);
    }
    return jump_targets;
}

/// Writes a human-readable disassembly trace of `code` to `w`.
pub fn trace(w: &mut Vec<u8>, code: &[u8]) {
    let jump_targets = get_jump_targets(code);

    let mut pc = 0usize;
    while pc < code.len() {
        let opcode = opcode_from_byte(code[pc]);

        match jump_targets.get(&pc) {
            Some(src) => {
                w.extend_from_slice(b"--");
                common::write_padded_hex(w, *src as u64, 4);
                w.extend_from_slice(b"--> ");
            }
            None => {
                w.extend_from_slice(b"            ");
            }
        }

        w.extend_from_slice(b"[PC: ");
        common::write_padded_hex(w, pc as u64, 4);
        w.extend_from_slice(b"] ");
        w.extend_from_slice(virtual_machine::opcode_to_name(opcode).as_bytes());
        w.push(b' ');

        match opcode {
            Opcode::Byte => {
                let operand = code[pc + 1] as i32;
                crate::utf8::append_rune(w, operand);
            }
            Opcode::Rune => {
                let operand = read_i32(code, pc + 1);
                crate::utf8::append_rune(w, operand);
            }
            Opcode::Rune_Class | Opcode::Rune_Class_Negated => {
                let operand = code[pc + 1];
                common::write_padded_hex(w, operand as u64, 2);
            }
            Opcode::Jump => {
                let jmp = read_u16(code, pc + 1);
                w.extend_from_slice(b"-> $");
                common::write_padded_hex(w, jmp as u64, 4);
            }
            Opcode::Split => {
                let jmp_x = read_u16(code, pc + 1);
                let jmp_y = read_u16(code, pc + 3);
                w.extend_from_slice(b"=> $");
                common::write_padded_hex(w, jmp_x as u64, 4);
                w.extend_from_slice(b", $");
                common::write_padded_hex(w, jmp_y as u64, 4);
            }
            Opcode::Save => {
                let operand = code[pc + 1];
                common::write_padded_hex(w, operand as u64, 2);
            }
            Opcode::Wait_For_Byte => {
                let operand = code[pc + 1] as i32;
                crate::utf8::append_rune(w, operand);
            }
            Opcode::Wait_For_Rune => {
                let operand = read_i32(code, pc + 1);
                crate::utf8::append_rune(w, operand);
            }
            Opcode::Wait_For_Rune_Class | Opcode::Wait_For_Rune_Class_Negated => {
                let operand = code[pc + 1];
                common::write_padded_hex(w, operand as u64, 2);
            }
            Opcode::Match
            | Opcode::Match_And_Exit
            | Opcode::Wildcard
            | Opcode::Assert_Start
            | Opcode::Assert_Start_Multiline
            | Opcode::Assert_End
            | Opcode::Assert_Word_Boundary
            | Opcode::Assert_Non_Word_Boundary
            | Opcode::Multiline_Open
            | Opcode::Multiline_Close
            | Opcode::Match_All_And_Escape => {}
        }

        w.push(b'\n');
        pc += opcode_length(opcode);
    }
    return;
}
