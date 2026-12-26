//! Derive macros for tinyjson's serialization Serialize and Deserialize traits.

extern crate proc_macro;

use proc_macro::{Delimiter, Literal, TokenStream, TokenTree};
use std::str::FromStr;

#[derive(Clone)]
enum DefaultAttr {
    Flag,
    Path(String),
}

#[derive(Clone, Default)]
struct Attr {
    default: Option<DefaultAttr>,
    rename: Option<String>,
    rename_all: Option<String>,
    deny_unknown_fields: bool,
    skip: bool,
    skip_serializing: bool,
    skip_deserializing: bool,
    crate_path: Option<String>,
    try_from: Option<String>,
    into: Option<String>,
}

struct Field {
    attrs: Attr,
    name: String,
    ty: String,
}

struct Variant {
    attrs: Attr,
    name: String,
}

enum ItemKind {
    Struct(Vec<Field>),
    UnitStruct,
    Enum(Vec<Variant>),
}

struct Item {
    attrs: Attr,
    name: String,
    kind: ItemKind,
}

fn compile_error(message: &str) -> TokenStream {
    let escaped = format!("{:?}", message);
    let source = format!("compile_error!({})", escaped);
    return match TokenStream::from_str(&source) {
        Ok(tokens) => tokens,
        Err(_) => TokenStream::new(),
    };
}

/// Derive the Serialize trait for a struct or enum.
#[proc_macro_derive(Serialize, attributes(json, tinyjson))]
pub fn derive_serialize(input: TokenStream) -> TokenStream {
    let item = match parse_item(input) {
        Ok(item) => item,
        Err(message) => return compile_error(&message),
    };
    let source = match generate_serialize(&item) {
        Ok(source) => source,
        Err(message) => return compile_error(&message),
    };
    return match TokenStream::from_str(&source) {
        Ok(tokens) => tokens,
        Err(error) => compile_error(&format!("generated invalid tokens: {}", error)),
    };
}

/// Derive the Deserialize trait for a struct or enum.
#[proc_macro_derive(Deserialize, attributes(json, tinyjson))]
pub fn derive_deserialize(input: TokenStream) -> TokenStream {
    let item = match parse_item(input) {
        Ok(item) => item,
        Err(message) => return compile_error(&message),
    };
    let source = match generate_deserialize(&item) {
        Ok(source) => source,
        Err(message) => return compile_error(&message),
    };
    return match TokenStream::from_str(&source) {
        Ok(tokens) => tokens,
        Err(error) => compile_error(&format!("generated invalid tokens: {}", error)),
    };
}

fn is_punct(token: &TokenTree, ch: char) -> bool {
    match token {
        TokenTree::Punct(punct) => return punct.as_char() == ch,
        _ => return false,
    }
}

fn ident_text(token: &TokenTree) -> Option<String> {
    match token {
        TokenTree::Ident(ident) => return Some(ident.to_string()),
        _ => return None,
    }
}

fn parse_item(input: TokenStream) -> Result<Item, String> {
    let tokens: Vec<TokenTree> = input.into_iter().collect();
    let mut pos = 0usize;
    let attrs = parse_attrs(&tokens, &mut pos)?;
    skip_visibility(&tokens, &mut pos);
    let keyword = match tokens.get(pos) {
        Some(token) => match ident_text(token) {
            Some(text) => text,
            None => return Err("expected struct or enum".to_string()),
        },
        None => return Err("expected struct or enum".to_string()),
    };
    pos += 1;
    if keyword != "struct" && keyword != "enum" {
        return Err("only structs and enums are supported".to_string());
    }
    let name = match tokens.get(pos) {
        Some(token) => match ident_text(token) {
            Some(text) => text,
            None => return Err("expected item name".to_string()),
        },
        None => return Err("expected item name".to_string()),
    };
    pos += 1;
    if let Some(token) = tokens.get(pos) {
        if is_punct(token, '<') {
            return Err("generic items are not supported".to_string());
        }
    }
    if keyword == "struct" {
        match tokens.get(pos) {
            Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Brace => {
                let fields = parse_fields(group.stream())?;
                return Ok(Item {
                    attrs: attrs,
                    name: name,
                    kind: ItemKind::Struct(fields),
                });
            }
            Some(TokenTree::Punct(punct)) if punct.as_char() == ';' => {
                return Ok(Item {
                    attrs: attrs,
                    name: name,
                    kind: ItemKind::UnitStruct,
                });
            }
            Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Parenthesis => {
                return Err("tuple structs are not supported".to_string());
            }
            _ => return Err("expected struct body".to_string()),
        }
    }
    match tokens.get(pos) {
        Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Brace => {
            let variants = parse_variants(group.stream())?;
            return Ok(Item {
                attrs: attrs,
                name: name,
                kind: ItemKind::Enum(variants),
            });
        }
        _ => return Err("expected enum body".to_string()),
    }
}

