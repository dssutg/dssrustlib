package utils

import "core:strings"
import "core:time"
import "core:time/datetime"

// DayDuration is the duration of one day.
Day_Duration :: 24 * time.Hour

// Days_Per_Week is the number of days in a week.
Days_Per_Week :: 7

// Hour_12 describes 12-hour format.
Hour_12 :: struct {
	hour:  int, // 12-hour format (1..12)
	is_pm: bool, // Is this hour PM - true, AM - false
}

// hour12_string returns the string representation of the 12-hour format.
// The returned string is allocated with allocator, so the caller must delete it.
hour12_string :: proc(hour12: Hour_12, allocator := context.allocator) -> string {
	sb := strings.builder_make_len_cap(0, len("12 PM"), allocator = allocator)
	strings.write_int(&sb, hour12.hour)
	strings.write_string(&sb, hour12.is_pm ? " PM" : " AM")
	return strings.to_string(sb)
}

// hour12_to_24_format returns the 24-hour format of the 12-format time.
// The 12-hour format is assumed to be valid.
hour12_to_24_format :: proc(hour12: Hour_12) -> int {
	// Handle special case.
	if hour12.hour == 12 {
		return hour12.is_pm ? 12 : 0
	}
	// General conversion.
	return hour12.is_pm ? hour12.hour + 12 : hour12.hour
}

// make_hour12_from_24 returns the 12-hour format of the 24-format time.
// If the provided hour is out of range, it is clamped to be within
// 0...23 hours.
make_hour12_from_24 :: proc(hour24: int) -> Hour_12 {
	// Clamp the hour to be valid.
	h := clamp(hour24, 0, 23)

	// General conversion.
	hour12 := Hour_12 {
		is_pm = h / 12 != 0,
	}
	h %= 12

	// Handle special case.
	hour12.hour = h == 0 ? 12 : h

	return hour12
}

// is_weekend reports whether the provided week day is either Saturday or Sunday.
is_weekend :: proc(weekday: datetime.Weekday) -> bool {
	return weekday == .Saturday || weekday == .Sunday
}

// get_time_midnight returns the same calendar date as the provided
// time but at the midnight time, i.e., the very start of the day
// described by the time point.
get_time_midnight :: proc(t: time.Time) -> time.Time {
	dt, _ := time.time_to_datetime(t)
	dt.hour = 0
	dt.minute = 0
	dt.second = 0
	dt.nano = 0
	r, _ := time.datetime_to_time(dt)
	return r
}

// get_day_duration returns the duration of the day described by the provided time.
get_day_duration :: proc(t: time.Time) -> time.Duration {
	return time.diff(get_time_midnight(t), t)
}

// duration_between_day_times wraps subtraction of two day-based durations and
// returns the positive duration from start to end within a 24-hour day
// (wraps around if negative).
duration_between_day_times :: proc(start, end: time.Duration) -> time.Duration {
	diff := end - start
	return diff < 0 ? diff + Day_Duration : diff
}

// hms_to_duration returns the duration of the provided 24-hour
// format HH:MM:SS time.
hms_to_duration :: proc(hour, minute, second: int) -> time.Duration {
	return time.Duration(hour * 60 * 60 + minute * 60 + second) * time.Second
}

// sleep_until_hms sleeps until the specified day time.
// If the current time is already later the provided one,
// then sleep until the same time on the next day.
sleep_until_hms :: proc(hour, minute, second: int) {
	start := get_day_duration(time.now())
	end := hms_to_duration(hour, minute, second)
	time.sleep(duration_between_day_times(start, end))
}

