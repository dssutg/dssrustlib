//! Derive macros for the POD marker traits.
use proc_macro::{Delimiter, Group, Literal, TokenStream, TokenTree};

fn collect_tokens(input: TokenStream) -> Vec<TokenTree> {
    let mut tokens: Vec<TokenTree> = Vec::new();
    for token in input {
        tokens.push(token);
    }
    return tokens;
}

fn tokens_to_string(tokens: &[TokenTree]) -> String {
    let mut stream = TokenStream::new();
    for token in tokens {
        stream.extend([token.clone()]);
    }
    return stream.to_string();
}

fn is_punct(token: &TokenTree, character: char) -> bool {
    match token {
        TokenTree::Punct(punct) => return punct.as_char() == character,
        TokenTree::Ident(_) => return false,
        TokenTree::Literal(_) => return false,
        TokenTree::Group(_) => return false,
    }
}

fn as_ident(token: &TokenTree) -> Option<String> {
    match token {
        TokenTree::Ident(ident) => return Some(ident.to_string()),
        TokenTree::Punct(_) => return None,
        TokenTree::Literal(_) => return None,
        TokenTree::Group(_) => return None,
    }
}

fn as_group(token: &TokenTree) -> Option<&Group> {
    match token {
        TokenTree::Group(group) => return Some(group),
        TokenTree::Ident(_) => return None,
        TokenTree::Punct(_) => return None,
        TokenTree::Literal(_) => return None,
    }
}

fn as_literal(token: &TokenTree) -> Option<&Literal> {
    match token {
        TokenTree::Literal(literal) => return Some(literal),
        TokenTree::Ident(_) => return None,
        TokenTree::Punct(_) => return None,
        TokenTree::Group(_) => return None,
    }
}

fn literal_string(raw: &str) -> Option<String> {
    if raw.len() < 2 {
        return None;
    }
    if !raw.starts_with('"') || !raw.ends_with('"') {
        return None;
    }
    let bytes = raw.as_bytes();
    let mut result = String::new();
    let mut index = 1usize;
    while index + 1 < raw.len() {
        result.push(bytes[index] as char);
        index += 1;
    }
    return Some(result);
}

fn parse_podbytes_attr(inner: &[TokenTree], crate_path: &mut String) {
    if inner.is_empty() {
        return;
    }
    let first = match as_ident(&inner[0]) {
        Some(name) => name,
        None => return,
    };
    if first != "podbytes" {
        return;
    }
    if inner.len() < 2 {
        return;
    }
    let group = match as_group(&inner[1]) {
        Some(value) => value,
        None => return,
    };
    if group.delimiter() != Delimiter::Parenthesis {
        return;
    }
    let args = collect_tokens(group.stream());
    let mut index = 0usize;
    while index + 2 < args.len() {
        if is_punct(&args[index + 1], '=') {
            let name = match as_ident(&args[index]) {
                Some(value) => value,
                None => {
                    index += 1;
                    continue;
                }
            };
            if name == "crate" {
                let literal = match as_literal(&args[index + 2]) {
                    Some(value) => value,
                    None => panic!("podbytes crate attribute must be a string literal"),
                };
                let raw = literal.to_string();
                match literal_string(&raw) {
                    Some(value) => {
                        *crate_path = value;
                    }
                    None => panic!("podbytes crate attribute must be a string literal"),
                }
            }
        }
        index += 1;
    }
    return;
}

fn join_parts(parts: &[String]) -> String {
    let mut result = String::new();
    let mut index = 0usize;
    while index < parts.len() {
        if index > 0 {
            result.push_str(", ");
        }
        result.push_str(&parts[index]);
        index += 1;
    }
    return result;
}

fn make_trait_path(crate_path: &str, trait_name: &str) -> String {
    let mut base = String::new();
    for character in crate_path.chars() {
        base.push(character);
    }
    while base.ends_with(':') {
        base.pop();
    }
    if base.is_empty() {
        return format!("::{}", trait_name);
    }
    return format!("{}::{}", base, trait_name);
}

