// Tests for `core:time/timezone`.

use std::path::Path;

use crate::datetime::{
    components_to_datetime, DateTime, TZ_Date_Kind, TZ_RRule, TZ_Region, TZ_Transition_Date,
};
use crate::time;
use crate::timezone::*;

fn asset_path(name: &str) -> String {
    let mut path = String::with_capacity(128);
    path.push_str(env!("CARGO_MANIFEST_DIR"));
    path.push_str("/testdata/TZif/");
    path.push_str(name);
    return path;
}

fn load_asset_region(name: &str) -> TZ_Region {
    let path = asset_path(name);
    let loaded = region_load_from_file(&path, name);
    assert!(loaded.1, "Failed to load asset region {}", name);
    match loaded.0 {
        Some(region) => return region,
        None => panic!("Expected a non-UTC asset region {}", name),
    }
}

fn make_dt(
    year: i64,
    month: i64,
    day: i64,
    hour: i64,
    minute: i64,
    second: i64,
    nano: i64,
) -> DateTime {
    let res = components_to_datetime(year, month, day, hour, minute, second, nano);
    match res {
        Ok(value) => return value,
        Err(_) => panic!("components_to_datetime failed in test"),
    }
}

fn datetime_eq(dt1: &DateTime, dt2: &DateTime) -> bool {
    return dt1.year == dt2.year
        && dt1.month == dt2.month
        && dt1.day == dt2.day
        && dt1.hour == dt2.hour
        && dt1.minute == dt2.minute
        && dt1.second == dt2.second
        && dt1.nano == dt2.nano;
}

fn rrule_eq(r1: &TZ_RRule, r2: &TZ_RRule) -> bool {
    if r1.has_dst != r2.has_dst {
        return false;
    }
    if r1.std_name != r2.std_name {
        return false;
    }
    if r1.std_offset != r2.std_offset {
        return false;
    }
    if r1.std_date != r2.std_date {
        return false;
    }
    if r1.dst_name != r2.dst_name {
        return false;
    }
    if r1.dst_offset != r2.dst_offset {
        return false;
    }
    if r1.dst_date != r2.dst_date {
        return false;
    }
    return true;
}

#[test]
fn test_convert_timezone_fractional_timestamp() {
    let utc_now = time::unix(1_750_697_120, 478_850_200);
    let utc_res = time::time_to_datetime(utc_now);
    assert!(utc_res.1, "utc conversion");
    let utc_date_time = utc_res.0;

    let van_tz = load_asset_region("America/Vancouver");
    let van_res = datetime_to_tz(&utc_date_time, Some(&van_tz));
    assert!(van_res.1, "convert to Vancouver");
    let van_date_time = van_res.0;

    let returned_res = datetime_to_utc(&van_date_time);
    assert!(returned_res.1, "convert back to UTC");
    let returned_date_time = returned_res.0;

    let utc_time_res = time::compound_to_time(&utc_date_time);
    let van_time_res = time::compound_to_time(&returned_date_time);
    assert!(utc_time_res.1 && van_time_res.1, "both times valid");
    assert!(
        van_time_res.0 == utc_time_res.0,
        "fractional timestamp roundtrip mismatch"
    );
    return;
}

#[test]
fn test_convert_timezone_normalized_timestamp() {
    let rrule = TZ_RRule {
        has_dst: false,
        std_name: String::new(),
        std_offset: 3600,
        std_date: TZ_Transition_Date::default(),
        dst_name: String::new(),
        dst_offset: 0,
        dst_date: TZ_Transition_Date::default(),
    };
    let zone = TZ_Region {
        name: String::new(),
        records: Vec::new(),
        shortnames: Vec::new(),
        rrule,
    };

    struct Normalized_Case {
        input: DateTime,
        normalized: DateTime,
        utc: DateTime,
    }
    let cases = [
        Normalized_Case {
            input: make_dt(2024, 1, 1, 0, 0, 0, 123_456_789),
            normalized: make_dt(2024, 1, 1, 0, 0, 0, 123_456_789),
            utc: make_dt(2023, 12, 31, 23, 0, 0, 123_456_789),
        },
        Normalized_Case {
            input: make_dt(2024, 1, 1, 0, 0, 59, 1_000_000_000),
            normalized: make_dt(2024, 1, 1, 0, 1, 0, 0),
            utc: make_dt(2023, 12, 31, 23, 1, 0, 0),
        },
        Normalized_Case {
            input: make_dt(1969, 12, 31, 23, 59, 59, 123_456_789),
            normalized: make_dt(1969, 12, 31, 23, 59, 59, 123_456_789),
            utc: make_dt(1969, 12, 31, 22, 59, 59, 123_456_789),
        },
    ];

    for case in cases {
        let mut input = case.input;

        input.tz = Some(zone.clone());

        let utc_res = datetime_to_utc(&input);
        assert!(utc_res.1, "normalized UTC conversion");
        let utc = utc_res.0;
        assert!(
            datetime_eq(&utc, &case.utc),
            "UTC value mismatch: expected {:?}, got {:?}",
            case.utc,
            utc
        );
        assert!(utc.tz.is_none(), "UTC result has no timezone");

        let local_res = datetime_to_tz(&case.utc, Some(&zone));
        assert!(local_res.1, "normalized local conversion");
        let local = local_res.0;
        assert!(
            datetime_eq(&local, &case.normalized),
            "local value mismatch: expected {:?}, got {:?}",
            case.normalized,
            local
        );
        assert!(
            local.tz == Some(zone.clone()),
            "local result carries the target timezone"
        );
    }
    return;
}