fn skip_visibility(tokens: &[TokenTree], pos: &mut usize) {
    if *pos < tokens.len() {
        if let Some(text) = ident_text(&tokens[*pos]) {
            if text == "pub" {
                *pos += 1;
                if *pos < tokens.len() {
                    if let TokenTree::Group(group) = &tokens[*pos] {
                        if group.delimiter() == Delimiter::Parenthesis {
                            *pos += 1;
                        }
                    }
                }
            }
        }
    }
}

fn parse_attrs(tokens: &[TokenTree], pos: &mut usize) -> Result<Attr, String> {
    let mut attrs = Attr::default();
    while *pos < tokens.len() {
        if !is_punct(&tokens[*pos], '#') {
            break;
        }
        *pos += 1;
        match tokens.get(*pos) {
            Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Bracket => {
                parse_attr_group(group.stream(), &mut attrs)?;
                *pos += 1;
            }
            _ => return Err("expected attribute group".to_string()),
        }
    }
    return Ok(attrs);
}

fn parse_attr_group(stream: TokenStream, attrs: &mut Attr) -> Result<(), String> {
    let tokens: Vec<TokenTree> = stream.into_iter().collect();
    if tokens.is_empty() {
        return Ok(());
    }
    let name = match ident_text(&tokens[0]) {
        Some(text) => text,
        None => return Ok(()),
    };
    if name != "json" && name != "tinyjson" {
        return Ok(());
    }
    if tokens.len() < 2 {
        return Ok(());
    }
    match &tokens[1] {
        TokenTree::Group(group) if group.delimiter() == Delimiter::Parenthesis => {
            return parse_json_body(group.stream(), attrs);
        }
        _ => return Ok(()),
    }
}

fn parse_json_body(stream: TokenStream, attrs: &mut Attr) -> Result<(), String> {
    let tokens: Vec<TokenTree> = stream.into_iter().collect();
    let mut start = 0usize;
    let mut pos = 0usize;
    while pos <= tokens.len() {
        let at_end = pos == tokens.len();
        let at_comma = !at_end && is_punct(&tokens[pos], ',');
        if at_end || at_comma {
            if start < pos {
                parse_json_entry(&tokens[start..pos], attrs)?;
            }
            start = pos + 1;
        }
        pos += 1;
    }
    return Ok(());
}

fn parse_json_entry(entry: &[TokenTree], attrs: &mut Attr) -> Result<(), String> {
    if entry.is_empty() {
        return Ok(());
    }
    let name = match ident_text(&entry[0]) {
        Some(text) => text,
        None => return Ok(()),
    };
    let has_value = entry.len() >= 3 && is_punct(&entry[1], '=');
    match name.as_str() {
        "default" => {
            if has_value {
                let value = parse_string_token(&entry[2])?;
                attrs.default = Some(DefaultAttr::Path(value));
            } else {
                attrs.default = Some(DefaultAttr::Flag);
            }
        }
        "rename" => {
            if has_value {
                attrs.rename = Some(parse_string_token(&entry[2])?);
            }
        }
        "rename_all" => {
            if has_value {
                attrs.rename_all = Some(parse_string_token(&entry[2])?);
            }
        }
        "deny_unknown_fields" => attrs.deny_unknown_fields = true,
        "skip" => {
            attrs.skip = true;
            attrs.skip_serializing = true;
            attrs.skip_deserializing = true;
        }
        "skip_serializing" => attrs.skip_serializing = true,
        "skip_deserializing" => attrs.skip_deserializing = true,
        "crate" => {
            if has_value {
                attrs.crate_path = Some(parse_string_token(&entry[2])?);
            }
        }
        "try_from" => {
            if has_value {
                attrs.try_from = Some(parse_string_token(&entry[2])?);
            }
        }
        "into" => {
            if has_value {
                attrs.into = Some(parse_string_token(&entry[2])?);
            }
        }
        _ => {}
    }
    return Ok(());
}

fn parse_string_token(token: &TokenTree) -> Result<String, String> {
    match token {
        TokenTree::Literal(literal) => return parse_string_literal(literal),
        _ => return Err("expected a string literal attribute value".to_string()),
    }
}

