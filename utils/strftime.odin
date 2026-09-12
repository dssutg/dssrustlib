// strftime()-related routines.
package utils

import "core:strconv"
import "core:strings"
import "core:time"
import "core:time/datetime"

// Month_Names are the full names of the months (January, February, ...).
Month_Names := [13]string {
	"",
	"January",
	"February",
	"March",
	"April",
	"May",
	"June",
	"July",
	"August",
	"September",
	"October",
	"November",
	"December",
}

// Weekday_Names are the full names of the weekdays (Sunday, Monday, ...).
Weekday_Names := [7]string {
	"Sunday",
	"Monday",
	"Tuesday",
	"Wednesday",
	"Thursday",
	"Friday",
	"Saturday",
}

// Timezone describes a fixed time zone used by strftime.
//
// Odin time points are epoch-based and zone-agnostic, so the zone abbreviation
// and offset have to be supplied explicitly. A zero value denotes UTC.
Timezone :: struct {
	name:   string, // alphabetic abbreviation (e.g., "EDT") emitted by %Z
	offset: i32, // offset east of UTC in seconds (e.g., -4 * 60 * 60 for EDT)
}

// strftime returns the formatted date by calling strftime_append.
strftime :: proc(
	format: string,
	tm: Maybe(time.Time) = nil,
	tz: Timezone = {},
	allocator := context.allocator,
	initial_cap: Maybe(int) = nil,
) -> string {
	n: int
	if c, ok := initial_cap.?; ok {
		n = c
	} else {
		n = strftime_append(nil, format, tm, tz)
	}

	dest := make([dynamic]byte, 0, n, allocator)
	strftime_append(&dest, format, tm, tz)
	return string(dest[:])
}

