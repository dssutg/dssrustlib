use crate::datetime::*;

#[test]
fn test_ordinal_date_roundtrip() {
    assert!(
        unsafe_ordinal_to_date(unsafe_date_to_ordinal(MIN_DATE)) == MIN_DATE,
        "Roundtripping MIN_DATE failed."
    );
    assert!(
        unsafe_date_to_ordinal(unsafe_ordinal_to_date(MIN_ORD)) == MIN_ORD,
        "Roundtripping MIN_ORD failed."
    );
    assert!(
        unsafe_ordinal_to_date(unsafe_date_to_ordinal(MAX_DATE)) == MAX_DATE,
        "Roundtripping MAX_DATE failed."
    );
    assert!(
        unsafe_date_to_ordinal(unsafe_ordinal_to_date(MAX_ORD)) == MAX_ORD,
        "Roundtripping MAX_ORD failed."
    );
    return;
}

#[test]
fn test_leap_years() {
    assert!(is_leap_year(2000), "2000 is a leap year");
    assert!(is_leap_year(2024), "2024 is a leap year");
    assert!(!is_leap_year(1900), "1900 is not a leap year");
    assert!(!is_leap_year(2023), "2023 is not a leap year");
    return;
}

#[test]
fn test_validation() {
    assert!(
        validate_year_month_day(2024, 2, 29) == Error::None,
        "2024-02-29 is valid"
    );
    assert!(
        validate_year_month_day(2023, 2, 29) == Error::Invalid_Day,
        "2023-02-29 is invalid"
    );
    assert!(
        validate_year_month_day(2024, 0, 1) == Error::Invalid_Month,
        "month 0 is invalid"
    );
    assert!(
        validate_year_month_day(2024, 13, 1) == Error::Invalid_Month,
        "month 13 is invalid"
    );
    assert!(
        validate_year_month_day(MIN_DATE.year - 1, 1, 1) == Error::Invalid_Year,
        "below MIN_DATE year is invalid"
    );
    assert!(
        validate_year_month_day(MAX_DATE.year + 1, 1, 1) == Error::Invalid_Year,
        "above MAX_DATE year is invalid"
    );
    assert!(
        validate_hour_minute_second(24, 0, 0, 0) == Error::Invalid_Hour,
        "hour 24 is invalid"
    );
    assert!(
        validate_hour_minute_second(0, 60, 0, 0) == Error::Invalid_Minute,
        "minute 60 is invalid"
    );
    assert!(
        validate_hour_minute_second(0, 0, 60, 0) == Error::Invalid_Second,
        "second 60 is invalid"
    );
    assert!(
        validate_hour_minute_second(0, 0, 0, -1) == Error::Invalid_Nano,
        "negative nano is invalid"
    );
    assert!(
        validate_hour_minute_second(0, 0, 0, 1_000_000_000) == Error::None,
        "1e9 nanos is accepted by the original validation"
    );
    assert!(
        validate_hour_minute_second(0, 0, 0, 1_000_000_001) == Error::Invalid_Nano,
        "above 1e9 nanos is invalid"
    );
    assert!(validate_ordinal(MIN_ORD) == Error::None, "MIN_ORD is valid");
    assert!(
        validate_ordinal(MIN_ORD - 1) == Error::Invalid_Ordinal,
        "below MIN_ORD is invalid"
    );
    assert!(validate_ordinal(MAX_ORD) == Error::None, "MAX_ORD is valid");
    assert!(
        validate_ordinal(MAX_ORD + 1) == Error::Invalid_Ordinal,
        "above MAX_ORD is invalid"
    );
    return;
}