fn parse_string_literal(literal: &Literal) -> Result<String, String> {
    let raw = literal.to_string();
    let bytes = raw.as_bytes();
    if bytes.len() < 2 || bytes[0] != b'"' || bytes[bytes.len() - 1] != b'"' {
        return Err("expected a quoted string".to_string());
    }
    let inner = &raw[1..raw.len() - 1];
    let mut out = String::new();
    let mut chars = inner.chars();
    loop {
        let next = chars.next();
        match next {
            Some(c) => {
                if c != '\\' {
                    out.push(c);
                    continue;
                }
                match chars.next() {
                    Some('n') => out.push('\n'),
                    Some('r') => out.push('\r'),
                    Some('t') => out.push('\t'),
                    Some('0') => out.push('\0'),
                    Some('"') => out.push('"'),
                    Some('\\') => out.push('\\'),
                    Some('\'') => out.push('\''),
                    Some('u') => {
                        let first = chars.next();
                        if first == Some('{') {
                            let mut hex = String::new();
                            let mut closing = None;
                            loop {
                                let hex_next = chars.next();
                                match hex_next {
                                    Some('}') => {
                                        closing = Some('}');
                                        break;
                                    }
                                    Some(ch) => hex.push(ch),
                                    None => break,
                                }
                            }
                            if closing.is_some() {
                                match u32::from_str_radix(&hex, 16) {
                                    Ok(code) => match char::from_u32(code) {
                                        Some(ch) => out.push(ch),
                                        None => out.push('?'),
                                    },
                                    Err(_) => out.push('?'),
                                }
                            }
                        } else {
                            let mut hex = String::new();
                            if let Some(ch) = first {
                                hex.push(ch);
                            }
                            for _ in 0..3 {
                                if let Some(ch) = chars.next() {
                                    hex.push(ch);
                                }
                            }
                            match u32::from_str_radix(&hex, 16) {
                                Ok(code) => match char::from_u32(code) {
                                    Some(ch) => out.push(ch),
                                    None => out.push('?'),
                                },
                                Err(_) => out.push('?'),
                            }
                        }
                    }
                    Some(other) => out.push(other),
                    None => {}
                }
            }
            None => break,
        }
    }
    return Ok(out);
}

fn parse_fields(stream: TokenStream) -> Result<Vec<Field>, String> {
    let tokens: Vec<TokenTree> = stream.into_iter().collect();
    let mut fields = Vec::new();
    let mut pos = 0usize;
    while pos < tokens.len() {
        if is_punct(&tokens[pos], ',') {
            pos += 1;
            continue;
        }
        let attrs = parse_attrs(&tokens, &mut pos)?;
        skip_visibility(&tokens, &mut pos);
        let name = match tokens.get(pos) {
            Some(token) => match ident_text(token) {
                Some(text) => text,
                None => return Err("expected field name".to_string()),
            },
            None => return Err("expected field name".to_string()),
        };
        pos += 1;
        if pos >= tokens.len() || !is_punct(&tokens[pos], ':') {
            return Err("expected `:` after field name".to_string());
        }
        pos += 1;
        let start = pos;
        let mut angle = 0i32;
        while pos < tokens.len() {
            if let TokenTree::Punct(punct) = &tokens[pos] {
                let ch = punct.as_char();
                if ch == '<' {
                    angle += 1;
                } else if ch == '>' {
                    if angle > 0 {
                        angle -= 1;
                    }
                } else if ch == ',' && angle == 0 {
                    break;
                }
            }
            pos += 1;
        }
        let ty_tokens: TokenStream = tokens[start..pos].iter().cloned().collect();
        let ty = ty_tokens.to_string();
        if ty.is_empty() {
            return Err("expected field type".to_string());
        }
        fields.push(Field {
            attrs: attrs,
            name: name,
            ty: ty,
        });
        if pos < tokens.len() && is_punct(&tokens[pos], ',') {
            pos += 1;
        }
    }
    return Ok(fields);
}

