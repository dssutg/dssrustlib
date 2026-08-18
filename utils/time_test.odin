package utils

import "core:fmt"
import "core:testing"

@(test)
test_hour12 :: proc(t: ^testing.T) {
	for hour24 in 0 ..< 24 {
		hour12 := make_hour12_from_24(hour24)
		testing.expect(
			t,
			hour12_to_24_format(hour12) == hour24,
			fmt.tprintf("bad conversion for hour %d", hour24),
		)
	}
}
