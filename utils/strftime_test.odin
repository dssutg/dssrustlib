package utils

import "core:fmt"
import "core:testing"
import "core:time"

@(test)
test_strftime :: proc(t: ^testing.T) {
	t0 := time.unix(0, 0)

	s := strftime("%Y-%m-%d %H:%M:%S", t0)
	defer delete(s)
	testing.expect(t, s == "1970-01-01 00:00:00", fmt.tprintf("got %q", s))

	s2 := strftime("%A, %B %d, %Y (week %V, day %j, %I:%M %p)", t0)
	defer delete(s2)
	testing.expect(
		t,
		s2 == "Thursday, January 01, 1970 (week 01, day 001, 12:00 AM)",
		fmt.tprintf("got %q", s2),
	)

	s3 := strftime("%e|%-d|%_d|%0d", t0)
	defer delete(s3)
	testing.expect(t, s3 == " 1|1| 1|01", fmt.tprintf("got %q", s3))

	s4 := strftime("%z|%Z", t0)
	defer delete(s4)
	testing.expect(t, s4 == "+0000|UTC", fmt.tprintf("got %q", s4))

	// NOTE: the original Go implementation only recognizes %:z and %::z
	// when they appear at the very end of the format string, so we test
	// them separately.
	s4a := strftime("%:z", t0)
	defer delete(s4a)
	testing.expect(t, s4a == "+00:00", fmt.tprintf("got %q", s4a))

	s4b := strftime("%::z", t0)
	defer delete(s4b)
	testing.expect(t, s4b == "+00:00:00", fmt.tprintf("got %q", s4b))

	s4c := strftime("%:::z", t0)
	defer delete(s4c)
	testing.expect(t, s4c == "+00", fmt.tprintf("got %q", s4c))

	s5 := strftime("%c", t0)
	defer delete(s5)
	testing.expect(t, s5 == "Thu Jan  1 00:00:00 1970", fmt.tprintf("got %q", s5))

	s6 := strftime("%s|%N", t0)
	defer delete(s6)
	testing.expect(t, s6 == "0|0", fmt.tprintf("got %q", s6))
}

@(test)
test_strftime_timezone :: proc(t: ^testing.T) {
	t0 := time.unix(0, 0)

	// Named timezone with a non-zero offset.
	edt := Timezone {
		name   = "EDT",
		offset = -4 * 60 * 60,
	}

	s := strftime("%z|%Z|%:::z", t0, edt)
	defer delete(s)
	testing.expect(t, s == "-0400|EDT|-04", fmt.tprintf("got %q", s))

	// %:z and %::z are only recognized at the very end of the format string
	// (a quirk inherited from the Go port), so test them separately.
	s_z := strftime("%:z", t0, edt)
	defer delete(s_z)
	testing.expect(t, s_z == "-04:00", fmt.tprintf("got %q", s_z))

	s_zz := strftime("%::z", t0, edt)
	defer delete(s_zz)
	testing.expect(t, s_zz == "-04:00:00", fmt.tprintf("got %q", s_zz))

	// Offset-only timezone: %Z derives a numeric UTC label.
	ist := Timezone {
		offset = 5 * 60 * 60 + 30 * 60,
	}
	s2 := strftime("%z|%Z|%:::z", t0, ist)
	defer delete(s2)
	testing.expect(t, s2 == "+0530|UTC+05:30|+05:30", fmt.tprintf("got %q", s2))

	// Sub-minute offsets are shown with %:::z only when non-zero seconds exist.
	odd := Timezone {
		offset = 5 * 60 * 60 + 30 * 60 + 15,
	}
	s3 := strftime("%:::z|%::z", t0, odd)
	defer delete(s3)
	testing.expect(t, s3 == "+05:30:15|+05:30:15", fmt.tprintf("got %q", s3))

	// Default zero timezone is UTC.
	s4 := strftime("%Z", t0)
	defer delete(s4)
	testing.expect(t, s4 == "UTC", fmt.tprintf("got %q", s4))

	// %:z and %::z are only recognized at the very end of the format string,
	// while %:::z is recognized anywhere (a quirk inherited from the Go port).
	s5 := strftime("t=%:z|%:::z done", t0, edt)
	defer delete(s5)
	testing.expect(t, s5 == "t=%:z|-04 done", fmt.tprintf("got %q", s5))
}
