//! Usage output, error printing, color resolution, and `parse_or_exit`.

use std::cmp::Ordering;
use std::io::{IsTerminal, Write};

use crate::ansi_support;
use crate::color::{palette_text, Color_Mode, Color_Palette};
use crate::errors::{Error, File_Flags, Parse_Error_Reason};
use crate::parsing::{
    get_field_name, get_field_pos, get_field_short, parse_requirements_for_usage,
    parse_with_options, Parsing_Style,
};
use crate::scalar::parse_u64_base;
use crate::schema::{Field_Type, Flags_Model};
use crate::{INTERNAL_OVERFLOW_FLAG, ONE_LINE_FLAG_CUTOFF_COUNT, UNDOCUMENTED_FLAG};

struct Color_Styles {
    reset: String,
    heading: String,
    identifier: String,
    placeholder: String,
    secondary: String,
    error: String,
}

fn should_colorize_writer(mode: Color_Mode) -> bool {
    match mode {
        Color_Mode::Never => return false,
        Color_Mode::Auto => return false,
        Color_Mode::Always => return true,
    }
}

fn get_no_color_env() -> bool {
    match std::env::var("NO_COLOR") {
        Ok(value) => return !value.is_empty(),
        Err(_) => return false,
    }
}

fn should_colorize_stream(mode: Color_Mode, is_terminal: bool) -> bool {
    match mode {
        Color_Mode::Never => return false,
        Color_Mode::Always => return true,
        Color_Mode::Auto => {
            if !is_terminal {
                return false;
            }
            if get_no_color_env() {
                return false;
            }
            return true;
        }
    }
}

fn make_color_styles(use_color: bool, palette: &Color_Palette) -> Color_Styles {
    if !use_color {
        return Color_Styles {
            reset: String::new(),
            heading: String::new(),
            identifier: String::new(),
            placeholder: String::new(),
            secondary: String::new(),
            error: String::new(),
        };
    }
    let mut reset = ansi_support::sgr_alloc(ansi_support::RESET);
    let reset_text = palette_text(&palette.reset);
    if !reset_text.is_empty() {
        reset = ansi_support::sgr_alloc(reset_text);
    }
    let heading_text = palette_text(&palette.heading);
    let identifier_text = palette_text(&palette.identifier);
    let placeholder_text = palette_text(&palette.placeholder);
    let secondary_text = palette_text(&palette.secondary);
    let error_text = palette_text(&palette.error);
    let heading = if heading_text.is_empty() {
        String::new()
    } else {
        ansi_support::sgr_alloc(heading_text)
    };
    let identifier = if identifier_text.is_empty() {
        String::new()
    } else {
        ansi_support::sgr_alloc(identifier_text)
    };
    let placeholder = if placeholder_text.is_empty() {
        String::new()
    } else {
        ansi_support::sgr_alloc(placeholder_text)
    };
    let secondary = if secondary_text.is_empty() {
        String::new()
    } else {
        ansi_support::sgr_alloc(secondary_text)
    };
    let error = if error_text.is_empty() {
        String::new()
    } else {
        ansi_support::sgr_alloc(error_text)
    };
    return Color_Styles {
        reset,
        heading,
        identifier,
        placeholder,
        secondary,
        error,
    };
}

fn write_styled(builder: &mut String, text: &str, prefix: &str, reset: &str) {
    if !prefix.is_empty() {
        builder.push_str(prefix);
        builder.push_str(text);
        builder.push_str(reset);
    } else {
        builder.push_str(text);
    }
    return;
}

fn find_byte(s: &str, byte: u8, start: usize) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut i = start;
    while i < bytes.len() {
        if bytes[i] == byte {
            return Some(i);
        }
        i += 1;
    }
    return None;
}

