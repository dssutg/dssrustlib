//! A threaded virtual machine for interpreting regular expressions.
//! Based on the designs described by Russ Cox and attributed to both Ken Thompson and Rob Pike.
//! The virtual machine executes all threads in lock step, i.e. the string pointer does not advance until all threads have finished processing the current rune. The algorithm does not look backwards. Threads merge when splitting or jumping to positions already visited by another thread, based on the observation that each thread having visited one PC (program counter) state will execute identically to the previous thread.
//! Each thread keeps a save state of its capture groups, and thread priority is used to allow higher precedence operations to complete first with correct save states, such as greedy versus non-greedy repetition.
//! Implementation notes: - Each opcode is 8 bits in size; operands larger than `u8` are stored in native endian order. - Jump and Split operate on absolute positions in `u16` operands once compilation finishes. - Rune classes are referenced by a `u8` index into `class_data`. - A bitmap records occupied PC positions for merging and is cleared each frame.

use crate::common;
use crate::utf8;

pub use crate::parser::{Rune_Class_Data, Rune_Class_Range};

/// A bytecode instruction opcode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Opcode {
    /// Terminal opcode ending a thread successfully.
    Match = 0x00,
    /// Terminal opcode ending the whole machine successfully.
    Match_And_Exit = 0x01,
    /// Consumes one byte (operand `u8`).
    Byte = 0x02,
    /// Consumes one rune (operand `i32`).
    Rune = 0x03,
    /// Consumes one rune matching a class (operand class index `u8`).
    Rune_Class = 0x04,
    /// Consumes one rune not matching a class (operand class index `u8`).
    Rune_Class_Negated = 0x05,
    /// Consumes one byte or rune.
    Wildcard = 0x06,
    /// Unconditional jump (operand `u16`).
    Jump = 0x07,
    /// Spawns the left branch and continues with the right branch (operands `u16`, `u16`).
    Split = 0x08,
    /// Saves the current string position into a slot (operand `u8`).
    Save = 0x09,
    /// Asserts the start of the string.
    Assert_Start = 0x0A,
    /// Asserts the start of the string or after a newline.
    Assert_Start_Multiline = 0x0B,
    /// Asserts the end of the string.
    Assert_End = 0x0C,
    /// Asserts a word boundary.
    Assert_Word_Boundary = 0x0D,
    /// Asserts a non-word boundary.
    Assert_Non_Word_Boundary = 0x0E,
    /// Multiline end anchor opening opcode.
    Multiline_Open = 0x0F,
    /// Multiline end anchor closing opcode.
    Multiline_Close = 0x10,
    /// Waits for a byte before continuing (operand `u8`).
    Wait_For_Byte = 0x11,
    /// Waits for a rune before continuing (operand `i32`).
    Wait_For_Rune = 0x12,
    /// Waits for a rune class before continuing (operand `u8`).
    Wait_For_Rune_Class = 0x13,
    /// Waits for a negated rune class before continuing (operand `u8`).
    Wait_For_Rune_Class_Negated = 0x14,
    /// Optimized `.*$` escape opcode.
    Match_All_And_Escape = 0x15,
}

/// Converts a raw byte from a program into an [`Opcode`].
pub fn opcode_from_byte(value: u8) -> Opcode {
    match value {
        0x00 => return Opcode::Match,
        0x01 => return Opcode::Match_And_Exit,
        0x02 => return Opcode::Byte,
        0x03 => return Opcode::Rune,
        0x04 => return Opcode::Rune_Class,
        0x05 => return Opcode::Rune_Class_Negated,
        0x06 => return Opcode::Wildcard,
        0x07 => return Opcode::Jump,
        0x08 => return Opcode::Split,
        0x09 => return Opcode::Save,
        0x0A => return Opcode::Assert_Start,
        0x0B => return Opcode::Assert_Start_Multiline,
        0x0C => return Opcode::Assert_End,
        0x0D => return Opcode::Assert_Word_Boundary,
        0x0E => return Opcode::Assert_Non_Word_Boundary,
        0x0F => return Opcode::Multiline_Open,
        0x10 => return Opcode::Multiline_Close,
        0x11 => return Opcode::Wait_For_Byte,
        0x12 => return Opcode::Wait_For_Rune,
        0x13 => return Opcode::Wait_For_Rune_Class,
        0x14 => return Opcode::Wait_For_Rune_Class_Negated,
        0x15 => return Opcode::Match_All_And_Escape,
        _ => panic!("Invalid opcode found in RegEx program."),
    }
}