// days_in_month returns the number of days in the provided month.
// Leap years are considered.
days_in_month :: proc(month: datetime.Month, year: int) -> int {
	if month == .February {
		return time.is_leap_year(year) ? 29 : 28
	}

	// With the special case of February eliminated, the pattern is
	//	31 30 31 30 31 30 31 31 30 31 30 31
	// Adding m&1 produces the basic alternation;
	// adding (m>>3)&1 inverts the alternation starting in August.
	//
	// Bitwise breakdown:
	//
	// (m + (m >> 3)) & 1  =>  1 0 1 0 1 0 1 1 0 1 0 1
	// (a + b) & 1 = (a + b) % 2 = a ^ b
	//
	// So, m>>3 = reverse flag
	// When bit3 is one, (a+b)&1 reverses the alternation,
	// otherwise it's straight bit.
	//
	// month   month (binary)      alternation
	//     0   0_00_0              <dont-care>
	//     1   0_00_1 + 0 = 000_1  1
	//     2   0_01_0 + 0 = 001_0  0
	//     3   0_01_1 + 0 = 001_1  1
	//     4   0_10_0 + 0 = 010_0  0
	//     5   0_10_1 + 0 = 010_1  1
	//     6   0_11_0 + 0 = 011_0  0
	//     7   0_11_1 + 0 = 011_1  1
	//      NOTE: Now it's reversed:
	//     8   1_00_0 + 1 = 100_1  1
	//     9   1_00_1 + 1 = 101_0  0
	//    10   1_01_0 + 1 = 101_1  1
	//    11   1_01_1 + 1 = 110_0  0
	//    12   1_10_0 + 1 = 110_1  1
	m := int(month)
	return 30 + int((m + m >> 3) & 1)
}

// days_before_month returns the number of days in the provided month.
// Leap years are considered.
days_before_month :: proc(month: datetime.Month, year: int) -> int {
	days := int(time.days_before[int(month) - 1])
	if time.is_leap_year(year) && month >= .February {
		return days + 1 // add one day to February (28 -> 29)
	}
	return days
}

// month_start_weekday returns the weekday (0 is Sunday) of the first day in this month.
// This function along with days_in_month is a must-have to build
// a month calendar.
month_start_weekday :: proc(month: datetime.Month, year: int) -> int {
	ord, _ := datetime.components_to_ordinal(year, int(month), 1)
	return int(datetime.day_of_week(ord))
}

// print_standard_month_calendar prints the standard calendar
// starting with Sunday.
print_standard_month_calendar :: proc(
	month: datetime.Month,
	year: int,
	allocator := context.allocator,
) -> string {
	sb := strings.builder_make_len_cap(0, 256, allocator = allocator)

	header1_len := len(Month_Names[int(month) - 1]) + 1 + digit_count_uint64(abs_to_uint64(i64(year)))
	if year < 0 {
		header1_len += 1 // for minus sign
	}

	header2 :: "Su Mo Tu We Th Fr Sa"

	// Print space to center header 1.
	for i in 0 ..< (len(header2) - header1_len) / 2 {
		strings.write_byte(&sb, ' ')
	}

	// Print header 1.
	strings.write_string(&sb, Month_Names[int(month) - 1])
	strings.write_byte(&sb, ' ')
	strings.write_int(&sb, year)
	strings.write_byte(&sb, '\n')

	// Print header 2.
	strings.write_string(&sb, header2)
	strings.write_byte(&sb, '\n')

	// Compute calendar properties.
	start_day := month_start_weekday(month, year)
	days := days_in_month(month, year)

	// Print space to skip previous month's weekdays.
	for i in 0 ..< start_day * 3 {
		strings.write_byte(&sb, ' ')
	}

	// Print the calendar.
	col := start_day
	for day in 1 ..= days {
		day_hi := day / 10 % 10
		day_lo := day % 10
		strings.write_byte(&sb, day_hi == 0 ? ' ' : byte(day_hi) + '0')
		strings.write_byte(&sb, byte(day_lo) + '0')
		strings.write_byte(&sb, ' ')
		col += 1
		if col % 7 == 0 {
			strings.write_byte(&sb, '\n')
		}
	}
	if col % 7 != 0 {
		strings.write_byte(&sb, '\n')
	}

	return strings.to_string(sb)
}