// strftime_append appends dest with the formatted date.
// If the date is not specified, now is used instead.
// it returns the number of bytes of the formatted string.
// If dest pointer is nil, it will not be appended and the function
// can be used to get the exact number of bytes to allocate
// before calling it again.
//
// strftime is the famous strftime() function that provides a very
// powerful, concise and intuitive way of formatting dates.
// It appends the formatted date t to the buffer b according to the
// format string.
//
// Most format specifiers of GNU date are implemented. It aims to be greatly
// compatible with the GNU strftime, although not completely and not all
// features are supported, because it's not a one-to-one port.
//
// See https://man7.org/linux/man-pages/man1/date.1.html for more information.
strftime_append :: proc(
	dest: ^[dynamic]byte,
	format: string,
	tm: Maybe(time.Time) = nil,
	tz: Timezone = {},
) -> int {
	// NOTE: Our primary goal is to make this function very fast,
	// so we sacrifice readability a lot.

	dest_buf := Buffer{buf = dest}

	// Unwrap the provided time or fallback to the current time.
	t: time.Time
	if val, ok := tm.?; ok {
		t = val
	} else {
		t = time.now()
	}

	// Convert the time to its components once.
	dt, _ := time.time_to_datetime(t)
	year := int(dt.year)
	month := int(dt.month)
	day := int(dt.day)
	hour := int(dt.hour)
	minute := int(dt.minute)
	second := int(dt.second)
	ord, _ := datetime.components_to_ordinal(year, month, day)
	weekday := int(datetime.day_of_week(ord))
	millisecond := int(dt.nano / 1000_000)
	_ = millisecond // kept for doc-parity with the ported reference implementation
	yday := year_day_components(year, month, day)

	// f is the remaining format string.
	f := format

	for len(f) != 0 {
		// Jump to the first possible f specifier
		// ignoring all the rest bytes for analysis,
		// as well as appending them all at once.
		// IndexByte may utilize SIMD instructions
		// so it's more efficient.
		i := strings.index_byte(f, '%')
		if i < 0 || i == len(f) - 1 {
			// No f specifier found or the percent is at the end of the string.
			// Write the rest of the f string and break.
			buffer_append(&dest_buf, f)
			break
		}

		// Write the bytes before the f specifier.
		buffer_append(&dest_buf, f[:i])

		// Skip everything up to percent (inclusive).
		f = f[i + 1:]

		// Dispatch the padding specifier.
		read_pad_byte := f[0]
		pad_byte := read_pad_byte
		custom_pad := pad_byte == '0' || pad_byte == '-' || pad_byte == '_'
		if custom_pad {
			if len(f) == 1 { 	// if nothing after padding
				buffer_append(&dest_buf, '%') // append as-is
				buffer_append(&dest_buf, read_pad_byte) // append as-is
				break
			}
			f = f[1:] // skip padding character
		} else {
			pad_byte = '0' // default padding
		}

		// Dispatch the f specifier.
		switch f[0] {
		case 'F':
			// full date; like %+4Y-%m-%d
			m1 := u8(month / 10) + '0'
			m2 := u8(month % 10) + '0'
			d1 := u8(day / 10) + '0'
			d2 := u8(day % 10) + '0'
			strftime_append_pad_int4(&dest_buf, year, '0')
			buffer_append(&dest_buf, '-', m1, m2, '-', d1, d2)
		case 'D', 'x':
			// date; same as %m/%d/%y
			// %x is locale's date representation (e.g., 12/31/99)
			// but we make it the same as %D.
			y1 := u8(year / 10 % 10) + '0'
			y2 := u8(year % 10) + '0'
			m1 := u8(month / 10) + '0'
			m2 := u8(month % 10) + '0'
			d1 := u8(day / 10) + '0'
			d2 := u8(day % 10) + '0'
			buffer_append(&dest_buf, m1, m2, '/', d1, d2, '/', y1, y2)
		case 'T', 'X':
			// time; same as %H:%M:%S
			// %X is locale's time representation (e.g., 23:13:48)
			// but we make it the same as %T.
			h1 := u8(hour / 10) + '0'
			h2 := u8(hour % 10) + '0'
			m1 := u8(minute / 10) + '0'
			m2 := u8(minute % 10) + '0'
			s1 := u8(second / 10) + '0'
			s2 := u8(second % 10) + '0'
			buffer_append(&dest_buf, h1, h2, ':', m1, m2, ':', s1, s2)
		case 'R':
			// 24-hour hour and minute; same as %H:%M
			h1 := u8(hour / 10) + '0'
			h2 := u8(hour % 10) + '0'
			m1 := u8(minute / 10) + '0'
			m2 := u8(minute % 10) + '0'
			buffer_append(&dest_buf, h1, h2, ':', m1, m2)
		case 'r':
			// locale's 12-hour clock time (e.g., 11:11:04 PM)
			h := hour
			p := u8('a')
			if h >= 12 {
				p = 'p'
				h -= 12
			}
			if h == 0 {
				h = 12
			}
			h1 := u8(h / 10) + '0'
			h2 := u8(h % 10) + '0'
			m1 := u8(minute / 10) + '0'
			m2 := u8(minute % 10) + '0'
			s1 := u8(second / 10) + '0'
			s2 := u8(second % 10) + '0'
			buffer_append(&dest_buf, h1, h2, ':', m1, m2, ':', s1, s2, ' ', p, 'm')
		case 'c':
			// locale's date and time (e.g., Thu Mar  3 23:05:25 2005)
			buffer_append(&dest_buf, Weekday_Names[weekday][:3])
			buffer_append(&dest_buf, ' ')
			buffer_append(&dest_buf, Month_Names[month][:3])
			buffer_append(&dest_buf, ' ')
			d2 := u8(day % 10) + '0'
			if day >= 10 {
				d1 := u8(day / 10) + '0'
				buffer_append(&dest_buf, d1, d2, ' ')
			} else {
				buffer_append(&dest_buf, ' ', d2, ' ')
			}
			h1 := u8(hour / 10) + '0'
			h2 := u8(hour % 10) + '0'
			m1 := u8(minute / 10) + '0'
			m2 := u8(minute % 10) + '0'
			s1 := u8(second / 10) + '0'
			s2 := u8(second % 10) + '0'
			buffer_append(&dest_buf, h1, h2, ':', m1, m2, ':', s1, s2, ' ')
			strftime_append_pad_int4(&dest_buf, year, '0')
		case 'k':
			// hour, space padded (0..23); same as %_H
			h2 := u8(hour % 10) + '0'
			if hour >= 10 {
				h1 := u8(hour / 10) + '0'
				buffer_append(&dest_buf, h1, h2)
			} else {
				buffer_append(&dest_buf, ' ', h2)
			}
		case 'l':
			// hour, space padded (1..12); same as %_I
			h := hour
			if h >= 12 {
				h -= 12
			}
			if h == 0 {
				h = 12
			}
			h2 := u8(h % 10) + '0'
			if h >= 10 {
				h1 := u8(h / 10) + '0'
				buffer_append(&dest_buf, h1, h2)
			} else {
				buffer_append(&dest_buf, ' ', h2)
			}
		case 'e':
			// day of month, space padded; same as %_d
			d2 := u8(day % 10) + '0'
			if day >= 10 {
				d1 := u8(day / 10) + '0'
				buffer_append(&dest_buf, d1, d2)
			} else {
				buffer_append(&dest_buf, ' ', d2)
			}
		case 'H':
			// hour (00..23)
			strftime_append_pad_int2(&dest_buf, hour, pad_byte)
		case 'M':
			// minute (00..59)
			strftime_append_pad_int2(&dest_buf, minute, pad_byte)
		case 'S':
			// second (00..60)
			strftime_append_pad_int2(&dest_buf, second, pad_byte)
		case 'Y':
			// year
			strftime_append_pad_int4(&dest_buf, year, pad_byte)
		case 'G':
			// year of ISO week number (see %V); normally useful only with %V
			strftime_append_pad_int4(&dest_buf, year, pad_byte)
		case 'y':
			// last two digits of year (00..99)
			strftime_append_pad_int2(&dest_buf, year % 100, pad_byte)
		case 'g':
			// last two digits of year of ISO week number (see %G)
			strftime_append_pad_int2(&dest_buf, (year % 100 + 100) % 100, pad_byte)
		case 'C':
			// century; like %Y, except omit last two digits (e.g., 20)
			strftime_append_pad_int2(&dest_buf, year / 100, pad_byte)
		case 'q':
			// quarter of year (1..4)
			buffer_append(&dest_buf, u8((month - 1) / 3 + 1) + '0')
		case 'd':
			// day of month (e.g., 01)
			strftime_append_pad_int2(&dest_buf, day, pad_byte)
		case 'j':
			// day of year (001..366)
			strftime_append_pad_int3(&dest_buf, yday, pad_byte)
		case 'm':
			// month (01..12)
			strftime_append_pad_int2(&dest_buf, month, pad_byte)
		case 'w':
			// day of week (0..6); 0 is Sunday
			buffer_append(&dest_buf, u8(weekday) + '0')
		case 'V':
			// ISO week number, with Monday as first day of week (01..53)
			_, week := iso_week_components(year, month, day)
			strftime_append_pad_int2(&dest_buf, week, pad_byte)
		case 'U':
			// week number of year, with Sunday as first day of week (00..53)
			jan1_ord, _ := datetime.components_to_ordinal(year, 1, 1)
			jan1 := int(datetime.day_of_week(jan1_ord))
			first_sun_off := (7 - jan1) % 7
			week := (yday - 1 - first_sun_off + 7) / 7
			strftime_append_pad_int2(&dest_buf, week, pad_byte)
		case 'W':
			// week number of year, with Monday as first day of week (00..53)
			jan1_ord, _ := datetime.components_to_ordinal(year, 1, 1)
			jan1 := int(datetime.day_of_week(jan1_ord))
			first_mon_off := (7 - ((jan1 + 6) % 7)) % 7
			week := (yday - 1 - first_mon_off + 7) / 7
			strftime_append_pad_int2(&dest_buf, week, pad_byte)
		case 'I':
			// hour (01..12)
			h := hour
			if h >= 12 {
				h -= 12
			}
			if h == 0 {
				h = 12
			}
			strftime_append_pad_int2(&dest_buf, h, pad_byte)
		case 'P':
			// like %p, but lower case
			if hour >= 12 {
				buffer_append(&dest_buf, 'p', 'm')
			} else {
				buffer_append(&dest_buf, 'a', 'm')
			}
		case 'p':
			// locale's equivalent of either AM or PM; blank if not known
			if hour >= 12 {
				buffer_append(&dest_buf, 'P', 'M')
			} else {
				buffer_append(&dest_buf, 'A', 'M')
			}
		case 's':
			// seconds since the Epoch (1970-01-01 00:00 UTC)
			buf: [32]byte
			s := strconv.write_int(buf[:], time.time_to_unix(t), 10)
			buffer_append(&dest_buf, s)
		case 'N':
			// nanoseconds (000000000..999999999)
			buf: [9]byte
			s := strconv.write_int(buf[:], i64(dt.nano), 10)
			buffer_append(&dest_buf, s)
		case '.':
			// milliseconds (000..999)
			strftime_append_pad_int3(&dest_buf, int(dt.nano / 1_000_000), pad_byte)
		case 'u':
			// day of week (1..7); 1 is Monday
			wday := weekday
			if wday == 0 {
				wday = 7
			}
			buffer_append(&dest_buf, u8(wday) + '0')
		case 'A':
			// locale's full weekday name (e.g., Sunday)
			buffer_append(&dest_buf, Weekday_Names[weekday])
		case 'a':
			// locale's abbreviated weekday name (e.g., Sun)
			buffer_append(&dest_buf, Weekday_Names[weekday][:3])
		case 'B':
			// locale's full month name (e.g., January)
			buffer_append(&dest_buf, Month_Names[month])
		case 'b', 'h':
			// locale's abbreviated month name (e.g., Jan)
			buffer_append(&dest_buf, Month_Names[month][:3])
		case 't':
			// a tab
			buffer_append(&dest_buf, '\t')
		case 'n':
			// a newline
			buffer_append(&dest_buf, '\n')
		case 'Z':
			// alphabetic time zone abbreviation (e.g., EDT)
			if tz.name != "" {
				buffer_append(&dest_buf, tz.name)
			} else if tz.offset == 0 {
				buffer_append(&dest_buf, "UTC")
			} else {
				// No abbreviation given, so derive a numeric UTC label (e.g., UTC+03:00).
				buffer_append(&dest_buf, "UTC")
				strftime_append_tz_hm(&dest_buf, tz.offset)
			}
		case 'z':
			// +hhmm numeric time zone (e.g., -0400)
			strftime_append_tz_hhmm(&dest_buf, tz.offset)
		case ':':
			n := len(f)
			switch {
			case n >= 4:
				if f[1] == ':' && f[2] == ':' && f[3] == 'z' {
					// %:::z - numeric time zone with : to necessary precision (e.g., -04, +05:30)
					strftime_append_tz_colonized(&dest_buf, tz.offset)
					f = f[4:] // consume :::z
					continue // skip consuming any byte because we've already done it
				}
			case n >= 3:
				if f[1] == ':' && f[2] == 'z' {
					// %::z - +hh:mm:ss numeric time zone (e.g., -04:00:00)
					strftime_append_tz_hms(&dest_buf, tz.offset)
					f = f[3:] // consume ::z
					continue // skip consuming any byte because we've already done it
				}
			case n >= 2:
				if f[1] == 'z' {
					// %:z - +hh:mm numeric time zone (e.g., -04:00)
					strftime_append_tz_hm(&dest_buf, tz.offset)
					f = f[2:] // consume :z
					continue // skip consuming any byte because we've already done it
				}
			}
			buffer_append(&dest_buf, '%', ':')
		case '%':
			// a literal %
			buffer_append(&dest_buf, '%')
		case:
			// append as-is any other byte
			if custom_pad {
				buffer_append(&dest_buf, '%', read_pad_byte, f[0])
			} else {
				buffer_append(&dest_buf, '%', f[0])
			}
		}

		f = f[1:] // skip the f specifier
	}

	return dest_buf.len
}