/// A compiled regex program: raw opcode and operand bytes.
pub type Program = Vec<u8>;

/// The save slots for one thread: pairs of start/end positions per group.
pub type Saved = [isize; 2 * common::MAX_CAPTURE_GROUPS];

/// One virtual machine thread.
#[derive(Clone, Copy)]
pub struct Thread {
    /// Program counter.
    pub pc: usize,
    /// Capture save slots.
    pub saved: Saved,
}

/// An iterator over the opcodes of a program.
pub struct Opcode_Iterator<'a> {
    /// Program bytecode.
    pub code: &'a [u8],
    /// Current program counter.
    pub pc: usize,
}

/// Returns the next opcode, its program counter, and whether one was found.
/// When `ok` is false the other values are placeholders.
pub fn iterate_opcodes(iter: &mut Opcode_Iterator) -> (Opcode, usize, bool) {
    if iter.pc >= iter.code.len() {
        return (Opcode::Match, 0, false);
    }

    let raw = iter.code[iter.pc];
    let opcode = opcode_from_byte(raw);
    let pc = iter.pc;

    match opcode {
        Opcode::Match => iter.pc += 1,
        Opcode::Match_And_Exit => iter.pc += 1,
        Opcode::Byte => iter.pc += 2,
        Opcode::Rune => iter.pc += 5,
        Opcode::Rune_Class => iter.pc += 2,
        Opcode::Rune_Class_Negated => iter.pc += 2,
        Opcode::Wildcard => iter.pc += 1,
        Opcode::Jump => iter.pc += 3,
        Opcode::Split => iter.pc += 5,
        Opcode::Save => iter.pc += 2,
        Opcode::Assert_Start => iter.pc += 1,
        Opcode::Assert_Start_Multiline => iter.pc += 1,
        Opcode::Assert_End => iter.pc += 1,
        Opcode::Assert_Word_Boundary => iter.pc += 1,
        Opcode::Assert_Non_Word_Boundary => iter.pc += 1,
        Opcode::Multiline_Open => iter.pc += 1,
        Opcode::Multiline_Close => iter.pc += 1,
        Opcode::Wait_For_Byte => iter.pc += 2,
        Opcode::Wait_For_Rune => iter.pc += 5,
        Opcode::Wait_For_Rune_Class => iter.pc += 2,
        Opcode::Wait_For_Rune_Class_Negated => iter.pc += 2,
        Opcode::Match_All_And_Escape => iter.pc += 1,
    }

    return (opcode, pc, true);
}

/// Returns the human-readable name of an opcode.
pub fn opcode_to_name(opcode: Opcode) -> &'static str {
    match opcode {
        Opcode::Match => return "Match",
        Opcode::Match_And_Exit => return "Match_And_Exit",
        Opcode::Byte => return "Byte",
        Opcode::Rune => return "Rune",
        Opcode::Rune_Class => return "Rune_Class",
        Opcode::Rune_Class_Negated => return "Rune_Class_Negated",
        Opcode::Wildcard => return "Wildcard",
        Opcode::Jump => return "Jump",
        Opcode::Split => return "Split",
        Opcode::Save => return "Save",
        Opcode::Assert_Start => return "Assert_Start",
        Opcode::Assert_Start_Multiline => return "Assert_Start_Multiline",
        Opcode::Assert_End => return "Assert_End",
        Opcode::Assert_Word_Boundary => return "Assert_Word_Boundary",
        Opcode::Assert_Non_Word_Boundary => return "Assert_Non_Word_Boundary",
        Opcode::Multiline_Open => return "Multiline_Open",
        Opcode::Multiline_Close => return "Multiline_Close",
        Opcode::Wait_For_Byte => return "Wait_For_Byte",
        Opcode::Wait_For_Rune => return "Wait_For_Rune",
        Opcode::Wait_For_Rune_Class => return "Wait_For_Rune_Class",
        Opcode::Wait_For_Rune_Class_Negated => return "Wait_For_Rune_Class_Negated",
        Opcode::Match_All_And_Escape => return "Match_All_And_Escape",
    }
}