fn parse_variants(stream: TokenStream) -> Result<Vec<Variant>, String> {
    let tokens: Vec<TokenTree> = stream.into_iter().collect();
    let mut variants = Vec::new();
    let mut pos = 0usize;
    while pos < tokens.len() {
        if is_punct(&tokens[pos], ',') {
            pos += 1;
            continue;
        }
        let attrs = parse_attrs(&tokens, &mut pos)?;
        skip_visibility(&tokens, &mut pos);
        let name = match tokens.get(pos) {
            Some(token) => match ident_text(token) {
                Some(text) => text,
                None => return Err("expected variant name".to_string()),
            },
            None => return Err("expected variant name".to_string()),
        };
        pos += 1;
        if let Some(token) = tokens.get(pos) {
            match token {
                TokenTree::Group(group) => {
                    if group.delimiter() == Delimiter::Parenthesis
                        || group.delimiter() == Delimiter::Brace
                    {
                        return Err("only unit enum variants are supported".to_string());
                    }
                }
                TokenTree::Punct(punct) if punct.as_char() == '=' => {
                    while pos < tokens.len() && !is_punct(&tokens[pos], ',') {
                        pos += 1;
                    }
                }
                _ => {}
            }
        }
        variants.push(Variant {
            attrs: attrs,
            name: name,
        });
        while pos < tokens.len() && !is_punct(&tokens[pos], ',') {
            pos += 1;
        }
        if pos < tokens.len() && is_punct(&tokens[pos], ',') {
            pos += 1;
        }
    }
    return Ok(variants);
}

fn to_snake(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut index = 0usize;
    while index < chars.len() {
        let ch = chars[index];
        if ch == '-' || ch == ' ' {
            out.push('_');
        } else if ch.is_ascii_uppercase() {
            if index > 0 {
                let prev = chars[index - 1];
                let next_lower = if index + 1 < chars.len() {
                    chars[index + 1].is_ascii_lowercase()
                } else {
                    false
                };
                let prev_break = prev.is_ascii_lowercase()
                    || prev.is_ascii_digit()
                    || (prev.is_ascii_uppercase() && next_lower);
                if prev != '_' && prev != '-' && prev_break {
                    out.push('_');
                }
            }
            out.push(ch.to_ascii_lowercase());
        } else {
            out.push(ch);
        }
        index += 1;
    }
    return out;
}

fn to_pascal(text: &str) -> String {
    let mut out = String::new();
    let mut capitalize = true;
    for ch in text.chars() {
        if ch == '_' || ch == '-' {
            capitalize = true;
            continue;
        }
        if capitalize {
            out.push(ch.to_ascii_uppercase());
            capitalize = false;
        } else {
            out.push(ch);
        }
    }
    return out;
}

fn to_camel(text: &str) -> String {
    let pascal = to_pascal(text);
    let mut chars = pascal.chars();
    let first = chars.next();
    let mut out = String::new();
    match first {
        Some(ch) => out.push(ch.to_ascii_lowercase()),
        None => {}
    }
    for ch in chars {
        out.push(ch);
    }
    return out;
}

fn apply_rename(style: Option<&str>, name: &str) -> String {
    match style {
        None => return name.to_string(),
        Some(style_name) => match style_name {
            "snake_case" => return to_snake(name),
            "camelCase" => return to_camel(name),
            "PascalCase" => return to_pascal(name),
            "kebab-case" => return to_snake(name).replace('_', "-"),
            "SCREAMING_SNAKE_CASE" => return to_snake(name).to_ascii_uppercase(),
            "SCREAMING-KEBAB-CASE" => return to_snake(name).replace('_', "-").to_ascii_uppercase(),
            "lowercase" => return name.to_ascii_lowercase(),
            "UPPERCASE" => return name.to_ascii_uppercase(),
            _ => return name.to_string(),
        },
    }
}

fn field_name_literal(item: &Item, field: &Field) -> String {
    let name = match &field.attrs.rename {
        Some(rename) => rename.clone(),
        None => apply_rename(item.attrs.rename_all.as_deref(), &field.name),
    };
    return format!("{:?}", name);
}

fn field_key_text(item: &Item, field: &Field) -> String {
    match &field.attrs.rename {
        Some(rename) => return rename.clone(),
        None => return apply_rename(item.attrs.rename_all.as_deref(), &field.name),
    }
}

fn variant_name_text(item: &Item, variant: &Variant) -> String {
    match &variant.attrs.rename {
        Some(rename) => return rename.clone(),
        None => return apply_rename(item.attrs.rename_all.as_deref(), &variant.name),
    }
}

fn item_type_name(item: &Item) -> String {
    match &item.attrs.rename {
        Some(rename) => return rename.clone(),
        None => return item.name.clone(),
    }
}

fn crate_path(item: &Item) -> String {
    match &item.attrs.crate_path {
        Some(path) => return path.trim().to_string(),
        None => return "::tinyjson".to_string(),
    }
}

