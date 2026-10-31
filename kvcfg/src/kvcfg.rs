use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseErrorMessage {
    Expected_Key_Value_Pair,      // expected key-value pair separated by equals
    Cannot_Handle_Key_Value_Pair, // callback failed to handle the key-value pair
}

// ParseError is the error returned by the kv-parser.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParseError {
    pub msg: ParseErrorMessage,
    pub line_no: isize, // line number in the key-value input with the error
}

// HandlerError is the error returned by the user-defined handler.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HandlerError<E> {
    pub msg: E,
    pub line_no: isize, // line number in the key-value input with the error
}

// Error is the error returned by the kv-parser or the user-defiend handler.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Error<E> {
    ParseError(ParseError),
    HandlerError(HandlerError<E>),
}

// parse_to_map returns the parsed key-value map parsed from the provided data
// in kv-format, or an error, if any. The semantics of the both key and value
// are not defined, i.e., the procedure simply fills the result map with the
// key-value pairs. This can be useful for localization strings.
//
// The returned map and its key/value strings borrow from the provided data,
// so the data must stay alive for as long as the map is used. Free the map
// with delete once done.
pub fn parse_to_map<'a>(data: &'a str) -> (HashMap<&'a str, &'a str>, Option<Error<isize>>) {
    let mut result: HashMap<&'a str, &'a str> = HashMap::new();

    let parse_err = parse_with_callback(
        data,
        |key, value, result_ptr: &mut HashMap<&'a str, &'a str>| {
            result_ptr.insert(key, value);
            0
        },
        &mut result,
    );

    (result, parse_err)
}

// parse_with_callback parses the data in the kv-format, and calls handle_pair
// to handle each parsed pair. If the handler callback returns false, the
// parser stops and returns a ParseError with the line number in the data
// where the error occurred.
//
// user_data is passed to handle_pair on every call. The key and value passed
// to handle_pair borrow from the provided data.
pub fn parse_with_callback<'a, E, F, U>(
    data: &'a str,
    mut handle_pair: F,
    user_data: &mut U,
) -> Option<Error<E>>
where
    E: Default + PartialEq,
    F: FnMut(&'a str, &'a str, &mut U) -> E,
{
    let mut line_no: isize = 1;
    for line in data.lines() {
        // Ignore leading and trailing whitespace.
        let line = line.trim();

        // Ignore empty line or comments.
        if line.is_empty() || line.starts_with('#') {
            line_no += 1;
            continue;
        }

        // Parse at most 2 =-separated parts in this line.
        let eq = match line.find('=') {
            Some(eq) => eq,
            None => {
                // Only key value pairs expected.
                return Some(Error::ParseError(ParseError {
                    msg: ParseErrorMessage::Expected_Key_Value_Pair,
                    line_no,
                }));
            }
        };

        // Ignore spaces around the equal sign in both key and value.
        let key = line[..eq].trim();
        let value = line[eq + 1..].trim();

        // Call the handler callback with the parsed key-value pair.
        let msg = handle_pair(key, value, user_data);
        if msg != E::default() {
            return Some(Error::HandlerError(HandlerError { msg, line_no }));
        }

        line_no += 1;
    }

    None
}