/// Virtual machine state.
pub struct Machine<'a> {
    /// The haystack being matched.
    pub memory: &'a [u8],
    /// Rune class table.
    pub class_data: Vec<Rune_Class_Data>,
    /// Program bytecode.
    pub code: Program,
    /// Number of threads queued in `next_threads`.
    pub top_thread: usize,
    /// Threads active for the current frame.
    pub threads: Vec<Thread>,
    /// Threads queued for the next frame.
    pub next_threads: Vec<Thread>,
    /// Bitmap of occupied program counters.
    pub busy_map: Vec<u64>,
    /// Current byte offset into the haystack.
    pub string_pointer: usize,
    /// The rune currently being consumed.
    pub current_rune: i32,
    /// Byte width of the current rune.
    pub current_rune_size: usize,
    /// The rune after the current one.
    pub next_rune: i32,
    /// Byte width of the next rune.
    pub next_rune_size: usize,
    /// The previously consumed rune.
    pub last_rune: i32,
}

/// Returns true when `r` belongs to the ASCII word class.
pub fn is_word_class(r: i32) -> bool {
    if r >= b'0' as i32 && r <= b'9' as i32 {
        return true;
    }
    if r >= b'A' as i32 && r <= b'Z' as i32 {
        return true;
    }
    if r == b'_' as i32 {
        return true;
    }
    if r >= b'a' as i32 && r <= b'z' as i32 {
        return true;
    }
    return false;
}

/// Marks `pc` busy, returning false when it was already busy.
pub fn set_busy_map(vm: &mut Machine, pc: usize) -> bool {
    let slot = pc >> 6;
    let bit: u64 = 1u64 << ((pc as u64) & 0x3F);
    if (vm.busy_map[slot] & bit) > 0 {
        return false;
    }
    vm.busy_map[slot] |= bit;
    return true;
}

/// Returns true when `pc` is already marked busy.
pub fn check_busy_map(vm: &Machine, pc: usize) -> bool {
    let slot = pc >> 6;
    let bit: u64 = 1u64 << ((pc as u64) & 0x3F);
    return (vm.busy_map[slot] & bit) > 0;
}

/// Returns true when `r` matches the rune class.
fn class_matches(data: &Rune_Class_Data, r: i32) -> bool {
    let mut i = 0usize;
    while i < data.runes.len() {
        if r == data.runes[i] {
            return true;
        }
        i += 1;
    }
    i = 0;
    while i < data.ranges.len() {
        let range = data.ranges[i];
        if range.lower <= r && r <= range.upper {
            return true;
        }
        i += 1;
    }
    return false;
}

/// Appends a thread to the next frame queue, growing it if necessary.
fn push_next_thread(vm: &mut Machine, saved: &Saved, pc: usize) {
    let top = vm.top_thread;
    if top >= vm.next_threads.len() {
        let extra = top + 1 - vm.next_threads.len();
        let mut grown = 0usize;
        while grown < extra {
            vm.next_threads.push(Thread {
                pc: 0,
                saved: [0; 2 * common::MAX_CAPTURE_GROUPS],
            });
            grown += 1;
        }
    }
    vm.next_threads[top] = Thread { pc, saved: *saved };
    vm.top_thread = top + 1;
    return;
}