fn generate_serialize(item: &Item) -> Result<String, String> {
    let krate = crate_path(item);
    let name = &item.name;
    let type_lit = format!("{:?}", item_type_name(item));
    if let Some(into_type) = &item.attrs.into {
        let mut code = String::new();
        code.push_str(&format!(
            "impl {}::__private::Serialize for {} {{\n",
            krate, name
        ));
        code.push_str(
            "fn serialize<S>(&self, serializer: S) -> ::std::result::Result<S::Ok, S::Error>\n",
        );
        code.push_str(&format!(
            "where S: {}::__private::ser::Serializer {{\n",
            krate
        ));
        code.push_str(&format!(
            "let value: {} = ::std::convert::Into::into(::std::clone::Clone::clone(self));\n",
            into_type
        ));
        code.push_str(&format!(
            "return {}::__private::Serialize::serialize(&value, serializer);\n",
            krate
        ));
        code.push_str("}\n}\n");
        return Ok(code);
    }
    match &item.kind {
        ItemKind::UnitStruct => {
            let mut code = String::new();
            code.push_str(&format!(
                "impl {}::__private::Serialize for {} {{\n",
                krate, name
            ));
            code.push_str(
                "fn serialize<S>(&self, serializer: S) -> ::std::result::Result<S::Ok, S::Error>\n",
            );
            code.push_str(&format!(
                "where S: {}::__private::ser::Serializer {{\n",
                krate
            ));
            code.push_str(&format!(
                "return {}::__private::ser::Serializer::serialize_unit_struct(serializer, {});\n",
                krate, type_lit
            ));
            code.push_str("}\n}\n");
            return Ok(code);
        }
        ItemKind::Struct(fields) => {
            let mut code = String::new();
            code.push_str(&format!(
                "impl {}::__private::Serialize for {} {{\n",
                krate, name
            ));
            code.push_str(
                "fn serialize<S>(&self, serializer: S) -> ::std::result::Result<S::Ok, S::Error>\n",
            );
            code.push_str(&format!(
                "where S: {}::__private::ser::Serializer {{\n",
                krate
            ));
            code.push_str(&format!(
                "let mut state = {}::__private::ser::Serializer::serialize_struct(serializer, {}, {}usize)?;\n",
                krate,
                type_lit,
                fields.len()
            ));
            for field in fields {
                let key_lit = field_name_literal(item, field);
                let skipped = field.attrs.skip || field.attrs.skip_serializing;
                if skipped {
                    code.push_str(&format!(
                        "{}::__private::ser::SerializeStruct::skip_field(&mut state, {})?;\n",
                        krate, key_lit
                    ));
                } else {
                    code.push_str(&format!(
                        "{}::__private::ser::SerializeStruct::serialize_field(&mut state, {}, &self.{})?;\n",
                        krate, key_lit, field.name
                    ));
                }
            }
            code.push_str(&format!(
                "return {}::__private::ser::SerializeStruct::end(state);\n",
                krate
            ));
            code.push_str("}\n}\n");
            return Ok(code);
        }
        ItemKind::Enum(variants) => {
            let mut code = String::new();
            code.push_str(&format!(
                "impl {}::__private::Serialize for {} {{\n",
                krate, name
            ));
            code.push_str(
                "fn serialize<S>(&self, serializer: S) -> ::std::result::Result<S::Ok, S::Error>\n",
            );
            code.push_str(&format!(
                "where S: {}::__private::ser::Serializer {{\n",
                krate
            ));
            code.push_str("match self {\n");
            let mut index = 0usize;
            for variant in variants {
                let variant_lit = format!("{:?}", variant_name_text(item, variant));
                code.push_str(&format!(
                    "{}::{} => return {}::__private::ser::Serializer::serialize_unit_variant(serializer, {}, {}u32, {}),\n",
                    name, variant.name, krate, type_lit, index, variant_lit
                ));
                index += 1;
            }
            code.push_str("}\n}\n}\n");
            return Ok(code);
        }
    }
}

fn is_option_type(ty: &str) -> bool {
    let mut compact = String::new();
    for ch in ty.chars() {
        if !ch.is_whitespace() {
            compact.push(ch);
        }
    }
    if compact.starts_with("Option<") {
        return true;
    }
    if compact.contains("::Option<") {
        return true;
    }
    return false;
}

fn field_attr_default_expr(field: &Field) -> Option<String> {
    if let Some(default) = &field.attrs.default {
        return Some(match default {
            DefaultAttr::Flag => "::std::default::Default::default()".to_string(),
            DefaultAttr::Path(path) => format!("{}()", path),
        });
    }
    return None;
}

fn container_default_expr(item: &Item) -> Option<String> {
    if let Some(default) = &item.attrs.default {
        return Some(match default {
            DefaultAttr::Flag => "::std::default::Default::default()".to_string(),
            DefaultAttr::Path(path) => format!("{}()", path),
        });
    }
    return None;
}