fn shuffle_tz(start_dt: &DateTime, test_tz: Option<&TZ_Region>) -> (DateTime, bool) {
    let tz_res = datetime_to_tz(start_dt, test_tz);
    if !tz_res.1 {
        return (DateTime::default(), false);
    }
    return datetime_to_utc(&tz_res.0);
}

#[test]
fn test_convert_timezone_roundtrip() {
    let dst_dt = make_dt(2024, 10, 4, 23, 47, 0, 123_456_789);
    let std_dt = make_dt(2024, 11, 4, 23, 47, 0, 987_654_321);

    let local_res = region_load("local");
    assert!(local_res.1, "Failed to load local timezone");
    let local_tz = local_res.0;

    let edm_tz = load_asset_region("America/Edmonton");

    let dst_local = shuffle_tz(&dst_dt, local_tz.as_ref());
    assert!(
        dst_local.1 && datetime_eq(&dst_dt, &dst_local.0),
        "Failed to convert to/from local dst timezone"
    );
    let std_local = shuffle_tz(&std_dt, local_tz.as_ref());
    assert!(
        std_local.1 && datetime_eq(&std_dt, &std_local.0),
        "Failed to convert to/from local std timezone"
    );
    let dst_edm = shuffle_tz(&dst_dt, Some(&edm_tz));
    assert!(
        dst_edm.1 && datetime_eq(&dst_dt, &dst_edm.0),
        "Failed to convert to/from Edmonton dst timezone"
    );
    let std_edm = shuffle_tz(&std_dt, Some(&edm_tz));
    assert!(
        std_edm.1 && datetime_eq(&std_dt, &std_edm.0),
        "Failed to convert to/from Edmonton std timezone"
    );
    return;
}

#[test]
fn test_check_timezone_metadata() {
    let dst_dt = make_dt(2024, 10, 4, 23, 47, 0, 0);
    let std_dt = make_dt(2024, 11, 4, 23, 47, 0, 0);

    let pac_tz = load_asset_region("America/Los_Angeles");

    let pac_dst_res = datetime_to_tz(&dst_dt, Some(&pac_tz));
    assert!(pac_dst_res.1, "convert LA DST");
    let pac_dst_dt = pac_dst_res.0;
    let pac_std_res = datetime_to_tz(&std_dt, Some(&pac_tz));
    assert!(pac_std_res.1, "convert LA standard time");
    let pac_std_dt = pac_std_res.0;

    assert!(
        shortname_unsafe(&pac_dst_dt) == "PDT",
        "Invalid timezone shortname"
    );
    assert!(
        shortname_unsafe(&pac_std_dt) == "PST",
        "Invalid timezone shortname"
    );
    assert!(
        !dst_unsafe(&pac_std_dt),
        "Expected daylight savings == false, got true"
    );
    assert!(
        dst_unsafe(&pac_dst_dt),
        "Expected daylight savings == true, got false"
    );

    let dst_name = shortname(&pac_dst_dt);
    assert!(dst_name.1, "Invalid datetime");
    assert!(dst_name.0 == "PDT", "Invalid timezone shortname");

    let std_name = shortname(&pac_std_dt);
    assert!(std_name.1, "Invalid datetime");
    assert!(std_name.0 == "PST", "Invalid timezone shortname");

    let dst_is_dst = dst(&pac_dst_dt);
    assert!(dst_is_dst.1, "Invalid datetime");
    assert!(dst_is_dst.0, "Expected daylight savings == true, got false");

    let std_is_dst = dst(&pac_std_dt);
    assert!(std_is_dst.1, "Invalid datetime");
    assert!(
        !std_is_dst.0,
        "Expected daylight savings == false, got true"
    );
    return;
}

