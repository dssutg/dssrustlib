// Yes/no console prompt.
//
// Port of `yesno.rs`. The original's `io.Reader`/`io.Writer` map onto the
// `std::io::BufRead`/`std::io::Write` traits; the internal `bufio.Reader`
// wrapper is not needed because `BufRead` already buffers. Write errors are
// ignored exactly like the unchecked `fmt.wprintf`/`fmt.wprintln` calls.

use std::io::{BufRead, Write};

// ask_yes_no prompts the user with the given question and returns true for
// "yes" and false for "no". It accepts "y", "yes", "n", "no" (any case). If the
// reader hits EOF, it returns the provided default_val.
pub fn ask_yes_no(
    r: &mut impl BufRead,
    w: &mut impl Write,
    question: &str,
    default_val: bool,
) -> bool {
    loop {
        let mut default_prompt = "y/N";
        if default_val {
            default_prompt = "Y/n";
        }

        // fmt.wprintf(w, "%s [%s]: ", question, default_prompt)
        let _ = write!(w, "{} [{}]: ", question, default_prompt);

        let mut line = String::new();
        if r.read_line(&mut line).is_err() {
            // on EOF or other read error, return default
            return default_val;
        }

        let low = simple_to_lower(&line);
        let response = low.trim(); // strings.trim_space
        if response == "" {
            return default_val;
        }

        match response {
            "y" | "yes" => return true,
            "n" | "no" => return false,
            _ => {
                let _ = writeln!(w, "Please answer yes or no (y/n).");
            }
        }
    }
}

// core:strings.to_lower lowers each rune with the simple (one-to-one) Unicode
// lowercase mapping, mirroring the original call.
fn simple_to_lower(s: &str) -> String {
    s.chars().map(crate::string::rune_to_lower).collect()
}