fn container_default_line(item: &Item) -> String {
    let expr = match container_default_expr(item) {
        Some(value) => value,
        None => "::std::default::Default::default()".to_string(),
    };
    return format!(
        "let __default: Self::Value = {};\nlet _ = &__default;\n",
        expr
    );
}

fn field_default_expr(item: &Item, field: &Field) -> Option<String> {
    if let Some(expr) = field_attr_default_expr(field) {
        return Some(expr);
    }
    if field.attrs.skip || field.attrs.skip_deserializing {
        return Some("::std::default::Default::default()".to_string());
    }
    if item.attrs.default.is_some() {
        return Some(format!("__default.{}", field.name));
    }
    if is_option_type(&field.ty) {
        return Some("::std::option::Option::None".to_string());
    }
    return None;
}

fn seq_field_default_expr(item: &Item, field: &Field) -> Option<String> {
    if let Some(expr) = field_attr_default_expr(field) {
        return Some(expr);
    }
    if item.attrs.default.is_some() {
        return Some(format!("__default.{}", field.name));
    }
    return None;
}

fn generate_deserialize(item: &Item) -> Result<String, String> {
    let krate = crate_path(item);
    let name = &item.name;
    let type_lit = format!("{:?}", item_type_name(item));
    if let Some(try_from_type) = &item.attrs.try_from {
        let mut code = String::new();
        code.push_str(&format!(
            "impl<'de> {}::__private::Deserialize<'de> for {} {{\n",
            krate, name
        ));
        code.push_str(
            "fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>\n",
        );
        code.push_str(&format!(
            "where D: {}::__private::de::Deserializer<'de> {{\n",
            krate
        ));
        code.push_str(&format!(
            "let value = <{} as {}::__private::Deserialize<'de>>::deserialize(deserializer)?;\n",
            try_from_type, krate
        ));
        code.push_str(&format!(
            "match <Self as ::std::convert::TryFrom<{}>>::try_from(value) {{\n",
            try_from_type
        ));
        code.push_str(
            "::std::result::Result::Ok(value) => return ::std::result::Result::Ok(value),\n",
        );
        code.push_str(&format!(
            "::std::result::Result::Err(error) => return ::std::result::Result::Err(<D::Error as {}::__private::de::Error>::custom(error)),\n",
            krate
        ));
        code.push_str("}\n}\n}\n");
        return Ok(code);
    }
    match &item.kind {
        ItemKind::UnitStruct => {
            let mut code = String::new();
            code.push_str(&format!(
                "impl<'de> {}::__private::Deserialize<'de> for {} {{\n",
                krate, name
            ));
            code.push_str(
                "fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>\n",
            );
            code.push_str(&format!(
                "where D: {}::__private::de::Deserializer<'de> {{\n",
                krate
            ));
            code.push_str("struct __Visitor;\n");
            code.push_str(&format!(
                "impl<'de> {}::__private::de::Visitor<'de> for __Visitor {{\n",
                krate
            ));
            code.push_str(&format!("type Value = {};\n", name));
            code.push_str("fn expecting(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {\n");
            code.push_str(&format!("return formatter.write_str({});\n", type_lit));
            code.push_str("}\n");
            code.push_str(&format!(
                "fn visit_unit<E: {}::__private::de::Error>(self) -> ::std::result::Result<Self::Value, E> {{\n",
                krate
            ));
            code.push_str(&format!("return ::std::result::Result::Ok({});\n", name));
            code.push_str("}\n}\n");
            code.push_str(&format!(
                "return {}::__private::de::Deserializer::deserialize_unit_struct(deserializer, {}, __Visitor);\n",
                krate, type_lit
            ));
            code.push_str("}\n}\n");
            return Ok(code);
        }
        ItemKind::Struct(fields) => {
            return generate_struct_deserialize(item, fields, &krate, name, &type_lit);
        }
        ItemKind::Enum(variants) => {
            return generate_enum_deserialize(item, variants, &krate, name, &type_lit);
        }
    }
}

