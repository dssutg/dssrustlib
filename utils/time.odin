package utils

import "core:fmt"
import "core:io"
import "core:strings"
import "core:time"
import "core:time/datetime"

// DayDuration is the duration of one day.
Day_Duration :: 24 * time.Hour

// Days_Per_Week is the number of days in a week.
Days_Per_Week :: 7

// Seconds_Per_Minute is the number of seconds in a minute.
Seconds_Per_Minute :: 60

// Seconds_Per_Hour is the number of seconds in an hour.
Seconds_Per_Hour :: 60 * Seconds_Per_Minute

// Seconds_Per_Day is the number of seconds in a day.
Seconds_Per_Day :: 24 * Seconds_Per_Hour

// Seconds_Per_Week is the number of seconds in a week.
Seconds_Per_Week :: Days_Per_Week * Seconds_Per_Day

// Days_Per_400_Years is the number of days in a 400-year cycle (146097),
// which is the period after which the Gregorian calendar repeats.
Days_Per_400_Years :: 365 * 400 + 97

// Hour_12 describes 12-hour format.
Hour_12 :: struct {
	hour:  int, // 12-hour format (1..12)
	is_pm: bool, // Is this hour PM - true, AM - false
}

// hour12_string returns the string representation of the 12-hour format.
// The returned string is allocated with allocator, so the caller must delete it.
hour12_string :: proc(hour12: Hour_12, allocator := context.allocator) -> string {
	if hour12.is_pm {
		return fmt.aprintf("%d PM", hour12.hour, allocator = allocator)
	}
	return fmt.aprintf("%d AM", hour12.hour, allocator = allocator)
}

// hour12_to_24_format returns the 24-hour format of the 12-format time.
// The 12-hour format is assumed to be valid.
hour12_to_24_format :: proc(hour12: Hour_12) -> int {
	// Handle special case.
	if hour12.hour == 12 {
		if hour12.is_pm {
			return 12
		}
		return 0
	}
	// General conversion.
	if hour12.is_pm {
		return hour12.hour + 12
	}
	return hour12.hour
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
	if h == 0 {
		hour12.hour = 12
	} else {
		hour12.hour = h
	}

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

	if diff < 0 {
		return diff + Day_Duration
	}

	return diff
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

	duration := duration_between_day_times(start, end)

	time.sleep(duration)
}

// days_in_month returns the number of days in the provided month.
// Leap years are considered.
days_in_month :: proc(month: datetime.Month, year: int) -> int {
	if month == .February {
		if time.is_leap_year(year) {
			return 29
		}
		return 28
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
	return 30 + int((m + (m >> 3)) & 1)
}

// The running sum of the number of days before each month.
// This is only for non-leap years.
DaysBeforeMonthNonLeap := [12]int {
	0, // before January
	0 + 31, // before February
	0 + 31 + 28, // before March
	0 + 31 + 28 + 31, // before April
	0 + 31 + 28 + 31 + 30, // before May
	0 + 31 + 28 + 31 + 30 + 31, // before June
	0 + 31 + 28 + 31 + 30 + 31 + 30, // before July
	0 + 31 + 28 + 31 + 30 + 31 + 30 + 31, // before August
	0 + 31 + 28 + 31 + 30 + 31 + 30 + 31 + 31, // before September
	0 + 31 + 28 + 31 + 30 + 31 + 30 + 31 + 31 + 30, // before October
	0 + 31 + 28 + 31 + 30 + 31 + 30 + 31 + 31 + 30 + 31, // before November
	0 + 31 + 28 + 31 + 30 + 31 + 30 + 31 + 31 + 30 + 31 + 30, // before December
}

// The running sum of the number of days before each month.
// This is only for leap years.
DaysBeforeMonthLeap := [12]int {
	0, // before January
	0 + 31, // before February
	0 + 31 + 29, // before March
	0 + 31 + 29 + 31, // before April
	0 + 31 + 29 + 31 + 30, // before May
	0 + 31 + 29 + 31 + 30 + 31, // before June
	0 + 31 + 29 + 31 + 30 + 31 + 30, // before July
	0 + 31 + 29 + 31 + 30 + 31 + 30 + 31, // before August
	0 + 31 + 29 + 31 + 30 + 31 + 30 + 31 + 31, // before September
	0 + 31 + 29 + 31 + 30 + 31 + 30 + 31 + 31 + 30, // before October
	0 + 31 + 29 + 31 + 30 + 31 + 30 + 31 + 31 + 30 + 31, // before November
	0 + 31 + 29 + 31 + 30 + 31 + 30 + 31 + 31 + 30 + 31 + 30, // before December
}

// days_before_month returns the number of days in the provided month.
// Leap years are considered.
days_before_month :: proc(month: datetime.Month, year: int) -> int {
	if time.is_leap_year(year) {
		return DaysBeforeMonthLeap[int(month) - 1]
	}
	return DaysBeforeMonthNonLeap[int(month) - 1]
}

// month_start_weekday returns the weekday (0 is Sunday) of the first day in this month.
// This function along with days_in_month is a must-have to build
// a month calendar.
month_start_weekday :: proc(month: datetime.Month, year: int) -> int {
	ord, _ := datetime.components_to_ordinal(year, int(month), 1)
	return int(datetime.day_of_week(ord))
}

// print_standard_month_calendar prints the standard calendar
// starting with Sunday. Internal padding is allocated with allocator.
print_standard_month_calendar :: proc(
	w: io.Writer,
	month: datetime.Month,
	year: int,
	allocator := context.allocator,
) {
	header1_len :=
		len(Month_Names[int(month) - 1]) + 1 + digit_count_uint64(abs_to_uint64(i64(year)))
	if year < 0 {
		header1_len += 1 // for minus sign
	}

	header2 := "Su Mo Tu We Th Fr Sa"

	// Print space to center header 1.
	pad := strings.repeat(" ", (len(header2) - header1_len) / 2, allocator)
	defer delete(pad, allocator)
	fmt.wprint(w, pad)

	// Print header 1.
	fmt.wprintf(w, "%s %d\n", Month_Names[int(month) - 1], year)

	// Print header 2.
	fmt.wprintln(w, header2)

	// Compute calendar properties.
	start_day := month_start_weekday(month, year)
	days := days_in_month(month, year)

	// Print space to skip previous month's weekdays.
	pad2 := strings.repeat(" ", start_day * 3, allocator)
	defer delete(pad2, allocator)
	fmt.wprint(w, pad2)

	// Print the calendar.
	col := start_day
	for day in 1 ..= days {
		fmt.wprintf(w, "%2d ", day)
		col += 1
		if col % 7 == 0 {
			fmt.wprintln(w)
		}
	}
	if col % 7 != 0 {
		fmt.wprintln(w)
	}
}