/// Resolves jumps, splits, saves and assertions and queues a thread.
pub fn add_thread(vm: &mut Machine, saved: &Saved, start_pc: usize) {
    if check_busy_map(vm, start_pc) {
        return;
    }

    let mut saved_local: Option<Saved> = None;
    let mut pc = start_pc;

    loop {
        if !set_busy_map(vm, pc) {
            return;
        }

        let opcode = opcode_from_byte(vm.code[pc]);
        match opcode {
            Opcode::Jump => {
                pc = read_u16(&vm.code, pc + 1) as usize;
                continue;
            }
            Opcode::Split => {
                let jmp_x = read_u16(&vm.code, pc + 1) as usize;
                let jmp_y = read_u16(&vm.code, pc + 3) as usize;
                let current = match &saved_local {
                    Some(value) => *value,
                    None => *saved,
                };
                add_thread(vm, &current, jmp_x);
                pc = jmp_y;
                continue;
            }
            Opcode::Save => {
                let mut new_saved = match &saved_local {
                    Some(value) => *value,
                    None => *saved,
                };
                let index = vm.code[pc + 1] as usize;
                let sp = (vm.string_pointer + vm.current_rune_size) as isize;
                new_saved[index] = sp;
                saved_local = Some(new_saved);
                pc += 2;
                continue;
            }
            Opcode::Assert_Start => {
                let sp = vm.string_pointer + vm.current_rune_size;
                if sp == 0 {
                    pc += 1;
                    continue;
                }
                return;
            }
            Opcode::Assert_Start_Multiline => {
                let sp = vm.string_pointer + vm.current_rune_size;
                if sp == 0 || vm.last_rune == b'\n' as i32 || vm.last_rune == b'\r' as i32 {
                    pc += 1;
                    continue;
                }
                return;
            }
            Opcode::Assert_End => {
                let sp = vm.string_pointer + vm.current_rune_size;
                if sp == vm.memory.len() {
                    pc += 1;
                    continue;
                }
                return;
            }
            Opcode::Multiline_Open => {
                let sp = vm.string_pointer + vm.current_rune_size;
                if sp == vm.memory.len() {
                    // Skip the Multiline_Close opcode.
                    pc += 2;
                    continue;
                }
                let current = match &saved_local {
                    Some(value) => *value,
                    None => *saved,
                };
                push_next_thread(vm, &current, pc);
                return;
            }
            Opcode::Assert_Word_Boundary => {
                let sp = vm.string_pointer + vm.current_rune_size;
                let left_is_wc = sp > 0 && is_word_class(vm.current_rune);
                let right_is_wc = sp < vm.memory.len() && is_word_class(vm.next_rune);
                if left_is_wc != right_is_wc {
                    pc += 1;
                    continue;
                }
                return;
            }
            Opcode::Assert_Non_Word_Boundary => {
                let sp = vm.string_pointer + vm.current_rune_size;
                let left_is_wc = sp > 0 && is_word_class(vm.current_rune);
                let right_is_wc = sp < vm.memory.len() && is_word_class(vm.next_rune);
                if left_is_wc == right_is_wc {
                    pc += 1;
                    continue;
                }
                return;
            }
            Opcode::Wait_For_Byte => {
                let operand = vm.code[pc + 1] as i32;
                let current = match &saved_local {
                    Some(value) => *value,
                    None => *saved,
                };
                if vm.next_rune == operand {
                    add_thread(vm, &current, pc + 2);
                }
                push_next_thread(vm, &current, pc);
                return;
            }
            Opcode::Wait_For_Rune => {
                let operand = read_i32(&vm.code, pc + 1);
                let current = match &saved_local {
                    Some(value) => *value,
                    None => *saved,
                };
                if vm.next_rune == operand {
                    add_thread(vm, &current, pc + 5);
                }
                push_next_thread(vm, &current, pc);
                return;
            }
            Opcode::Wait_For_Rune_Class => {
                let operand = vm.code[pc + 1] as usize;
                let next_rune = vm.next_rune;
                let current = match &saved_local {
                    Some(value) => *value,
                    None => *saved,
                };
                let matched = match vm.class_data.get(operand) {
                    Some(data) => class_matches(data, next_rune),
                    None => false,
                };
                if matched {
                    add_thread(vm, &current, pc + 2);
                }
                push_next_thread(vm, &current, pc);
                return;
            }
            Opcode::Wait_For_Rune_Class_Negated => {
                let operand = vm.code[pc + 1] as usize;
                let next_rune = vm.next_rune;
                let current = match &saved_local {
                    Some(value) => *value,
                    None => *saved,
                };
                let matched = match vm.class_data.get(operand) {
                    Some(data) => class_matches(data, next_rune),
                    None => false,
                };
                if !matched {
                    add_thread(vm, &current, pc + 2);
                }
                push_next_thread(vm, &current, pc);
                return;
            }
            Opcode::Match
            | Opcode::Match_And_Exit
            | Opcode::Byte
            | Opcode::Rune
            | Opcode::Rune_Class
            | Opcode::Rune_Class_Negated
            | Opcode::Wildcard
            | Opcode::Multiline_Close
            | Opcode::Match_All_And_Escape => {
                let current = match &saved_local {
                    Some(value) => *value,
                    None => *saved,
                };
                push_next_thread(vm, &current, pc);
                return;
            }
        }
    }
}