// year_day_components returns the day of the year for the provided date
// (1..366). Leap years are considered.
@(private="file")
year_day_components :: proc(year, month, day: int) -> int {
	return days_before_month(datetime.Month(month), year) + day
}

// iso_week_components returns the ISO 8601 year and week number (1..53)
// of the provided date.
@(private="file")
iso_week_components :: proc(year, month, day: int) -> (iso_year, week: int) {
	// According to the rule that the first calendar week of a year is
	// the week that contains the first Thursday of the year.
	// We use January 4 as the reference point: Jan 4 is always in week 1.
	ord, _ := datetime.components_to_ordinal(year, month, day)
	weekday_mon := (int(datetime.day_of_week(ord)) + 6) % 7 + 1 // Monday = 1
	ord2 := year_day_components(year, month, day)

	week = (ord2 - weekday_mon + 10) / 7
	if week < 1 {
		return year - 1, weeks_in_iso_year(year - 1)
	}
	if week > weeks_in_iso_year(year) {
		return year + 1, 1
	}
	return year, week
}

// weeks_in_iso_year returns the number of ISO weeks in the provided year
// (52 or 53). A year has 53 weeks if Jan 1 is a Thursday, or if it is a
// leap year and Jan 1 is a Wednesday.
@(private="file")
weeks_in_iso_year :: proc(year: int) -> int {
	jan1_ord, _ := datetime.components_to_ordinal(year, 1, 1)
	jan1_mon := (int(datetime.day_of_week(jan1_ord)) + 6) % 7 + 1 // Monday = 1
	if jan1_mon == 4 || (time.is_leap_year(year) && jan1_mon == 3) {
		return 53
	}
	return 52
}

