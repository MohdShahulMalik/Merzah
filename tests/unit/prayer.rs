use chrono::NaiveTime;
use chrono::{NaiveDate, TimeZone, Utc};
use chrono_tz::America::New_York;
use merzah::models::mosque::PrayerTimes;
use merzah::models::mosque::mosque_timezone;
use merzah::utils::prayer::format_iqamah;
use merzah::utils::prayer::next_jamat;
use merzah::utils::prayer::remaining_hms;
use merzah::utils::prayer::{calculated_starts, next_start};
use rstest::rstest;

fn sample_jamat() -> PrayerTimes {
    let time = |hour: u32, minute: u32| {
        NaiveTime::from_hms_opt(hour, minute, 0)
            .unwrap()
            .to_string()
    };
    PrayerTimes {
        fajr: time(5, 30),
        dhuhr: time(13, 30),
        asr: time(17, 15),
        maghrib: time(19, 42),
        isha: time(21, 15),
        jumuah: time(13, 15),
    }
}

fn at(hour: u32, min: u32) -> NaiveTime {
    NaiveTime::from_hms_opt(hour, min, 0).unwrap()
}

#[rstest]
#[case::mid_morning(at(6, 0), false, "Dhuhr", false)]
#[case::mid_afternoon(at(14, 0), false, "Asr", false)]
#[case::after_isha_wraps_to_tomorrow(at(22, 0), false, "Fajr", true)]
#[case::exact_time_moves_to_next(at(13, 30), false, "Asr", false)]
#[case::friday_replaces_dhuhr(at(12, 0), true, "Jumu'ah", false)]
#[case::friday_afternoon(at(14, 0), true, "Asr", false)]
fn picks_next_jamat(
    #[case] now: NaiveTime,
    #[case] is_friday: bool,
    #[case] expected_name: &'static str,
    #[case] expected_tomorrow: bool,
) {
    let info = next_jamat(&sample_jamat(), now, is_friday);

    assert_eq!(info.name, expected_name);
    assert_eq!(info.is_tomorrow, expected_tomorrow);
}

#[rstest]
#[case::same_day(at(19, 42), at(17, 0), (2, 42, 0))]
#[case::wraps_past_midnight(at(5, 30), at(22, 0), (7, 30, 0))]
#[case::zero_when_equal(at(13, 30), at(13, 30), (0, 0, 0))]
fn counts_down_to_target(
    #[case] target: NaiveTime,
    #[case] now: NaiveTime,
    #[case] expected: (u64, u64, u64),
) {
    assert_eq!(remaining_hms(target, now), expected);
}

#[rstest]
#[case::evening(at(19, 42), "7:42 PM")]
#[case::morning(at(5, 30), "5:30 AM")]
fn formats_iqamah(#[case] time: NaiveTime, #[case] expected: &str) {
    assert_eq!(format_iqamah(time), expected);
}

#[rstest]
#[case(12, 19, -5)]
#[case(6, 19, -4)]
fn calculated_prayers_use_mosque_date_and_zone(
    #[case] month: u32,
    #[case] day: u32,
    #[case] offset: i32,
) {
    let location = (40.6768592, -73.9300952);
    assert_eq!(
        mosque_timezone(location).as_deref(),
        Some("America/New_York")
    );
    let date = NaiveDate::from_ymd_opt(2026, month, day).unwrap();
    let starts = calculated_starts(location, date, New_York).unwrap();
    let morning = Utc.with_ymd_and_hms(2026, month, day, 14, 0, 0).unwrap();
    assert_eq!(next_start(&starts, morning), Some(("Dhuhr", starts[1])));
    assert_eq!(
        starts[1].fixed_offset().offset().local_minus_utc(),
        offset * 3600
    );
    assert!((at(11, 40)..at(13, 20)).contains(&starts[1].time()));
    assert_eq!(
        next_start(&starts, starts[4].to_utc()),
        Some(("Fajr", starts[5]))
    );
    let tomorrow = calculated_starts(location, date.succ_opt().unwrap(), New_York).unwrap();
    assert_eq!(starts[5], tomorrow[0]);
}

#[test]
fn missing_geometry_has_no_calculated_schedule() {
    assert_eq!(mosque_timezone((0.0, 0.0)), None);
    assert!(calculated_starts((0.0, 0.0), Utc::now().date_naive(), New_York).is_none());
}
