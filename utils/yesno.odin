package utils

import "core:bufio"
import "core:fmt"
import "core:io"
import "core:strings"

// ask_yes_no prompts the user with the given question and returns true for
// "yes" and false for "no". It accepts "y", "yes", "n", "no" (any case). If the
// reader hits EOF, it returns the provided default_val.
ask_yes_no :: proc(r: io.Reader, w: io.Writer, question: string, default_val: bool, allocator := context.allocator) -> bool {
	reader: bufio.Reader
	bufio.reader_init(&reader, r, allocator = allocator)
	defer bufio.reader_destroy(&reader)

	for {
		default_prompt := "y/N"
		if default_val {
			default_prompt = "Y/n"
		}

		fmt.wprintf(w, "%s [%s]: ", question, default_prompt)
		line, err := bufio.reader_read_string(&reader, '\n', allocator)
		if err != nil {
			// on EOF or other read error, return default
			return default_val
		}

		low := strings.to_lower(line, allocator)
		response := strings.trim_space(low)
		if response == "" {
			delete(low, allocator)
			delete(line, allocator)
			return default_val
		}

		switch response {
		case "y", "yes":
			delete(low, allocator)
			delete(line, allocator)
			return true
		case "n", "no":
			delete(low, allocator)
			delete(line, allocator)
			return false
		case:
			fmt.wprintln(w, "Please answer yes or no (y/n).")
		}
		delete(low, allocator)
		delete(line, allocator)
	}
}