/// Handles the `Match_All_And_Escape` opcode, returning saves when the escape path reaches a matching terminal opcode.
fn handle_match_all_and_escape(vm: &Machine, thread: Thread) -> Option<Saved> {
    let mut t = thread;
    t.pc += 1;

    loop {
        let opcode = opcode_from_byte(vm.code[t.pc]);
        match opcode {
            Opcode::Match | Opcode::Match_And_Exit => {
                return Some(t.saved);
            }
            Opcode::Jump => {
                t.pc = read_u16(&vm.code, t.pc + 1) as usize;
            }
            Opcode::Save => {
                let index = vm.code[t.pc + 1] as usize;
                t.saved[index] = vm.memory.len() as isize;
                t.pc += 2;
            }
            Opcode::Match_All_And_Escape => {
                t.pc += 1;
            }
            Opcode::Byte
            | Opcode::Rune
            | Opcode::Rune_Class
            | Opcode::Rune_Class_Negated
            | Opcode::Wildcard
            | Opcode::Split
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
            | Opcode::Wait_For_Rune_Class_Negated => {
                return None;
            }
        }
    }
}

/// Runs the virtual machine until a match is found or the thread list empties.
/// Returns `(saved, ok)`: the saved capture slots when a capture-producing thread matched, or `None` for `Match_And_Exit` (no-capture mode), and whether the match succeeded.
pub fn run(vm: &mut Machine, unicode_mode: bool) -> (Option<Saved>, bool) {
    if unicode_mode {
        let decoded = utf8::decode_rune(&vm.memory[vm.string_pointer..]);
        vm.next_rune = decoded.0;
        vm.next_rune_size = decoded.1;
    } else if !vm.memory.is_empty() && vm.string_pointer < vm.memory.len() {
        vm.next_rune = vm.memory[vm.string_pointer] as i32;
        vm.next_rune_size = 1;
    }

    let starter_saved: Saved = [-1; 2 * common::MAX_CAPTURE_GROUPS];
    add_thread(vm, &starter_saved, 0);

    // `add_thread` adds to `next_threads` by default, but we need to put this thread in the current thread buffer.
    std::mem::swap(&mut vm.threads, &mut vm.next_threads);

    let mut saved: Option<Saved> = None;
    let mut ok = false;

    loop {
        let mut wi = 0usize;
        while wi < vm.busy_map.len() {
            vm.busy_map[wi] = 0;
            wi += 1;
        }

        assert!(
            vm.string_pointer <= vm.memory.len(),
            "VM string pointer went out of bounds."
        );

        let current_rune = vm.next_rune;
        vm.current_rune = current_rune;
        vm.current_rune_size = vm.next_rune_size;

        if unicode_mode {
            let start = vm.string_pointer + vm.current_rune_size;
            let decoded = utf8::decode_rune(&vm.memory[start..]);
            vm.next_rune = decoded.0;
            vm.next_rune_size = decoded.1;
        } else if vm.string_pointer + 1 < vm.memory.len() {
            vm.next_rune = vm.memory[vm.string_pointer + 1] as i32;
            vm.next_rune_size = 1;
        } else {
            vm.next_rune = 0;
            vm.next_rune_size = 0;
        }

        let thread_count = vm.top_thread;
        vm.top_thread = 0;

        let mut i = 0usize;
        while i < thread_count {
            let t = vm.threads[i];
            let opcode = opcode_from_byte(vm.code[t.pc]);

            match opcode {
                Opcode::Match => {
                    saved = Some(t.saved);
                    ok = true;
                    break;
                }
                Opcode::Match_And_Exit => {
                    return (None, true);
                }
                Opcode::Byte => {
                    let operand = vm.code[t.pc + 1] as i32;
                    if current_rune == operand {
                        add_thread(vm, &t.saved, t.pc + 2);
                    }
                }
                Opcode::Rune => {
                    let operand = read_i32(&vm.code, t.pc + 1);
                    if current_rune == operand {
                        add_thread(vm, &t.saved, t.pc + 5);
                    }
                }
                Opcode::Rune_Class => {
                    let operand = vm.code[t.pc + 1] as usize;
                    let matched = class_matches(&vm.class_data[operand], current_rune);
                    if matched {
                        add_thread(vm, &t.saved, t.pc + 2);
                    }
                }
                Opcode::Rune_Class_Negated => {
                    let operand = vm.code[t.pc + 1] as usize;
                    let matched = class_matches(&vm.class_data[operand], current_rune);
                    if !matched {
                        add_thread(vm, &t.saved, t.pc + 2);
                    }
                }
                Opcode::Wildcard => {
                    add_thread(vm, &t.saved, t.pc + 1);
                }
                Opcode::Multiline_Open => {
                    if current_rune == b'\n' as i32 {
                        add_thread(vm, &t.saved, t.pc + 2);
                    } else if current_rune == b'\r' as i32 {
                        if vm.next_rune == b'\n' as i32 {
                            add_thread(vm, &t.saved, t.pc + 1);
                        } else {
                            add_thread(vm, &t.saved, t.pc + 2);
                        }
                    }
                }
                Opcode::Multiline_Close => {
                    if current_rune == b'\n' as i32 {
                        add_thread(vm, &t.saved, t.pc + 1);
                    }
                }
                Opcode::Wait_For_Byte => {
                    let operand = vm.code[t.pc + 1] as i32;
                    if vm.next_rune == operand {
                        add_thread(vm, &t.saved, t.pc + 2);
                    }
                    push_next_thread(vm, &t.saved, t.pc);
                }
                Opcode::Wait_For_Rune => {
                    let operand = read_i32(&vm.code, t.pc + 1);
                    if vm.next_rune == operand {
                        add_thread(vm, &t.saved, t.pc + 5);
                    }
                    push_next_thread(vm, &t.saved, t.pc);
                }
                Opcode::Wait_For_Rune_Class => {
                    let operand = vm.code[t.pc + 1] as usize;
                    let next_rune = vm.next_rune;
                    let matched = class_matches(&vm.class_data[operand], next_rune);
                    if matched {
                        add_thread(vm, &t.saved, t.pc + 2);
                    }
                    push_next_thread(vm, &t.saved, t.pc);
                }
                Opcode::Wait_For_Rune_Class_Negated => {
                    let operand = vm.code[t.pc + 1] as usize;
                    let next_rune = vm.next_rune;
                    let matched = class_matches(&vm.class_data[operand], next_rune);
                    if !matched {
                        add_thread(vm, &t.saved, t.pc + 2);
                    }
                    push_next_thread(vm, &t.saved, t.pc);
                }
                Opcode::Match_All_And_Escape => {
                    if let Some(found) = handle_match_all_and_escape(vm, t) {
                        return (Some(found), true);
                    }
                }
                Opcode::Jump
                | Opcode::Split
                | Opcode::Save
                | Opcode::Assert_Start
                | Opcode::Assert_Start_Multiline
                | Opcode::Assert_End
                | Opcode::Assert_Word_Boundary
                | Opcode::Assert_Non_Word_Boundary => {
                    panic!("Invalid opcode in RegEx thread loop.");
                }
            }

            i += 1;
        }

        std::mem::swap(&mut vm.threads, &mut vm.next_threads);

        if vm.string_pointer == vm.memory.len() || vm.top_thread == 0 {
            break;
        }

        vm.last_rune = vm.current_rune;
        vm.string_pointer += vm.current_rune_size;
    }

    return (saved, ok);
}