#[test]
fn test_check_timezone_posix_tz() {
    let correct_simple_rrule = TZ_RRule {
        has_dst: false,
        std_name: "UTC".to_string(),
        std_offset: -(5 * 60 * 60),
        std_date: TZ_Transition_Date {
            r#type: TZ_Date_Kind::Leap,
            month: 0,
            week: 0,
            day: 0,
            time: 2 * 60 * 60,
        },
        dst_name: String::new(),
        dst_offset: 0,
        dst_date: TZ_Transition_Date::default(),
    };
    let simple_res = parse_posix_tz("UTC+5");
    assert!(simple_res.1, "Failed to parse posix tz");
    assert!(
        rrule_eq(&simple_res.0, &correct_simple_rrule),
        "POSIX TZ parsed incorrectly"
    );

    let correct_est_rrule = TZ_RRule {
        has_dst: true,
        std_name: "EST".to_string(),
        std_offset: -(5 * 60 * 60),
        std_date: TZ_Transition_Date {
            r#type: TZ_Date_Kind::Month_Week_Day,
            month: 3,
            week: 2,
            day: 0,
            time: 2 * 60 * 60,
        },
        dst_name: "EDT".to_string(),
        dst_offset: -(4 * 60 * 60),
        dst_date: TZ_Transition_Date {
            r#type: TZ_Date_Kind::Month_Week_Day,
            month: 11,
            week: 1,
            day: 0,
            time: 2 * 60 * 60,
        },
    };
    let est_res = parse_posix_tz("EST+5EDT,M3.2.0/2,M11.1.0/2");
    assert!(est_res.1, "Failed to parse posix tz");
    assert!(
        rrule_eq(&est_res.0, &correct_est_rrule),
        "POSIX TZ parsed incorrectly"
    );

    let correct_ist_rrule = TZ_RRule {
        has_dst: true,
        std_name: "IST".to_string(),
        std_offset: 2 * 60 * 60,
        std_date: TZ_Transition_Date {
            r#type: TZ_Date_Kind::Month_Week_Day,
            month: 3,
            week: 4,
            day: 4,
            time: 26 * 60 * 60,
        },
        dst_name: "IDT".to_string(),
        dst_offset: 3 * 60 * 60,
        dst_date: TZ_Transition_Date {
            r#type: TZ_Date_Kind::Month_Week_Day,
            month: 10,
            week: 5,
            day: 0,
            time: 2 * 60 * 60,
        },
    };
    let ist_res = parse_posix_tz("IST-2IDT,M3.4.4/26,M10.5.0");
    assert!(ist_res.1, "Failed to parse posix tz");
    assert!(
        rrule_eq(&ist_res.0, &correct_ist_rrule),
        "POSIX TZ parsed incorrectly"
    );

    let correct_warst_rrule = TZ_RRule {
        has_dst: true,
        std_name: "WART".to_string(),
        std_offset: -(4 * 60 * 60),
        std_date: TZ_Transition_Date {
            r#type: TZ_Date_Kind::No_Leap,
            month: 0,
            week: 0,
            day: 1,
            time: 0,
        },
        dst_name: "WARST".to_string(),
        dst_offset: -(3 * 60 * 60),
        dst_date: TZ_Transition_Date {
            r#type: TZ_Date_Kind::No_Leap,
            month: 0,
            week: 0,
            day: 365,
            time: 25 * 60 * 60,
        },
    };
    let warst_res = parse_posix_tz("WART4WARST,J1/0,J365/25");
    assert!(warst_res.1, "Failed to parse posix tz");
    assert!(
        rrule_eq(&warst_res.0, &correct_warst_rrule),
        "POSIX TZ parsed incorrectly"
    );

    let correct_wgt_rrule = TZ_RRule {
        has_dst: true,
        std_name: "WGT".to_string(),
        std_offset: -(3 * 60 * 60),
        std_date: TZ_Transition_Date {
            r#type: TZ_Date_Kind::Month_Week_Day,
            month: 3,
            week: 5,
            day: 0,
            time: -2 * 60 * 60,
        },
        dst_name: "WGST".to_string(),
        dst_offset: -(2 * 60 * 60),
        dst_date: TZ_Transition_Date {
            r#type: TZ_Date_Kind::Month_Week_Day,
            month: 10,
            week: 5,
            day: 0,
            time: -(60 * 60),
        },
    };
    let wgt_res = parse_posix_tz("WGT3WGST,M3.5.0/-2,M10.5.0/-1");
    assert!(wgt_res.1, "Failed to parse posix tz");
    assert!(
        rrule_eq(&wgt_res.0, &correct_wgt_rrule),
        "POSIX TZ parsed incorrectly"
    );

    let invalid = parse_posix_tz("X");
    assert!(!invalid.1, "too-short POSIX TZ rejected");
    let invalid2 = parse_posix_tz("EST+5EDT,M3.2");
    assert!(!invalid2.1, "malformed rules rejected");

    let m_rule = parse_posix_rrule("M3.2.0/2,M11.1.0/2");
    assert!(m_rule.2, "M rule parses");
    assert!(
        m_rule.0.r#type == TZ_Date_Kind::Month_Week_Day
            && m_rule.0.month == 3
            && m_rule.0.week == 2
            && m_rule.0.day == 0
            && m_rule.0.time == 2 * 60 * 60
            && m_rule.1 == 9,
        "M3.2.0/2 fields and consumed length"
    );
    let j_rule = parse_posix_rrule("J365/25");
    assert!(j_rule.2, "J rule parses");
    assert!(
        j_rule.0.r#type == TZ_Date_Kind::No_Leap
            && j_rule.0.day == 365
            && j_rule.0.time == 25 * 60 * 60
            && j_rule.1 == 7,
        "J365/25 fields and consumed length"
    );
    return;
}