fn parse_generics(generic_tokens: &[TokenTree], marker_path: &str) -> (String, String) {
    if generic_tokens.is_empty() {
        return (String::new(), String::new());
    }

    let mut params: Vec<Vec<TokenTree>> = Vec::new();
    let mut current: Vec<TokenTree> = Vec::new();
    let mut angle_depth = 0usize;
    for token in generic_tokens {
        if is_punct(token, '<') {
            angle_depth += 1;
            current.push(token.clone());
            continue;
        }
        if is_punct(token, '>') {
            if angle_depth > 0 {
                angle_depth -= 1;
            }
            current.push(token.clone());
            continue;
        }
        if is_punct(token, ',') && angle_depth == 0 {
            if !current.is_empty() {
                params.push(current);
                current = Vec::new();
            }
            continue;
        }
        current.push(token.clone());
    }
    if !current.is_empty() {
        params.push(current);
    }

    let mut impl_parts: Vec<String> = Vec::new();
    let mut type_parts: Vec<String> = Vec::new();

    for param in params.iter() {
        let mut start = 0usize;
        while start + 1 < param.len() && is_punct(&param[start], '#') {
            start += 2;
        }
        if start >= param.len() {
            continue;
        }

        if is_punct(&param[start], '\'') {
            if start + 1 >= param.len() {
                panic!("invalid lifetime parameter");
            }
            let lifetime = match as_ident(&param[start + 1]) {
                Some(value) => value,
                None => panic!("invalid lifetime parameter"),
            };
            let mut cutoff = param.len();
            let mut index = start + 2;
            while index < param.len() {
                if is_punct(&param[index], '=') {
                    cutoff = index;
                    break;
                }
                index += 1;
            }
            impl_parts.push(tokens_to_string(&param[start..cutoff]));
            type_parts.push(format!("'{}", lifetime));
            continue;
        }

        let first = match as_ident(&param[start]) {
            Some(value) => value,
            None => panic!("invalid generic parameter"),
        };

        if first == "const" {
            if start + 1 >= param.len() {
                panic!("invalid const generic parameter");
            }
            let const_name = match as_ident(&param[start + 1]) {
                Some(value) => value,
                None => panic!("invalid const generic parameter"),
            };
            let mut cutoff = param.len();
            let mut index = start + 2;
            while index < param.len() {
                if is_punct(&param[index], '=') {
                    cutoff = index;
                    break;
                }
                index += 1;
            }
            impl_parts.push(tokens_to_string(&param[start..cutoff]));
            type_parts.push(const_name);
            continue;
        }

        let mut cutoff = param.len();
        let mut index = start + 1;
        while index < param.len() {
            if is_punct(&param[index], '=') {
                cutoff = index;
                break;
            }
            index += 1;
        }

        let mut bounds: Vec<TokenTree> = Vec::new();
        if start + 1 < cutoff && is_punct(&param[start + 1], ':') {
            let mut bound_index = start + 2;
            while bound_index < cutoff {
                bounds.push(param[bound_index].clone());
                bound_index += 1;
            }
        }

        let mut impl_part = String::new();
        impl_part.push_str(&first);
        impl_part.push_str(": ");
        if !bounds.is_empty() {
            impl_part.push_str(&tokens_to_string(&bounds));
            impl_part.push_str(" + ");
        }
        impl_part.push_str(marker_path);
        impl_parts.push(impl_part);
        type_parts.push(first);
    }

    let impl_generics = join_parts(&impl_parts);
    let type_generics = join_parts(&type_parts);
    return (impl_generics, type_generics);
}