/// Counts the number of opcodes in a program.
pub fn opcode_count(code: &[u8]) -> usize {
    let mut count = 0usize;
    let mut iter = Opcode_Iterator { code, pc: 0 };
    loop {
        let (_, _, ok) = iterate_opcodes(&mut iter);
        if !ok {
            break;
        }
        count += 1;
    }
    return count;
}

/// Creates a virtual machine over `code` and `str`.
pub fn create<'a>(code: &[u8], str: &'a [u8]) -> Machine<'a> {
    assert!(!code.is_empty(), "RegEx VM has no instructions.");

    let sizing = (code.len() >> 6) + if (code.len() & 0x3F) > 0 { 1 } else { 0 };
    assert!(sizing > 0);

    let mut busy_map: Vec<u64> = Vec::with_capacity(sizing);
    let mut i = 0usize;
    while i < sizing {
        busy_map.push(0);
        i += 1;
    }

    let mut max_possible_threads = opcode_count(code).saturating_sub(1);
    if max_possible_threads < 1 {
        max_possible_threads = 1;
    }

    let empty_thread = Thread {
        pc: 0,
        saved: [0; 2 * common::MAX_CAPTURE_GROUPS],
    };
    let mut threads: Vec<Thread> = Vec::with_capacity(max_possible_threads);
    let mut next_threads: Vec<Thread> = Vec::with_capacity(max_possible_threads);
    let mut j = 0usize;
    while j < max_possible_threads {
        threads.push(empty_thread);
        next_threads.push(empty_thread);
        j += 1;
    }

    return Machine {
        memory: str,
        class_data: Vec::new(),
        code: code.to_vec(),
        top_thread: 0,
        threads,
        next_threads,
        busy_map,
        string_pointer: 0,
        current_rune: 0,
        current_rune_size: 0,
        next_rune: 0,
        next_rune_size: 0,
        last_rune: 0,
    };
}