#[test]
fn test_component_conversions() {
    let date_res = components_to_date(2024, 2, 29);
    let date = match date_res {
        Ok(value) => value,
        Err(err) => panic!("components_to_date should succeed: {:?}", err),
    };
    assert!(
        date == Date {
            year: 2024,
            month: 2,
            day: 29,
        },
        "unexpected date"
    );

    let err = components_to_date(2024, 2, 30);
    assert!(
        err == Err(Error::Invalid_Day),
        "components_to_date should reject Feb 30"
    );

    let clock_res = components_to_time(23, 59, 59, 999_999_999);
    let clock = match clock_res {
        Ok(value) => value,
        Err(err2) => panic!("components_to_time should succeed: {:?}", err2),
    };
    assert!(
        clock
            == Clock {
                hour: 23,
                minute: 59,
                second: 59,
                nano: 999_999_999,
            },
        "unexpected clock"
    );

    let dt_res = components_to_datetime(2024, 2, 29, 12, 34, 56, 789);
    let dt = match dt_res {
        Ok(value) => value,
        Err(err3) => panic!("components_to_datetime should succeed: {:?}", err3),
    };
    assert!(dt.year == 2024, "year");
    assert!(dt.month == 2, "month");
    assert!(dt.day == 29, "day");
    assert!(dt.hour == 12, "hour");
    assert!(dt.minute == 34, "minute");
    assert!(dt.second == 56, "second");
    assert!(dt.nano == 789, "nano");
    assert!(dt.tz.is_none(), "no timezone");
    assert!(
        validate_datetime(&dt) == Error::None,
        "datetime should validate"
    );

    let ordinal_res = components_to_ordinal(1970, 1, 1);
    let ordinal = match ordinal_res {
        Ok(value) => value,
        Err(err4) => panic!("epoch ordinal failed: {:?}", err4),
    };
    let epoch = unsafe_ordinal_to_date(ordinal);
    assert!(
        epoch
            == Date {
                year: 1970,
                month: 1,
                day: 1,
            },
        "epoch ordinal should roundtrip"
    );
    let epoch_dt_res = ordinal_to_datetime(ordinal);
    let epoch_dt = match epoch_dt_res {
        Ok(value) => value,
        Err(err5) => panic!("ordinal_to_datetime failed: {:?}", err5),
    };
    assert!(
        epoch_dt.year == 1970 && epoch_dt.month == 1 && epoch_dt.day == 1,
        "date"
    );
    assert!(
        epoch_dt.hour == 0 && epoch_dt.minute == 0 && epoch_dt.second == 0 && epoch_dt.nano == 0,
        "midnight"
    );
    return;
}

#[test]
fn test_day_and_year_helpers() {
    let feb29_2024 = Date {
        year: 2024,
        month: 2,
        day: 29,
    };
    let day_num_res = day_number(feb29_2024);
    assert!(day_num_res == Ok(60), "Feb 29 2024 is day 60");

    let remaining_res = days_remaining(feb29_2024);
    assert!(
        remaining_res == Ok(-306),
        "days remaining after Feb 29 2024"
    );

    let jan1_res = day_number(Date {
        year: 2024,
        month: 1,
        day: 1,
    });
    assert!(jan1_res == Ok(1), "Jan 1 is day 1");

    let dec31_res = day_number(Date {
        year: 2024,
        month: 12,
        day: 31,
    });
    assert!(dec31_res == Ok(366), "Dec 31 2024 is day 366");

    let end_res = days_remaining(Date {
        year: 2023,
        month: 12,
        day: 31,
    });
    assert!(end_res == Ok(0), "Dec 31 has zero days remaining");

    assert!(
        last_day_of_month(2024, 2) == Ok(29),
        "leap February has 29 days"
    );
    assert!(
        last_day_of_month(2023, 2) == Ok(28),
        "non-leap February has 28 days"
    );
    assert!(last_day_of_month(2024, 4) == Ok(30), "April has 30 days");
    assert!(
        last_day_of_month(2024, 13) == Err(Error::Invalid_Month),
        "month 13 rejected"
    );

    assert!(
        new_year(2024)
            == Ok(Date {
                year: 2024,
                month: 1,
                day: 1,
            }),
        "new_year"
    );
    assert!(
        year_end(2024)
            == Ok(Date {
                year: 2024,
                month: 12,
                day: 31,
            }),
        "year_end"
    );

    let leap_year = year_range(2024);
    assert!(leap_year.len() == 366, "leap year has 366 dates");
    assert!(
        leap_year[0]
            == Date {
                year: 2024,
                month: 1,
                day: 1,
            },
        "first date of 2024"
    );
    assert!(
        leap_year[59]
            == Date {
                year: 2024,
                month: 2,
                day: 29,
            },
        "Feb 29 is index 59"
    );
    assert!(
        leap_year[365]
            == Date {
                year: 2024,
                month: 12,
                day: 31,
            },
        "last date of 2024"
    );

    let normal_year = year_range(2023);
    assert!(normal_year.len() == 365, "non-leap year has 365 dates");
    assert!(
        normal_year[59]
            == Date {
                year: 2023,
                month: 3,
                day: 1,
            },
        "Mar 1 is index 59 in a non-leap year"
    );
    return;
}

