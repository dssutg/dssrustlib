package utils

// is_hex_digit reports whether c is a hexadecimal digit: 0-9, a-f, A-F.
is_hex_digit :: proc(c: $T) -> bool {return is_decimal_digit(c) || is_hex_letter(c)}

// is_upper_hex_digit reports whether c is an uppercase hexadecimal digit: 0-9, A-F.
is_upper_hex_digit :: proc(c: $T) -> bool {return is_decimal_digit(c) || is_upper_hex_letter(c)}

// is_lower_hex_digit reports whether c is a lowercase hexadecimal digit: 0-9, a-f.
is_lower_hex_digit :: proc(c: $T) -> bool {return is_decimal_digit(c) || is_lower_hex_letter(c)}

// is_hex_letter reports whether c is a hexadecimal letter: a-f, A-F.
is_hex_letter :: proc(c: $T) -> bool {return is_upper_hex_letter(c) || is_lower_hex_letter(c)}

// is_upper_hex_letter reports whether c is an uppercase hexadecimal letter: A-F.
is_upper_hex_letter :: proc(c: $T) -> bool {return c >= 'A' && c <= 'F'}

// is_lower_hex_letter reports whether c is a lowercase hexadecimal letter: a-f.
is_lower_hex_letter :: proc(c: $T) -> bool {return c >= 'a' && c <= 'f'}

// is_decimal_digit reports whether c is a decimal digit: 0-9.
is_decimal_digit :: proc(c: $T) -> bool {return c >= '0' && c <= '9'}
