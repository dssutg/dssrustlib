// RelDateLocale describes the localization of the relative date phrases.
// It is implemented per language as a set of function fields.
#[derive(Clone, Copy)]
pub struct RelDateLocale {
    pub days_ago: fn(days: i64) -> String,
    pub yesterday: fn() -> String,
    pub hours_ago: fn(hours: i64) -> String,
    pub one_hour_ago: fn() -> String,
    pub minutes_ago: fn(minutes: i64) -> String,
    pub one_minute_ago: fn() -> String,
    pub seconds_ago: fn(seconds: i64) -> String,
    pub just_then: fn() -> String,
    pub in_seconds: fn(seconds: i64) -> String,
    pub in_one_minute: fn() -> String,
    pub in_minutes: fn(minutes: i64) -> String,
    pub in_one_hour: fn() -> String,
    pub in_hours: fn(hours: i64) -> String,
    pub tomorrow: fn() -> String,
    pub in_days: fn(days: i64) -> String,
}

impl RelDateLocale {
    pub fn days_ago(&self, days: i64) -> String {
        (self.days_ago)(days)
    }
    pub fn yesterday(&self) -> String {
        (self.yesterday)()
    }
    pub fn hours_ago(&self, hours: i64) -> String {
        (self.hours_ago)(hours)
    }
    pub fn one_hour_ago(&self) -> String {
        (self.one_hour_ago)()
    }
    pub fn minutes_ago(&self, minutes: i64) -> String {
        (self.minutes_ago)(minutes)
    }
    pub fn one_minute_ago(&self) -> String {
        (self.one_minute_ago)()
    }
    pub fn seconds_ago(&self, seconds: i64) -> String {
        (self.seconds_ago)(seconds)
    }
    pub fn just_then(&self) -> String {
        (self.just_then)()
    }
    pub fn in_seconds(&self, seconds: i64) -> String {
        (self.in_seconds)(seconds)
    }
    pub fn in_one_minute(&self) -> String {
        (self.in_one_minute)()
    }
    pub fn in_minutes(&self, minutes: i64) -> String {
        (self.in_minutes)(minutes)
    }
    pub fn in_one_hour(&self) -> String {
        (self.in_one_hour)()
    }
    pub fn in_hours(&self, hours: i64) -> String {
        (self.in_hours)(hours)
    }
    pub fn tomorrow(&self) -> String {
        (self.tomorrow)()
    }
    pub fn in_days(&self, days: i64) -> String {
        (self.in_days)(days)
    }
}

pub const Minute_Secs: i64 = 60;
pub const Hour_Secs: i64 = 60 * 60;
pub const Day_Secs: i64 = 60 * 60 * 24;

// Stand-in for the standard-library `Instant`/`SystemTime` pair: a point on
// the timeline as unix seconds + nanoseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Time {
    pub unix_secs: i64,
    pub nsecs: i64,
}

impl Time {
    // `Time::unix`: a point on the timeline from unix components.
    pub fn unix(secs: i64, nsecs: i64) -> Time {
        Time {
            unix_secs: secs,
            nsecs,
        }
    }
}

// time_to_unix reduces a Time to whole unix seconds.
fn time_to_unix(t: Time) -> i64 {
    t.unix_secs
}

// format_rel_date formats a relative date. Relative dates are the ones that
// are relative to today. For example, if today is May 10, then May 9 is
// formatted as simply Yesterday.
pub fn format_rel_date(some_time: Time, now: Time, date_locale: RelDateLocale) -> String {
    let now_unix = time_to_unix(now);
    let some_time_unix = time_to_unix(some_time);

    let delta = now_unix - some_time_unix;

    if delta < 0 {
        let abs_delta = delta.abs();

        if abs_delta < 30 {
            return date_locale.just_then();
        } else if abs_delta < Minute_Secs {
            return date_locale.in_seconds(abs_delta);
        } else if abs_delta < 2 * Minute_Secs {
            return date_locale.in_one_minute();
        } else if abs_delta < Hour_Secs {
            return date_locale.in_minutes(abs_delta / Minute_Secs);
        } else if abs_delta / Hour_Secs == 1 {
            return date_locale.in_one_hour();
        } else if abs_delta < Day_Secs {
            return date_locale.in_hours(abs_delta / Hour_Secs);
        } else if abs_delta < 2 * Day_Secs {
            return date_locale.tomorrow();
        } else {
            return date_locale.in_days(abs_delta / Day_Secs);
        }
    }

    if delta < 30 {
        return date_locale.just_then();
    } else if delta < Minute_Secs {
        return date_locale.seconds_ago(delta);
    } else if delta < 2 * Minute_Secs {
        return date_locale.one_minute_ago();
    } else if delta < Hour_Secs {
        return date_locale.minutes_ago(delta / Minute_Secs);
    } else if delta / Hour_Secs == 1 {
        return date_locale.one_hour_ago();
    } else if delta < Day_Secs {
        return date_locale.hours_ago(delta / Hour_Secs);
    } else if delta < 2 * Day_Secs {
        return date_locale.yesterday();
    } else {
        return date_locale.days_ago(delta / Day_Secs);
    }
}