fn generate_struct_deserialize(
    item: &Item,
    fields: &[Field],
    krate: &str,
    name: &str,
    type_lit: &str,
) -> Result<String, String> {
    let mut active_keys: Vec<String> = Vec::new();
    let mut active_fields: Vec<(usize, &Field, Vec<String>)> = Vec::new();
    let mut defaults: Vec<Option<String>> = Vec::new();
    for field in fields {
        let active = !(field.attrs.skip || field.attrs.skip_deserializing);
        defaults.push(field_default_expr(item, field));
        if active {
            let key_text = field_key_text(item, field);
            active_keys.push(format!("{:?}", key_text));
            active_fields.push((active_fields.len(), field, Vec::new()));
            let _ = key_text;
        }
    }
    let active_count = active_fields.len();
    let key_list = active_keys.join(", ");
    let mut code = String::new();
    code.push_str(&format!(
        "impl<'de> {}::__private::Deserialize<'de> for {} {{\n",
        krate, name
    ));
    code.push_str("fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>\n");
    code.push_str(&format!(
        "where D: {}::__private::de::Deserializer<'de> {{\n",
        krate
    ));
    code.push_str("struct __Visitor;\n");
    code.push_str(&format!(
        "impl<'de> {}::__private::de::Visitor<'de> for __Visitor {{\n",
        krate
    ));
    code.push_str(&format!("type Value = {};\n", name));
    code.push_str(
        "fn expecting(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {\n",
    );
    code.push_str(&format!(
        "return formatter.write_str(concat!(\"struct \", {}));\n",
        type_lit
    ));
    code.push_str("}\n");

    // visit_seq
    code.push_str(&format!(
        "fn visit_seq<A>(self, mut seq: A) -> ::std::result::Result<Self::Value, A::Error>\nwhere A: {}::__private::de::SeqAccess<'de> {{\n",
        krate
    ));
    if item.attrs.default.is_some() {
        code.push_str(&container_default_line(item));
    }
    let mut active_index = 0usize;
    for (index, field) in fields.iter().enumerate() {
        let active = !(field.attrs.skip || field.attrs.skip_deserializing);
        if active {
            code.push_str(&format!(
                "let __field_{} = match {}::__private::de::SeqAccess::next_element::<{}>(&mut seq)? {{\n",
                index, krate, field.ty
            ));
            code.push_str("::std::option::Option::Some(value) => value,\n");
            match seq_field_default_expr(item, field) {
                Some(expr) => {
                    code.push_str(&format!("::std::option::Option::None => {},\n", expr));
                }
                None => {
                    code.push_str(&format!(
                        "::std::option::Option::None => return ::std::result::Result::Err(<A::Error as {}::__private::de::Error>::invalid_length({}usize, &concat!(\"struct \", {}))),\n",
                        krate, active_index, type_lit
                    ));
                }
            }
            code.push_str("};\n");
            active_index += 1;
        } else {
            let default = match &defaults[index] {
                Some(expr) => expr.clone(),
                None => "::std::default::Default::default()".to_string(),
            };
            code.push_str(&format!("let __field_{} = {};\n", index, default));
        }
    }
    code.push_str(&format!("return ::std::result::Result::Ok({} {{\n", name));
    for (index, field) in fields.iter().enumerate() {
        code.push_str(&format!("{}: __field_{},\n", field.name, index));
    }
    code.push_str("});\n}\n");

    // visit_map
    code.push_str(&format!(
        "fn visit_map<A>(self, mut map: A) -> ::std::result::Result<Self::Value, A::Error>\nwhere A: {}::__private::de::MapAccess<'de> {{\n",
        krate
    ));
    if item.attrs.default.is_some() {
        code.push_str(&container_default_line(item));
    }
    for (index, field) in fields.iter().enumerate() {
        let active = !(field.attrs.skip || field.attrs.skip_deserializing);
        if active {
            code.push_str(&format!(
                "let mut __field_{}: ::std::option::Option<{}> = ::std::option::Option::None;\n",
                index, field.ty
            ));
        }
    }
    code.push_str(&format!(
        "loop {{ let __key = match {}::__private::de::MapAccess::next_key::<::std::string::String>(&mut map)? {{ ::std::option::Option::Some(key) => key, ::std::option::Option::None => break }};\n",
        krate
    ));
    code.push_str("match __key.as_str() {\n");
    for (index, field) in fields.iter().enumerate() {
        let active = !(field.attrs.skip || field.attrs.skip_deserializing);
        if !active {
            continue;
        }
        let key_lit = format!("{:?}", field_key_text(item, field));
        code.push_str(&format!("{} => {{\n", key_lit));
        code.push_str(&format!(
            "if ::std::option::Option::is_some(&__field_{}) {{\nreturn ::std::result::Result::Err(<A::Error as {}::__private::de::Error>::duplicate_field({}));\n}}\n",
            index, krate, key_lit
        ));
        code.push_str(&format!(
            "__field_{} = ::std::option::Option::Some({}::__private::de::MapAccess::next_value::<{}>(&mut map)?);\n}}\n",
            index, krate, field.ty
        ));
    }
    code.push_str("__other => {\n");
    if item.attrs.deny_unknown_fields {
        code.push_str(&format!(
            "return ::std::result::Result::Err(<A::Error as {}::__private::de::Error>::unknown_field(__other, &[{}]));\n",
            krate, key_list
        ));
    } else {
        code.push_str(&format!(
            "let _ = {}::__private::de::MapAccess::next_value::<{}::__private::de::IgnoredAny>(&mut map)?;\n",
            krate, krate
        ));
    }
    code.push_str("}\n}\n}\n");

    for (index, field) in fields.iter().enumerate() {
        let active = !(field.attrs.skip || field.attrs.skip_deserializing);
        if active {
            match &defaults[index] {
                Some(expr) => {
                    code.push_str(&format!(
                        "let __field_{} = match __field_{} {{ ::std::option::Option::Some(value) => value, ::std::option::Option::None => {} }};\n",
                        index, index, expr
                    ));
                }
                None => {
                    let key_lit = format!("{:?}", field_key_text(item, field));
                    code.push_str(&format!(
                        "let __field_{} = match __field_{} {{ ::std::option::Option::Some(value) => value, ::std::option::Option::None => return ::std::result::Result::Err(<A::Error as {}::__private::de::Error>::missing_field({})) }};\n",
                        index, index, krate, key_lit
                    ));
                }
            }
        } else {
            let default = match &defaults[index] {
                Some(expr) => expr.clone(),
                None => "::std::default::Default::default()".to_string(),
            };
            code.push_str(&format!("let __field_{} = {};\n", index, default));
        }
    }
    code.push_str(&format!("return ::std::result::Result::Ok({} {{\n", name));
    for (index, field) in fields.iter().enumerate() {
        code.push_str(&format!("{}: __field_{},\n", field.name, index));
    }
    code.push_str("});\n}\n}\n");
    let _ = active_count;
    code.push_str(&format!(
        "return {}::__private::de::Deserializer::deserialize_struct(deserializer, {}, &[{}], __Visitor);\n",
        krate, type_lit, key_list
    ));
    code.push_str("}\n}\n");
    return Ok(code);
}