fn write_type_description(builder: &mut String, description: &str, palette: &Color_Styles) {
    if palette.placeholder.is_empty() {
        builder.push_str(description);
        return;
    }
    let bytes = description.as_bytes();
    let mut metadata_index: Option<usize> = None;
    let mut in_placeholder = false;
    let mut i: usize = 0;
    while i < bytes.len() {
        let byte = bytes[i];
        if byte == b'<' {
            in_placeholder = true;
        } else if byte == b'>' {
            in_placeholder = false;
        } else if byte == b',' && !in_placeholder {
            metadata_index = Some(i);
            break;
        }
        i += 1;
    }
    let type_text = match metadata_index {
        Some(index) => &description[..index],
        None => description,
    };
    let mut remaining = type_text;
    loop {
        if remaining.is_empty() {
            break;
        }
        let start = match find_byte(remaining, b'<', 0) {
            Some(index) => index,
            None => {
                builder.push_str(remaining);
                break;
            }
        };
        builder.push_str(&remaining[..start]);
        let end = match find_byte(remaining, b'>', start) {
            Some(index) => index + 1,
            None => {
                builder.push_str(&remaining[start..]);
                break;
            }
        };
        write_styled(
            builder,
            &remaining[start..end],
            &palette.placeholder,
            &palette.reset,
        );
        remaining = &remaining[end..];
    }
    match metadata_index {
        Some(index) => {
            write_styled(
                builder,
                &description[index..],
                &palette.secondary,
                &palette.reset,
            );
        }
        None => {}
    }
    return;
}

struct Flag {
    name: String,
    short: String,
    usage: String,
    type_description: String,
    full_length: usize,
    pos: usize,
    required_min: usize,
    required_max: usize,
    is_positional: bool,
    is_required: bool,
    is_boolean: bool,
    is_manifold: bool,
    manifold_length: usize,
}

fn compare_flags(i: &Flag, j: &Flag) -> Ordering {
    if i.name == INTERNAL_OVERFLOW_FLAG {
        return Ordering::Greater;
    }
    if j.name == INTERNAL_OVERFLOW_FLAG {
        return Ordering::Less;
    }
    if i.is_positional {
        if j.is_positional {
            return i.pos.cmp(&j.pos);
        }
        return Ordering::Less;
    }
    if j.is_positional {
        return Ordering::Greater;
    }
    if i.is_required {
        if !j.is_required {
            return Ordering::Less;
        }
    } else if j.is_required {
        return Ordering::Greater;
    }
    return i.name.cmp(&j.name);
}

fn describe_array_requirements(flag: &Flag) -> String {
    if flag.is_required {
        if flag.required_min == flag.required_max - 1 {
            return format!(", exactly {}", flag.required_min);
        }
        if flag.required_min > 0 && flag.required_max == usize::MAX {
            return format!(", at least {}", flag.required_min);
        }
        if flag.required_min == 0 && flag.required_max > 1 {
            return format!(", at most {}", flag.required_max - 1);
        }
        if flag.required_min > 0 && flag.required_max > 1 {
            return format!(
                ", between {} and {}",
                flag.required_min,
                flag.required_max - 1
            );
        }
        return ", required".to_string();
    }
    return String::new();
}

fn write_out(out: &mut dyn Write, text: &str) {
    match out.write_all(text.as_bytes()) {
        Ok(()) => {}
        Err(_) => {}
    }
    return;
}