/// Releases the virtual machine's resources.
pub fn destroy(vm: Machine) {
    let _ = vm;
    return;
}

/// Reads a native-endian `u16` from `code` at `offset`.
pub(crate) fn read_u16(code: &[u8], offset: usize) -> u16 {
    let mut bytes: [u8; 2] = [0; 2];
    bytes[0] = code[offset];
    bytes[1] = code[offset + 1];
    return u16::from_ne_bytes(bytes);
}

/// Writes a native-endian `u16` into `code` at `offset`.
pub(crate) fn write_u16(code: &mut [u8], offset: usize, value: u16) {
    let bytes = value.to_ne_bytes();
    code[offset] = bytes[0];
    code[offset + 1] = bytes[1];
    return;
}

/// Reads a native-endian `i16` from `code` at `offset`.
pub(crate) fn read_i16(code: &[u8], offset: usize) -> i16 {
    let mut bytes: [u8; 2] = [0; 2];
    bytes[0] = code[offset];
    bytes[1] = code[offset + 1];
    return i16::from_ne_bytes(bytes);
}

/// Writes a native-endian `i16` into `code` at `offset`.
pub(crate) fn write_i16(code: &mut [u8], offset: usize, value: i16) {
    let bytes = value.to_ne_bytes();
    code[offset] = bytes[0];
    code[offset + 1] = bytes[1];
    return;
}

/// Reads a native-endian `i32` from `code` at `offset`.
pub(crate) fn read_i32(code: &[u8], offset: usize) -> i32 {
    let mut bytes: [u8; 4] = [0; 4];
    bytes[0] = code[offset];
    bytes[1] = code[offset + 1];
    bytes[2] = code[offset + 2];
    bytes[3] = code[offset + 3];
    return i32::from_ne_bytes(bytes);
}