#[test]
fn test_arithmetic() {
    let feb28_2024 = Date {
        year: 2024,
        month: 2,
        day: 28,
    };
    assert!(
        add_days_to_date(feb28_2024, 1)
            == Ok(Date {
                year: 2024,
                month: 2,
                day: 29,
            }),
        "add one day to Feb 28 2024"
    );
    assert!(
        add_days_to_date(feb28_2024, 2)
            == Ok(Date {
                year: 2024,
                month: 3,
                day: 1,
            }),
        "add two days across leap day"
    );

    let feb28_2023 = Date {
        year: 2023,
        month: 2,
        day: 28,
    };
    assert!(
        add_days_to_date(feb28_2023, 1)
            == Ok(Date {
                year: 2023,
                month: 3,
                day: 1,
            }),
        "add one day across non-leap February"
    );

    assert!(
        add_delta_to_date(
            feb28_2024,
            Delta {
                days: 1,
                seconds: 86399,
                nanos: 999_999_999,
            }
        ) == Ok(Date {
            year: 2024,
            month: 2,
            day: 29,
        }),
        "delta seconds/nanos are ignored for dates"
    );

    let jan1 = Date {
        year: 2024,
        month: 1,
        day: 1,
    };
    let dec31_prev = Date {
        year: 2023,
        month: 12,
        day: 31,
    };
    assert!(
        subtract_dates(jan1, dec31_prev)
            == Ok(Delta {
                days: 1,
                seconds: 0,
                nanos: 0,
            }),
        "subtract_dates across year boundary"
    );

    let d1_res = components_to_datetime(2024, 1, 2, 1, 0, 0, 500);
    let d2_res = components_to_datetime(2024, 1, 1, 23, 59, 59, 0);
    let d1 = match d1_res {
        Ok(value) => value,
        Err(err6) => panic!("fixture d1 failed: {:?}", err6),
    };
    let d2 = match d2_res {
        Ok(value) => value,
        Err(err7) => panic!("fixture d2 failed: {:?}", err7),
    };
    let delta_res = subtract_datetimes(&d1, &d2);
    assert!(
        delta_res
            == Ok(Delta {
                days: 1,
                seconds: -82799,
                nanos: 500,
            }),
        "subtract_datetimes raw fields"
    );

    let normalized = normalize_delta(Delta {
        days: 0,
        seconds: 0,
        nanos: -1,
    });
    assert!(
        normalized
            == Ok(Delta {
                days: -1,
                seconds: 86_399,
                nanos: 999_999_999,
            }),
        "negative nanos floor-normalize"
    );

    let normalized2 = normalize_delta(Delta {
        days: 0,
        seconds: 90_000,
        nanos: 1_500_000_000,
    });
    assert!(
        normalized2
            == Ok(Delta {
                days: 1,
                seconds: 3601,
                nanos: 500_000_000,
            }),
        "carry seconds into days"
    );

    let sub_delta = subtract_deltas(
        Delta {
            days: 0,
            seconds: 0,
            nanos: 0,
        },
        Delta {
            days: 0,
            seconds: 0,
            nanos: 1,
        },
    );
    assert!(
        sub_delta
            == Ok(Delta {
                days: -1,
                seconds: 86_399,
                nanos: 999_999_999,
            }),
        "subtract_deltas normalizes"
    );

    let base_res = components_to_datetime(2024, 1, 1, 0, 0, 0, 0);
    let base = match base_res {
        Ok(value) => value,
        Err(err8) => panic!("base datetime failed: {:?}", err8),
    };
    let plus = add_delta_to_datetime(
        &base,
        Delta {
            days: 0,
            seconds: 0,
            nanos: 1_500_000_000,
        },
    );
    let plus_dt = match plus {
        Ok(value) => value,
        Err(err9) => panic!("add_delta_to_datetime failed: {:?}", err9),
    };
    assert!(
        plus_dt.year == 2024
            && plus_dt.month == 1
            && plus_dt.day == 1
            && plus_dt.hour == 0
            && plus_dt.minute == 0
            && plus_dt.second == 1
            && plus_dt.nano == 500_000_000,
        "delta nanos normalize into seconds"
    );

    let minus = add_delta_to_datetime(
        &base,
        Delta {
            days: 0,
            seconds: -1,
            nanos: 0,
        },
    );
    let minus_dt = match minus {
        Ok(value) => value,
        Err(err10) => panic!("add_delta_to_datetime negative failed: {:?}", err10),
    };
    assert!(
        minus_dt.year == 2023
            && minus_dt.month == 12
            && minus_dt.day == 31
            && minus_dt.hour == 23
            && minus_dt.minute == 59
            && minus_dt.second == 59
            && minus_dt.nano == 0,
        "negative delta borrows a day"
    );

    let epoch_ord_res = components_to_ordinal(1970, 1, 1);
    let epoch_ord = match epoch_ord_res {
        Ok(value) => value,
        Err(err11) => panic!("epoch ordinal failed: {:?}", err11),
    };
    assert!(
        day_of_week(epoch_ord) == Weekday::Thursday,
        "1970-01-01 was Thursday"
    );
    return;
}