@(private="file")
strftime_append_pad_int2 :: proc(b: ^Buffer, x: int, pad_byte: u8) {
	x2 := u8(x % 10) + '0'
	switch pad_byte {
	case '0':
		x1 := u8(x / 10) + '0'
		buffer_append(b, x1, x2)
	case '-':
		if x >= 10 {
			x1 := u8(x / 10) + '0'
			buffer_append(b, x1, x2)
		} else {
			buffer_append(b, x2)
		}
	case '_':
		if x >= 10 {
			x1 := u8(x / 10) + '0'
			buffer_append(b, x1, x2)
		} else {
			buffer_append(b, ' ', x2)
		}
	}
}

@(private="file")
strftime_append_pad_int3 :: proc(b: ^Buffer, x: int, pad_byte: u8) {
	x3 := u8(x % 10) + '0'
	switch pad_byte {
	case '0':
		x1 := u8(x / 100 % 10) + '0'
		x2 := u8(x / 10 % 10) + '0'
		buffer_append(b, x1, x2, x3)
	case '-':
		switch {
		case x >= 100:
			x1 := u8(x / 100 % 10) + '0'
			x2 := u8(x / 10 % 10) + '0'
			buffer_append(b, x1, x2, x3)
		case x >= 10:
			x2 := u8(x / 10 % 10) + '0'
			buffer_append(b, x2, x3)
		case:
			buffer_append(b, x3)
		}
	case '_':
		switch {
		case x >= 100:
			x1 := u8(x / 100 % 10) + '0'
			x2 := u8(x / 10 % 10) + '0'
			buffer_append(b, x1, x2, x3)
		case x >= 10:
			x2 := u8(x / 10 % 10) + '0'
			buffer_append(b, ' ', x2, x3)
		case:
			buffer_append(b, ' ', ' ', x3)
		}
	}
}

