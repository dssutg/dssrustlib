package i18n

import "core:fmt"

// RussianDateLocale is the Russian localization of relative date phrases.
RussianDateLocale := RelDateLocale {
	days_ago = proc(days: i64, allocator := context.allocator) -> string {
		switch plural_idx_by_lang(.Russian, days) {
		case 0:
			return fmt.aprintf("{} день назад", days, allocator = allocator)
		case 1:
			return fmt.aprintf("{} дня назад", days, allocator = allocator)
		case:
			return fmt.aprintf("{} дней назад", days, allocator = allocator)
		}
	},
	yesterday = proc() -> string {
		return "вчера"
	},
	hours_ago = proc(hours: i64, allocator := context.allocator) -> string {
		switch plural_idx_by_lang(.Russian, hours) {
		case 0:
			return fmt.aprintf("{} час назад", hours, allocator = allocator)
		case 1:
			return fmt.aprintf("{} часа назад", hours, allocator = allocator)
		case:
			return fmt.aprintf("{} часов назад", hours, allocator = allocator)
		}
	},
	one_hour_ago = proc() -> string {
		return "час назад"
	},
	minutes_ago = proc(minutes: i64, allocator := context.allocator) -> string {
		switch plural_idx_by_lang(.Russian, minutes) {
		case 0:
			return fmt.aprintf("{} минута назад", minutes, allocator = allocator)
		case 1:
			return fmt.aprintf("{} минуты назад", minutes, allocator = allocator)
		case:
			return fmt.aprintf("{} минут назад", minutes, allocator = allocator)
		}
	},
	one_minute_ago = proc() -> string {
		return "одну минуту назад"
	},
	seconds_ago = proc(seconds: i64, allocator := context.allocator) -> string {
		switch plural_idx_by_lang(.Russian, seconds) {
		case 0:
			return fmt.aprintf("{} секунда назад", seconds, allocator = allocator)
		case 1:
			return fmt.aprintf("{} секунды назад", seconds, allocator = allocator)
		case:
			return fmt.aprintf("{} секунд назад", seconds, allocator = allocator)
		}
	},
	just_then = proc() -> string {
		return "только что"
	},
	in_seconds = proc(seconds: i64, allocator := context.allocator) -> string {
		switch plural_idx_by_lang(.Russian, seconds) {
		case 0:
			return fmt.aprintf("через {} секунду", seconds, allocator = allocator)
		case 1:
			return fmt.aprintf("через {} секунды", seconds, allocator = allocator)
		case:
			return fmt.aprintf("через {} секунд", seconds, allocator = allocator)
		}
	},
	in_one_minute = proc() -> string {
		return "через минуту"
	},
	in_minutes = proc(minutes: i64, allocator := context.allocator) -> string {
		switch plural_idx_by_lang(.Russian, minutes) {
		case 0:
			return fmt.aprintf("через {} минуту", minutes, allocator = allocator)
		case 1:
			return fmt.aprintf("через {} минуты", minutes, allocator = allocator)
		case:
			return fmt.aprintf("через {} минут", minutes, allocator = allocator)
		}
	},
	in_one_hour = proc() -> string {
		return "через час"
	},
	in_hours = proc(hours: i64, allocator := context.allocator) -> string {
		switch plural_idx_by_lang(.Russian, hours) {
		case 0:
			return fmt.aprintf("через {} час", hours, allocator = allocator)
		case 1:
			return fmt.aprintf("через {} часа", hours, allocator = allocator)
		case:
			return fmt.aprintf("через {} часов", hours, allocator = allocator)
		}
	},
	tomorrow = proc() -> string {
		return "завтра"
	},
	in_days = proc(days: i64, allocator := context.allocator) -> string {
		switch plural_idx_by_lang(.Russian, days) {
		case 0:
			return fmt.aprintf("через {} день", days, allocator = allocator)
		case 1:
			return fmt.aprintf("через {} дня", days, allocator = allocator)
		case:
			return fmt.aprintf("через {} дней", days, allocator = allocator)
		}
	},
}

// plural_idx_russian returns the plural form index for Russian:
// 0 for one, 1 for few, 2 for many.
plural_idx_russian :: proc(count: i64) -> int {
	switch {
	case count % 10 == 1 && count % 100 != 11:
		return 0 // 1 apple
	case count % 10 >= 2 && count % 10 <= 4 && (count % 100 < 10 || count % 100 >= 20):
		return 1 // 2 apples
	case:
		return 2 // 0 apples
	}
}