/// Writes the documentation for the command-line arguments to `out`.
/// `Auto` color mode does not colorize an arbitrary writer because the writer cannot be identified as stdout/stderr; the error/help printing helpers resolve that case before calling this function.
pub fn write_usage<M: Flags_Model>(
    out: &mut dyn Write,
    program: &str,
    style: Parsing_Style,
    color: Color_Mode,
    palette: &Color_Palette,
) {
    let styles = make_color_styles(should_colorize_writer(color), palette);
    let schema = M::schema();

    let flag_prefix: &str;
    let flag_assignment: &str;
    match style {
        Parsing_Style::Colon => {
            flag_prefix = "-";
            flag_assignment = ":";
        }
        Parsing_Style::Unix => {
            flag_prefix = "--";
            flag_assignment = " ";
        }
    }

    let mut visible_flags: Vec<Flag> = Vec::with_capacity(schema.fields.len());
    let mut longest_flag_length: usize = 0;

    let mut field_index: usize = 0;
    while field_index < schema.fields.len() {
        let descriptor = &schema.fields[field_index];
        if descriptor.hidden {
            field_index += 1;
            continue;
        }
        let mut flag = Flag {
            name: String::new(),
            short: String::new(),
            usage: String::new(),
            type_description: String::new(),
            full_length: 0,
            pos: 0,
            required_min: 0,
            required_max: 0,
            is_positional: false,
            is_required: false,
            is_boolean: false,
            is_manifold: false,
            manifold_length: 0,
        };
        if style == Parsing_Style::Unix {
            match get_field_short(descriptor) {
                Some(short) => flag.short = short.to_string(),
                None => {}
            }
        }
        match get_field_pos(descriptor) {
            Some(pos) => {
                flag.is_positional = true;
                flag.pos = pos;
            }
            None => {}
        }
        match descriptor.required {
            Some(requirement) => {
                flag.is_required = true;
                let result = parse_requirements_for_usage(requirement);
                flag.required_min = result.0;
                flag.required_max = result.1;
            }
            None => {}
        }
        match descriptor.manifold {
            Some(length) => {
                flag.is_manifold = true;
                match parse_u64_base(length, 10) {
                    Some(value) => flag.manifold_length = value as usize,
                    None => {}
                }
            }
            None => {}
        }
        flag.name = get_field_name(descriptor);
        flag.is_boolean = descriptor.field_type.is_boolean();
        match descriptor.usage {
            Some(usage) => flag.usage = usage.to_string(),
            None => flag.usage = UNDOCUMENTED_FLAG.to_string(),
        }

        if let Field_Type::Map(map_descriptor) = descriptor.field_type {
            let required_suffix = if flag.is_required { ", required" } else { "" };
            flag.type_description = format!(
                "<{}>=<{}>{}",
                map_descriptor.key.type_name(),
                map_descriptor.value.type_name(),
                required_suffix
            );
        } else if let Field_Type::Dynamic_Array(elem) = descriptor.field_type {
            let requirement_spec = describe_array_requirements(&flag);
            if flag.is_manifold || flag.name == INTERNAL_OVERFLOW_FLAG {
                if flag.manifold_length == 0 {
                    flag.type_description =
                        format!("<{}, ...>{}", elem.type_name(), requirement_spec);
                } else {
                    flag.type_description = format!(
                        "<{}, {} at once>{}",
                        elem.type_name(),
                        flag.manifold_length,
                        requirement_spec
                    );
                }
            } else {
                let suffix = if requirement_spec.is_empty() {
                    ", multiple".to_string()
                } else {
                    requirement_spec
                };
                flag.type_description = format!("<{}>{}", elem.type_name(), suffix);
            }
        } else if flag.is_boolean {
            flag.type_description = String::new();
        } else {
            let required_suffix = if flag.is_required { ", required" } else { "" };
            flag.type_description =
                format!("<{}>{}", descriptor.field_type.type_name(), required_suffix);
        }

        if flag.name == INTERNAL_OVERFLOW_FLAG {
            flag.full_length = flag.type_description.len();
        } else if flag.is_boolean {
            flag.full_length = flag_prefix.len() + flag.name.len() + flag.type_description.len();
        } else {
            flag.full_length = flag_prefix.len()
                + flag.name.len()
                + flag_assignment.len()
                + flag.type_description.len();
        }
        if style == Parsing_Style::Unix
            && !flag.short.is_empty()
            && flag.name != INTERNAL_OVERFLOW_FLAG
        {
            flag.full_length += 3 + flag.short.len();
        }
        if flag.full_length > longest_flag_length {
            longest_flag_length = flag.full_length;
        }
        visible_flags.push(flag);
        field_index += 1;
    }

    visible_flags.sort_by(compare_flags);

    let mut builder = String::new();

    if !program.is_empty() {
        let keep_it_short = visible_flags.len() >= ONE_LINE_FLAG_CUTOFF_COUNT;
        write_styled(&mut builder, "Usage:", &styles.heading, &styles.reset);
        builder.push_str("\n\t");
        write_styled(&mut builder, program, &styles.identifier, &styles.reset);
        let mut i: usize = 0;
        while i < visible_flags.len() {
            let flag = &visible_flags[i];
            if keep_it_short
                && !(flag.is_required || flag.is_positional || flag.name == INTERNAL_OVERFLOW_FLAG)
            {
                i += 1;
                continue;
            }
            builder.push(' ');
            if flag.name == INTERNAL_OVERFLOW_FLAG {
                builder.push_str("...");
                i += 1;
                continue;
            }
            if !flag.is_required {
                write_styled(&mut builder, "[", &styles.secondary, &styles.reset);
            }
            if !flag.is_positional {
                write_styled(&mut builder, flag_prefix, &styles.identifier, &styles.reset);
            }
            write_styled(&mut builder, &flag.name, &styles.identifier, &styles.reset);
            if !flag.is_required {
                write_styled(&mut builder, "]", &styles.secondary, &styles.reset);
            }
            i += 1;
        }
        builder.push('\n');
    }

    if visible_flags.is_empty() {
        write_out(out, &builder);
        return;
    }

    write_styled(&mut builder, "Flags:", &styles.heading, &styles.reset);
    builder.push('\n');

    let mut divider_index: i32 = -1;
    let mut i: usize = 0;
    while i < visible_flags.len() {
        let flag = &visible_flags[i];
        if !flag.is_positional && !flag.is_required {
            divider_index = i as i32;
            break;
        }
        i += 1;
    }
    if divider_index == 0 {
        divider_index = -1;
    }

    i = 0;
    while i < visible_flags.len() {
        let flag = &visible_flags[i];
        if i as i32 == divider_index {
            builder.push('\t');
            let spacing = " ".repeat(2 + longest_flag_length);
            builder.push_str(&spacing);
            builder.push_str("|\n");
        }
        builder.push('\t');
        if flag.name == INTERNAL_OVERFLOW_FLAG {
            write_type_description(&mut builder, &flag.type_description, &styles);
        } else {
            if style == Parsing_Style::Unix && !flag.short.is_empty() {
                write_styled(&mut builder, "-", &styles.identifier, &styles.reset);
                write_styled(&mut builder, &flag.short, &styles.identifier, &styles.reset);
                builder.push_str(", ");
            }
            write_styled(&mut builder, flag_prefix, &styles.identifier, &styles.reset);
            write_styled(&mut builder, &flag.name, &styles.identifier, &styles.reset);
            if !flag.is_boolean {
                builder.push_str(flag_assignment);
            }
            write_type_description(&mut builder, &flag.type_description, &styles);
        }

        if flag.usage.contains('\n') {
            let mut usage_builder = String::new();
            usage_builder.push('\n');
            let trimmed = flag.usage.trim();
            let bytes = trimmed.as_bytes();
            let mut start: usize = 0;
            loop {
                let mut end = start;
                while end < bytes.len() && bytes[end] != b'\n' {
                    end += 1;
                }
                let mut line = &trimmed[start..end];
                if line.ends_with('\r') {
                    line = &line[..line.len() - 1];
                }
                usage_builder.push_str("\t\t");
                usage_builder.push_str(line.trim_start());
                usage_builder.push('\n');
                if end == bytes.len() {
                    break;
                }
                start = end + 1;
            }
            builder.push_str(&usage_builder);
        } else {
            let spacing = " ".repeat(longest_flag_length - flag.full_length);
            builder.push_str(&spacing);
            builder.push_str("  | ");
            builder.push_str(&flag.usage);
            builder.push('\n');
        }
        i += 1;
    }

    write_out(out, &builder);
    return;
}