@(private="file")
strftime_append_pad_int4 :: proc(b: ^Buffer, x: int, pad_byte: u8) {
	if x >= 10000 {
		buf: [32]byte
		s := strconv.write_int(buf[:], i64(x), 10)
		buffer_append(b, s)
		return
	}
	x4 := u8(x % 10) + '0'
	switch pad_byte {
	case '0':
		x1 := u8(x / 1000) + '0'
		x2 := u8(x / 100 % 10) + '0'
		x3 := u8(x / 10 % 10) + '0'
		buffer_append(b, x1, x2, x3, x4)
	case '-':
		switch {
		case x >= 1000:
			x1 := u8(x / 1000) + '0'
			x2 := u8(x / 100 % 10) + '0'
			x3 := u8(x / 10 % 10) + '0'
			buffer_append(b, x1, x2, x3, x4)
		case x >= 100:
			x2 := u8(x / 100 % 10) + '0'
			x3 := u8(x / 10 % 10) + '0'
			buffer_append(b, x2, x3, x4)
		case x >= 10:
			x3 := u8(x / 10 % 10) + '0'
			buffer_append(b, x3, x4)
		case:
			buffer_append(b, x4)
		}
	case '_':
		switch {
		case x >= 1000:
			x1 := u8(x / 1000) + '0'
			x2 := u8(x / 100 % 10) + '0'
			x3 := u8(x / 10 % 10) + '0'
			buffer_append(b, x1, x2, x3, x4)
		case x >= 100:
			x2 := u8(x / 100 % 10) + '0'
			x3 := u8(x / 10 % 10) + '0'
			buffer_append(b, ' ', x2, x3, x4)
		case x >= 10:
			x3 := u8(x / 10 % 10) + '0'
			buffer_append(b, ' ', ' ', x3, x4)
		case:
			buffer_append(b, ' ', ' ', ' ', x4)
		}
	}
}