#[test]
fn test_check_timezone_edgecases() {
    let utc_dt = make_dt(2024, 10, 4, 0, 47, 0, 0);

    let tok_tz = load_asset_region("Asia/Tokyo");
    let tok_res = datetime_to_tz(&utc_dt, Some(&tok_tz));
    assert!(tok_res.1, "convert Tokyo");
    let expected_tok_dt = make_dt(2024, 10, 4, 9, 47, 0, 0);
    assert!(
        datetime_eq(&tok_res.0, &expected_tok_dt),
        "Failed to convert to Tokyo time"
    );

    let tog_tz = load_asset_region("Pacific/Tongatapu");
    let tog_res = datetime_to_tz(&utc_dt, Some(&tog_tz));
    assert!(tog_res.1, "convert Tongatapu");
    let expected_tog_dt = make_dt(2024, 10, 4, 13, 47, 0, 0);
    assert!(
        datetime_eq(&tog_res.0, &expected_tog_dt),
        "Failed to convert to Tongatapu time"
    );
    return;
}

#[test]
fn test_parse_tzif_from_buffer_and_files() {
    let path = asset_path("America/Vancouver");
    let data_res = std::fs::read(&path);
    assert!(
        data_res.is_ok(),
        "bundled Vancouver TZif should be readable"
    );
    let data = match data_res {
        Ok(value) => value,
        Err(err) => panic!("bundled Vancouver TZif should be readable: {}", err),
    };

    let parsed = region_load_from_buffer(&data, "America/Vancouver");
    assert!(parsed.1, "TZif buffer should parse");
    let region = match parsed.0 {
        Some(value) => value,
        None => panic!("Vancouver should not be UTC"),
    };
    assert!(region.name == "America/Vancouver", "region name");
    assert!(!region.records.is_empty(), "region has transition records");
    assert!(
        !region.rrule.has_dst
            && region.rrule.std_name == "MST"
            && region.rrule.std_offset == -7 * 60 * 60,
        "Vancouver fixture footer is MST7"
    );
    let mut has_pst = false;
    let mut has_pdt = false;
    for name in &region.shortnames {
        if name == "PST" {
            has_pst = true;
        }
        if name == "PDT" {
            has_pdt = true;
        }
    }
    assert!(has_pst && has_pdt, "shortnames include PST and PDT");

    let tokyo_path = asset_path("Asia/Tokyo");
    let tokyo_loaded = region_load_from_file(&tokyo_path, "Asia/Tokyo");
    assert!(tokyo_loaded.1, "Tokyo TZif should load");
    match tokyo_loaded.0 {
        Some(tokyo) => {
            assert!(!tokyo.rrule.has_dst, "Tokyo has no DST");
            assert!(tokyo.rrule.std_offset == 9 * 60 * 60, "Tokyo offset JST-9");
            assert!(tokyo.rrule.std_name == "JST", "Tokyo name JST");
        }
        None => {
            panic!("Tokyo should not be UTC");
        }
    }

    let malformed = parse_tzif(&data[..100], "America/Vancouver");
    assert!(!malformed.1, "truncated TZif buffer rejected");
    assert!(
        !parse_tzif(b"not a tzif file", "bad").1,
        "non-TZif data rejected"
    );
    return;
}