fn generate_enum_deserialize(
    item: &Item,
    variants: &[Variant],
    krate: &str,
    name: &str,
    type_lit: &str,
) -> Result<String, String> {
    let mut variant_literals: Vec<String> = Vec::new();
    for variant in variants {
        variant_literals.push(format!("{:?}", variant_name_text(item, variant)));
    }
    let variant_list = variant_literals.join(", ");
    let mut code = String::new();
    code.push_str(&format!(
        "impl<'de> {}::__private::Deserialize<'de> for {} {{\n",
        krate, name
    ));
    code.push_str("fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>\n");
    code.push_str(&format!(
        "where D: {}::__private::de::Deserializer<'de> {{\n",
        krate
    ));
    code.push_str("struct __Visitor;\n");
    code.push_str(&format!(
        "impl<'de> {}::__private::de::Visitor<'de> for __Visitor {{\n",
        krate
    ));
    code.push_str(&format!("type Value = {};\n", name));
    code.push_str(
        "fn expecting(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {\n",
    );
    code.push_str(&format!(
        "return formatter.write_str(concat!(\"enum \", {}));\n",
        type_lit
    ));
    code.push_str("}\n");
    code.push_str(&format!(
        "fn visit_enum<A>(self, data: A) -> ::std::result::Result<Self::Value, A::Error>\nwhere A: {}::__private::de::EnumAccess<'de> {{\n",
        krate
    ));
    code.push_str(&format!(
        "let (__variant, __access): (::std::string::String, _) = {}::__private::de::EnumAccess::variant::<::std::string::String>(data)?;\n",
        krate
    ));
    code.push_str("match __variant.as_str() {\n");
    for (index, variant) in variants.iter().enumerate() {
        let variant_lit = format!("{:?}", variant_name_text(item, variant));
        code.push_str(&format!(
            "{} => {{ {}::__private::de::VariantAccess::unit_variant(__access)?; return ::std::result::Result::Ok({}::{}); }}\n",
            variant_lit, krate, name, variant.name
        ));
        let _ = index;
    }
    code.push_str(&format!(
        "__other => return ::std::result::Result::Err(<A::Error as {}::__private::de::Error>::unknown_variant(__other, &[{}])),\n",
        krate, variant_list
    ));
    code.push_str("}\n}\n}\n");
    code.push_str(&format!(
        "return {}::__private::de::Deserializer::deserialize_enum(deserializer, {}, &[{}], __Visitor);\n",
        krate, type_lit, variant_list
    ));
    code.push_str("}\n}\n");
    return Ok(code);
}