// strftime_append_tz_hhmm appends the time zone offset in +hhmm form (e.g., -0400).
@(private="file")
strftime_append_tz_hhmm :: proc(b: ^Buffer, offset: i32) {
	sign := u8('+')
	o := offset
	if o < 0 {
		sign = '-'
		o = -o
	}
	h := o / 3600
	m := (o % 3600) / 60
	buffer_append(b,
		sign,
		u8(h / 10) + '0', u8(h % 10) + '0',
		u8(m / 10) + '0', u8(m % 10) + '0',
	)
}

// strftime_append_tz_hm appends the time zone offset in +hh:mm form (e.g., -04:00).
@(private="file")
strftime_append_tz_hm :: proc(b: ^Buffer, offset: i32) {
	sign := u8('+')
	o := offset
	if o < 0 {
		sign = '-'
		o = -o
	}
	h := o / 3600
	m := (o % 3600) / 60
	buffer_append(b,
		sign,
		u8(h / 10) + '0', u8(h % 10) + '0',
		':',
		u8(m / 10) + '0', u8(m % 10) + '0',
	)
}

// strftime_append_tz_hms appends the time zone offset in +hh:mm:ss form (e.g., -04:00:00).
@(private="file")
strftime_append_tz_hms :: proc(b: ^Buffer, offset: i32) {
	sign := u8('+')
	o := offset
	if o < 0 {
		sign = '-'
		o = -o
	}
	s := o
	m := s / 60
	h := m / 60
	s %= 60
	m %= 60
	buffer_append(
		b,
		sign,
		u8(h / 10) + '0',
		u8(h % 10) + '0',
		':',
		u8(m / 10) + '0',
		u8(m % 10) + '0',
		':',
		u8(s / 10) + '0',
		u8(s % 10) + '0',
	)
}

// strftime_append_tz_colonized appends the time zone offset with colons only to
// the necessary precision (e.g., -04, +05:30, or +05:30:15).
@(private="file")
strftime_append_tz_colonized :: proc(b: ^Buffer, offset: i32) {
	sign := u8('+')
	o := offset
	if o < 0 {
		sign = '-'
		o = -o
	}
	s := o
	m := s / 60
	h := m / 60
	s %= 60
	m %= 60
	h1 := u8(h / 10) + '0'
	h2 := u8(h % 10) + '0'
	switch {
	case s != 0:
		// if non-zero seconds, minutes must be shown as well
		m1 := u8(m / 10) + '0'
		m2 := u8(m % 10) + '0'
		s1 := u8(s / 10) + '0'
		s2 := u8(s % 10) + '0'
		buffer_append(b, sign, h1, h2, ':', m1, m2, ':', s1, s2)
	case m != 0:
		// if zero seconds, then only append minutes if non-zero
		m1 := u8(m / 10) + '0'
		m2 := u8(m % 10) + '0'
		buffer_append(b, sign, h1, h2, ':', m1, m2)
	case:
		// both seconds and minutes are zero, append only hour
		buffer_append(b, sign, h1, h2)
	}
}

@(private="file")
Buffer :: struct {
	buf: ^[dynamic]byte, // the pointer to the destination buffer (can be nil)
	len: int, // total appended bytes (counted even if buf is nil)
}

@(private="file")
buffer_append :: proc{
	buffer_append_string,
	buffer_append_bytes,
}

@(private="file")
buffer_append_string :: proc(b: ^Buffer, v: string) {
	buffer_append_bytes(b, ..transmute([]byte)v)
}

@(private="file")
buffer_append_bytes :: proc(b: ^Buffer, v: ..byte) {
	if b.buf != nil {
		append(b.buf, ..v)
	}
	b.len += len(v)
}