fn reason_name(reason: Parse_Error_Reason) -> &'static str {
    match reason {
        Parse_Error_Reason::None => return "None",
        Parse_Error_Reason::Extra_Positional => return "Extra_Positional",
        Parse_Error_Reason::Bad_Value => return "Bad_Value",
        Parse_Error_Reason::No_Flag => return "No_Flag",
        Parse_Error_Reason::No_Value => return "No_Value",
        Parse_Error_Reason::Missing_Flag => return "Missing_Flag",
        Parse_Error_Reason::Unsupported_Type => return "Unsupported_Type",
    }
}

fn file_flags_description(flags: File_Flags) -> Option<&'static str> {
    let read_only = File_Flags {
        read: true,
        write: false,
        create: false,
        append: false,
        trunc: false,
    };
    let write_only = File_Flags {
        read: false,
        write: true,
        create: false,
        append: false,
        trunc: false,
    };
    let read_write = File_Flags {
        read: true,
        write: true,
        create: false,
        append: false,
        trunc: false,
    };
    if flags == read_only {
        return Some("read-only");
    }
    if flags == write_only {
        return Some("write-only");
    }
    if flags == read_write {
        return Some("read/write");
    }
    return None;
}

/// Prints any errors that may have resulted from parsing.
/// Error messages print to stderr, while usage for a help request goes to stdout.
pub fn print_errors<M: Flags_Model>(
    error: &Error,
    program: &str,
    style: Parsing_Style,
    color: Color_Mode,
    palette: &Color_Palette,
) {
    match error {
        Error::Parse_Error(specific) => {
            let stderr = std::io::stderr();
            let use_color = should_colorize_stream(color, stderr.is_terminal());
            let styles = make_color_styles(use_color, palette);
            let text = format!(
                "{}[Parse_Error.{}]{} {}\n",
                styles.error,
                reason_name(specific.reason),
                styles.reset,
                specific.message
            );
            let mut handle = std::io::stderr();
            write_out(&mut handle, &text);
        }
        Error::Open_File_Error(specific) => {
            let stderr = std::io::stderr();
            let use_color = should_colorize_stream(color, stderr.is_terminal());
            let styles = make_color_styles(use_color, palette);
            let exists = std::path::Path::new(&specific.filename).exists();
            let text: String;
            if exists {
                match file_flags_description(specific.flags) {
                    Some(description) => {
                        text = format!(
                            "{}[Open_File_Error#{}]{} Unable to open {:?} with perms 0o{:o} as {}\n",
                            styles.error,
                            specific.errno,
                            styles.reset,
                            specific.filename,
                            specific.perms,
                            description
                        );
                    }
                    None => {
                        text = format!(
                            "{}[Open_File_Error#{}]{} Unable to open {:?} with perms 0o{:o} and flags {:?}\n",
                            styles.error,
                            specific.errno,
                            styles.reset,
                            specific.filename,
                            specific.perms,
                            specific.flags
                        );
                    }
                }
            } else {
                text = format!(
                    "{}[Open_File_Error#{}]{} Unable to open {:?}. File not found\n",
                    styles.error, specific.errno, styles.reset, specific.filename
                );
            }
            let mut handle = std::io::stderr();
            write_out(&mut handle, &text);
        }
        Error::Validation_Error(specific) => {
            let stderr = std::io::stderr();
            let use_color = should_colorize_stream(color, stderr.is_terminal());
            let styles = make_color_styles(use_color, palette);
            let text = format!(
                "{}[Validation_Error]{} {}\n",
                styles.error, styles.reset, specific.message
            );
            let mut handle = std::io::stderr();
            write_out(&mut handle, &text);
        }
        Error::Help_Request(_) => {
            let stdout = std::io::stdout();
            let use_color = should_colorize_stream(color, stdout.is_terminal());
            let effective = if use_color {
                Color_Mode::Always
            } else {
                Color_Mode::Never
            };
            let mut handle = std::io::stdout();
            write_usage::<M>(&mut handle, program, style, effective, palette);
        }
    }
    return;
}