#[test]
fn test_tzif_rrule_dst_conversion() {
    let rule_res = parse_posix_tz("EST+5EDT,M3.2.0/2,M11.1.0/2");
    assert!(rule_res.1, "parse EST/EDT rule");
    let zone = TZ_Region {
        name: "EST5EDT".to_string(),
        records: Vec::new(),
        shortnames: Vec::new(),
        rrule: rule_res.0,
    };

    let summer_utc = make_dt(2024, 7, 1, 12, 0, 0, 0);
    let summer_res = datetime_to_tz(&summer_utc, Some(&zone));
    assert!(summer_res.1, "summer conversion");
    let summer_local = summer_res.0;
    assert!(
        summer_local.year == 2024
            && summer_local.month == 7
            && summer_local.day == 1
            && summer_local.hour == 8
            && summer_local.minute == 0
            && summer_local.second == 0,
        "summer local time should be UTC-4"
    );
    assert!(shortname_unsafe(&summer_local) == "EDT", "summer shortname");
    assert!(dst_unsafe(&summer_local), "summer DST is true");

    let winter_utc = make_dt(2024, 1, 1, 12, 0, 0, 0);
    let winter_res = datetime_to_tz(&winter_utc, Some(&zone));
    assert!(winter_res.1, "winter conversion");
    let winter_local = winter_res.0;
    assert!(
        winter_local.year == 2024
            && winter_local.month == 1
            && winter_local.day == 1
            && winter_local.hour == 7
            && winter_local.minute == 0
            && winter_local.second == 0,
        "winter local time should be UTC-5"
    );
    assert!(shortname_unsafe(&winter_local) == "EST", "winter shortname");
    assert!(!dst_unsafe(&winter_local), "winter DST is false");

    // DST transitions from explicit TZif records: Los Angeles places the spring-forward jump at 10:00 UTC on March 10, 2024.
    let la_tz = load_asset_region("America/Los_Angeles");
    let before_utc = make_dt(2024, 3, 10, 9, 59, 59, 0);
    let before_res = datetime_to_tz(&before_utc, Some(&la_tz));
    assert!(before_res.1, "before DST transition");
    assert!(
        before_res.0.year == 2024
            && before_res.0.month == 3
            && before_res.0.day == 10
            && before_res.0.hour == 1
            && before_res.0.minute == 59
            && before_res.0.second == 59,
        "one second before spring-forward is 01:59:59 PST"
    );
    assert!(shortname_unsafe(&before_res.0) == "PST", "before shortname");

    let at_utc = make_dt(2024, 3, 10, 10, 0, 1, 0);
    let at_res = datetime_to_tz(&at_utc, Some(&la_tz));
    assert!(at_res.1, "at DST transition");
    assert!(
        at_res.0.year == 2024
            && at_res.0.month == 3
            && at_res.0.day == 10
            && at_res.0.hour == 3
            && at_res.0.minute == 0
            && at_res.0.second == 1,
        "after spring-forward local clock jumps to 03:00:01 PDT"
    );
    return;
}

#[test]
fn test_datetime_to_str_and_system_loaders() {
    let utc_dt = make_dt(2024, 11, 4, 23, 47, 0, 0);
    assert!(
        datetime_to_str(&utc_dt) == "11-04-2024 @ 23:47:00 UTC",
        "UTC datetime_to_str"
    );

    let pac_tz = load_asset_region("America/Los_Angeles");
    let local_res = datetime_to_tz(&make_dt(2024, 10, 4, 23, 47, 0, 0), Some(&pac_tz));
    assert!(local_res.1, "LA conversion");
    assert!(
        datetime_to_str(&local_res.0) == "10-04-2024 @ 04:47:00 PM PDT",
        "timezone datetime_to_str"
    );

    let utc_load = region_load("UTC");
    assert!(
        utc_load.1 && utc_load.0.is_none(),
        "UTC loads as (None, true)"
    );

    if Path::new("/usr/share/zoneinfo/America/Vancouver").exists() {
        let sys_res = region_load("America/Vancouver");
        assert!(sys_res.1, "system zoneinfo Vancouver should load");
        match sys_res.0 {
            Some(region) => {
                assert!(region.name == "America/Vancouver", "system region name");
                assert!(!region.records.is_empty(), "system region records");
            }
            None => {
                panic!("system Vancouver should not be UTC");
            }
        }
    }

    let missing = region_load("Not/A_Real_Zone");
    assert!(!missing.1, "missing region fails");
    return;
}
