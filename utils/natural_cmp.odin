package utils

// natural_cmp compares two strings using natural ordering.
// For example, "file2" < "file10", unlike lexicographical ordering
// that seems weird in this particular case and should not be used.
// This routine is very useful for sorting lists with numeric suffixes.
// Returns -1 if a < b, 1 if a > b, 0 if equal.
// This function is optimized for speed and does not allocate anything.
// Only ASCII digits are considered as digits.
// The comparison is done in linear time.
natural_cmp :: proc(a, b: string) -> int {
	ai, bi := 0, 0
	an, bn := len(a), len(b)

	for ai < an || bi < bn { 	// while either of the strings can be iterated
		if ai >= an || bi >= bn { 	// if one of the strings exhausted
			if ai >= an { 	// a ended earlier, b has remaining, so a < b
				return -1
			}
			if bi >= bn { 	// b ended earlier, a has remaining, so a > b
				return 1
			}
		}

		// Get next segment type: digit run or non-digit run.
		a_is_digit := a[ai] >= '0' && a[ai] <= '9'
		b_is_digit := b[bi] >= '0' && b[bi] <= '9'

		if a_is_digit && b_is_digit {
			// Compare numeric segments.
			ai_start, bi_start := ai, bi

			// Skip leading zeros but count them.
			for ai < an && a[ai] == '0' {
				ai += 1
			}
			for bi < bn && b[bi] == '0' {
				bi += 1
			}

			// Find end of number (remaining digits after leading zeros).
			ai_digits_start := ai
			for ai < an && a[ai] >= '0' && a[ai] <= '9' {
				ai += 1
			}
			bi_digits_start := bi
			for bi < bn && b[bi] >= '0' && b[bi] <= '9' {
				bi += 1
			}

			a_digits_len := ai - ai_digits_start
			b_digits_len := bi - bi_digits_start

			// If both numbers are all zeros (e.g., "000"), digits_len == 0 => treat as zero.
			if a_digits_len == 0 && b_digits_len == 0 {
				// Tie on numeric value; break tie by shorter leading-zero sequence first.
				a_leading := ai_digits_start - ai_start
				b_leading := bi_digits_start - bi_start
				if a_leading != b_leading {
					if a_leading < b_leading {
						return -1
					}
					return 1
				}
				continue
			}

			// Compare by length of significant digits.
			if a_digits_len != b_digits_len {
				if a_digits_len < b_digits_len {
					return -1
				}
				return 1
			}

			// Same length -> lexicographic compare of digit runs.
			for i in 0 ..< a_digits_len {
				ac := a[ai_digits_start + i]
				bc := b[bi_digits_start + i]
				if ac != bc {
					if ac < bc {
						return -1
					}
					return 1
				}
			}

			// Numeric values equal; tie-breaker: fewer leading zeros sorts first.
			a_leading := ai_digits_start - ai_start
			b_leading := bi_digits_start - bi_start
			if a_leading != b_leading {
				if a_leading < b_leading {
					return -1
				}
				return 1
			}

			// Continue from current ai, bi (they already point after digit runs).
			continue
		}

		if a_is_digit != b_is_digit {
			// One digit-run vs non-digit-run: decide by comparing the first character types.
			// We consider digit < non-digit (matches common natural sort).
			if a_is_digit {
				return -1
			}
			return 1
		}

		// Both non-digits: compare run of non-digits.

		// Find the end of both non-digit runs.
		ai_start, bi_start := ai, bi
		for ai < an && (a[ai] < '0' || a[ai] > '9') {
			ai += 1
		}
		for bi < bn && (b[bi] < '0' || b[bi] > '9') {
			bi += 1
		}

		// Compare lexicographically the bytes that are in both runs.
		a_len := ai - ai_start
		b_len := bi - bi_start
		for i in 0 ..< min(a_len, b_len) {
			ac := a[ai_start + i]
			bc := b[bi_start + i]
			if ac != bc {
				if ac < bc {
					return -1
				}
				return 1
			}
		}

		// If one run shorter, shorter run sorts first.
		if a_len != b_len {
			if a_len < b_len {
				return -1
			}
			return 1
		}
	}

	// All inequality checks are done, both strings exhausted,
	// so they are equal.
	return 0
}