fn first_rune_width(s: &str) -> usize {
    let mut chars = s.chars();
    match chars.next() {
        Some(value) => return value.len_utf8(),
        None => return 0,
    }
}

fn resolve_color_mode<M: Flags_Model>(
    args: &[String],
    style: Parsing_Style,
    fallback: Color_Mode,
) -> Color_Mode {
    let schema = M::schema();
    let mut color_mode = fallback;
    let mut field_index: usize = 0;
    while field_index < schema.fields.len() {
        let descriptor = &schema.fields[field_index];
        if !descriptor.color {
            field_index += 1;
            continue;
        }
        let name = get_field_name(descriptor);
        let short = get_field_short(descriptor);
        let mut i: usize = 0;
        'scan_args: while i < args.len() {
            let mut arg: &str = &args[i];
            if style == Parsing_Style::Unix && arg == "--" {
                break;
            }
            if !arg.starts_with('-') {
                i += 1;
                continue;
            }
            arg = &arg[1..];
            let is_short = style == Parsing_Style::Unix && !arg.starts_with('-');
            if arg.starts_with('-') {
                if style == Parsing_Style::Colon {
                    i += 1;
                    continue;
                }
                arg = &arg[1..];
            }
            let mut value: &str = "";
            let mut has_value = false;
            if is_short {
                let short_text = match short {
                    Some(text) => text,
                    None => {
                        i += 1;
                        continue;
                    }
                };
                loop {
                    if arg.is_empty() {
                        i += 1;
                        continue 'scan_args;
                    }
                    let width = first_rune_width(arg);
                    let option = &arg[..width];
                    arg = &arg[width..];
                    if option == short_text {
                        value = arg;
                        has_value = !value.is_empty();
                        break;
                    }
                    let mut prefix_ok = false;
                    let mut prefix_bool = false;
                    let mut j: usize = 0;
                    while j < schema.fields.len() {
                        match get_field_short(&schema.fields[j]) {
                            Some(other_short) => {
                                if other_short == option {
                                    prefix_ok = true;
                                    prefix_bool = schema.fields[j].field_type.is_boolean();
                                    break;
                                }
                            }
                            None => {}
                        }
                        j += 1;
                    }
                    if !prefix_ok || !prefix_bool {
                        i += 1;
                        continue 'scan_args;
                    }
                }
            } else {
                let mut flag_name = arg;
                let mut assignment_index = find_byte(arg, b'=', 0);
                if style == Parsing_Style::Colon {
                    let colon_index = find_byte(arg, b':', 0);
                    let use_colon = match assignment_index {
                        None => match colon_index {
                            Some(_) => true,
                            None => false,
                        },
                        Some(assign_pos) => match colon_index {
                            Some(colon_pos) => colon_pos < assign_pos,
                            None => false,
                        },
                    };
                    if use_colon {
                        assignment_index = colon_index;
                    }
                }
                match assignment_index {
                    Some(index) => {
                        flag_name = &arg[..index];
                        value = &arg[index + 1..];
                        has_value = true;
                    }
                    None => {}
                }
                if flag_name != name {
                    i += 1;
                    continue;
                }
            }
            if !has_value && style == Parsing_Style::Unix && i + 1 < args.len() {
                i += 1;
                value = &args[i];
                has_value = true;
            }
            if !has_value {
                i += 1;
                continue;
            }
            match value {
                "never" | "Never" => color_mode = Color_Mode::Never,
                "auto" | "Auto" => color_mode = Color_Mode::Auto,
                "always" | "Always" => color_mode = Color_Mode::Always,
                _ => {}
            }
            i += 1;
        }
        field_index += 1;
    }
    return color_mode;
}