fn derive_marker(input: TokenStream, trait_name: &str) -> TokenStream {
    let tokens = collect_tokens(input);
    let mut crate_path = String::from("::podbytes");
    let mut keyword_index: Option<usize> = None;
    let mut index = 0usize;
    while index < tokens.len() {
        if let Some(name) = as_ident(&tokens[index]) {
            if name == "struct" || name == "enum" || name == "union" {
                keyword_index = Some(index);
                break;
            }
        }
        if is_punct(&tokens[index], '#') && index + 1 < tokens.len() {
            let group = match as_group(&tokens[index + 1]) {
                Some(value) => value,
                None => {
                    index += 1;
                    continue;
                }
            };
            if group.delimiter() == Delimiter::Bracket {
                let inner = collect_tokens(group.stream());
                parse_podbytes_attr(&inner, &mut crate_path);
            }
            index += 2;
            continue;
        }
        index += 1;
    }

    let keyword_position = match keyword_index {
        Some(value) => value,
        None => panic!("derive requires a struct, enum or union"),
    };
    let name_index = keyword_position + 1;
    if name_index >= tokens.len() {
        panic!("derive requires a type name");
    }
    let type_name = match as_ident(&tokens[name_index]) {
        Some(value) => value,
        None => panic!("derive requires a type name"),
    };

    let mut cursor = name_index + 1;
    let mut generic_tokens: Vec<TokenTree> = Vec::new();
    if cursor < tokens.len() && is_punct(&tokens[cursor], '<') {
        cursor += 1;
        let mut depth = 1usize;
        while cursor < tokens.len() {
            if is_punct(&tokens[cursor], '<') {
                depth += 1;
                generic_tokens.push(tokens[cursor].clone());
                cursor += 1;
                continue;
            }
            if is_punct(&tokens[cursor], '>') {
                let previous_is_dash = cursor > 0 && is_punct(&tokens[cursor - 1], '-');
                if previous_is_dash {
                    generic_tokens.push(tokens[cursor].clone());
                    cursor += 1;
                    continue;
                }
                depth -= 1;
                if depth == 0 {
                    cursor += 1;
                    break;
                }
                generic_tokens.push(tokens[cursor].clone());
                cursor += 1;
                continue;
            }
            generic_tokens.push(tokens[cursor].clone());
            cursor += 1;
        }
    }

    let mut where_tokens: Vec<TokenTree> = Vec::new();
    let mut where_found = false;
    let mut where_cursor = cursor;
    while where_cursor < tokens.len() {
        if let Some(name) = as_ident(&tokens[where_cursor]) {
            if name == "where" {
                where_found = true;
                where_cursor += 1;
                break;
            }
        }
        where_cursor += 1;
    }
    if where_found {
        while where_cursor < tokens.len() {
            if is_punct(&tokens[where_cursor], ';') {
                break;
            }
            if let Some(group) = as_group(&tokens[where_cursor]) {
                if group.delimiter() == Delimiter::Brace {
                    break;
                }
            }
            where_tokens.push(tokens[where_cursor].clone());
            where_cursor += 1;
        }
    }

    let marker_path = make_trait_path(&crate_path, trait_name);
    let generics = parse_generics(&generic_tokens, &marker_path);
    let impl_generics = generics.0;
    let type_generics = generics.1;
    let where_clause = tokens_to_string(&where_tokens);

    let mut output = String::new();
    output.push_str("unsafe impl");
    if !impl_generics.is_empty() {
        output.push('<');
        output.push_str(&impl_generics);
        output.push('>');
    }
    output.push(' ');
    output.push_str(&marker_path);
    output.push_str(" for ");
    output.push_str(&type_name);
    if !type_generics.is_empty() {
        output.push('<');
        output.push_str(&type_generics);
        output.push('>');
    }
    if !where_clause.is_empty() {
        output.push_str(" where ");
        output.push_str(&where_clause);
    }
    output.push_str(" {}");

    match output.parse::<TokenStream>() {
        Ok(stream) => return stream,
        Err(error) => panic!("failed to build derive output: {}", error),
    }
}

/// Derives `Pod`.
#[proc_macro_derive(Pod, attributes(podbytes))]
pub fn derive_pod(input: TokenStream) -> TokenStream {
    return derive_marker(input, "Pod");
}

/// Derives `Zeroable`.
#[proc_macro_derive(Zeroable, attributes(podbytes))]
pub fn derive_zeroable(input: TokenStream) -> TokenStream {
    return derive_marker(input, "Zeroable");
}

/// Derives `AnyBitPattern`.
#[proc_macro_derive(AnyBitPattern, attributes(podbytes))]
pub fn derive_anybitpattern(input: TokenStream) -> TokenStream {
    return derive_marker(input, "AnyBitPattern");
}

/// Derives `NoUninit`.
#[proc_macro_derive(NoUninit, attributes(podbytes))]
pub fn derive_nouninit(input: TokenStream) -> TokenStream {
    return derive_marker(input, "NoUninit");
}