fn base_name(path: &str) -> String {
    let bytes = path.as_bytes();
    let mut last_separator: Option<usize> = None;
    let mut i: usize = 0;
    while i < bytes.len() {
        if bytes[i] == b'/' || bytes[i] == b'\\' {
            last_separator = Some(i);
        }
        i += 1;
    }
    match last_separator {
        Some(index) => return path[index + 1..].to_string(),
        None => return path.to_string(),
    }
}

/// Parses arguments into an annotated model or exits if there was an error.
/// This is a convenience wrapper over [`parse_with_options`] and [`print_errors`].
pub fn parse_or_exit<M: Flags_Model>(
    model: &mut M,
    program_args: &[String],
    style: Parsing_Style,
    color: Color_Mode,
    palette: &Color_Palette,
) {
    assert!(
        !program_args.is_empty(),
        "Program arguments slice is empty."
    );
    let program = base_name(&program_args[0]);
    let args: &[String] = if program_args.len() > 1 {
        &program_args[1..]
    } else {
        &[]
    };
    let effective_color = resolve_color_mode::<M>(args, style, color);
    let result = parse_with_options(model, args, style, true, true);
    match result {
        Ok(()) => {}
        Err(error) => {
            if args.is_empty() {
                let stderr = std::io::stderr();
                let use_color = should_colorize_stream(effective_color, stderr.is_terminal());
                let effective = if use_color {
                    Color_Mode::Always
                } else {
                    Color_Mode::Never
                };
                let mut handle = std::io::stderr();
                write_usage::<M>(&mut handle, &program, style, effective, palette);
                write_out(&mut handle, "\n");
            }
            print_errors::<M>(&error, &program, style, effective_color, palette);
            let exit_code = match error {
                Error::Help_Request(_) => 0,
                Error::Parse_Error(_) => 1,
                Error::Open_File_Error(_) => 1,
                Error::Validation_Error(_) => 1,
            };
            std::process::exit(exit_code);
        }
    }
    return;
}
