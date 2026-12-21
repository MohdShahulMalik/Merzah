use chrono::{DateTime, Datelike, Local, NaiveDate, NaiveTime, TimeDelta, TimeZone, Utc, Weekday};
use chrono_tz::Tz;
use salah::{Configuration, Coordinates, Madhab, Method, Prayer, PrayerTimes as SolarTimes};

use crate::models::api_responses::MosqueResponse;
use crate::models::mosque::PrayerTimes;
use crate::models::nearby_mosque::UNNAMED_MOSQUE_NAME;
use crate::models::prayer::NextPrayerCardData;
use crate::models::prayer::NextPrayerInfo;

/// Parses a stored `"HH:MM:SS"` string into a [`NaiveTime`].
pub fn parse_prayer_time(value: &str) -> NaiveTime {
    NaiveTime::parse_from_str(value.trim(), "%H:%M:%S")
        .or_else(|_| NaiveTime::parse_from_str(value.trim(), "%H:%M"))
        .unwrap_or_default()
}

/// First jamat strictly after `now`; wraps to tomorrow's Fajr.
///
/// On Fridays `jumuah` replaces `dhuhr`.
pub fn next_jamat(jamat: &PrayerTimes, now: NaiveTime, is_friday: bool) -> NextPrayerInfo {
    let mut ordered: Vec<(&'static str, NaiveTime)> = if is_friday {
        vec![
            ("Fajr", parse_prayer_time(&jamat.fajr)),
            ("Jumu'ah", parse_prayer_time(&jamat.jumuah)),
            ("Asr", parse_prayer_time(&jamat.asr)),
            ("Maghrib", parse_prayer_time(&jamat.maghrib)),
            ("Isha", parse_prayer_time(&jamat.isha)),
        ]
    } else {
        vec![
            ("Fajr", parse_prayer_time(&jamat.fajr)),
            ("Dhuhr", parse_prayer_time(&jamat.dhuhr)),
            ("Asr", parse_prayer_time(&jamat.asr)),
            ("Maghrib", parse_prayer_time(&jamat.maghrib)),
            ("Isha", parse_prayer_time(&jamat.isha)),
        ]
    };
    ordered.sort_by_key(|(_, time)| *time);

    let first = ordered[0];
    let (name, time, is_tomorrow) = ordered
        .into_iter()
        .find(|(_, time)| *time > now)
        .map(|(name, time)| (name, time, false))
        .unwrap_or((first.0, first.1, true));

    let (hours, minutes, seconds) = remaining_hms(time, now);

    NextPrayerInfo::new(name, time, is_tomorrow, hours, minutes, seconds)
}

/// Hours/minutes/seconds from `now` until `target`, wrapping past midnight.
///
/// Returns `(hours, minutes, seconds)`: whole hours in the wait, leftover
/// whole minutes after those hours, leftover seconds after those minutes.
pub fn remaining_hms(target: NaiveTime, now: NaiveTime) -> (u64, u64, u64) {
    let delta = target.signed_duration_since(now);
    let delta = if delta < TimeDelta::zero() {
        delta + TimeDelta::hours(24)
    } else {
        delta
    };
    let total = delta.num_seconds().max(0) as u64;

    (total / 3600, (total % 3600) / 60, total % 60)
}

/// `"19:42"` -> `"7:42 PM"`.
pub fn format_iqamah(time: NaiveTime) -> String {
    time.format("%-I:%M %p").to_string()
}

pub fn pad2(value: u64) -> String {
    format!("{value:02}")
}

/// Five daily prayer starts plus the following day's Fajr. Never infer
/// congregation times or a Friday service from the position of the sun.
pub fn calculated_starts(
    (lat, lon): (f64, f64),
    date: NaiveDate,
    zone: Tz,
) -> Option<[DateTime<Tz>; 6]> {
    // Avoid polar dates without a sunrise/sunset and missing point geometry.
    if !(-65.0..=65.0).contains(&lat)
        || !(-180.0..=180.0).contains(&lon)
        || (lat, lon) == (0.0, 0.0)
    {
        return None;
    }
    let coordinates = Coordinates::new(lat, lon);
    let params = Configuration::with(Method::MuslimWorldLeague, Madhab::Shafi);
    let schedule = SolarTimes::new(date, coordinates, params);
    // FajrTomorrow in salah 0.7 is unrounded. Use the next day's schedule
    // so the countdown and the displayed minute agree across midnight.
    let tomorrow = SolarTimes::new(date.succ_opt()?, coordinates, params);
    let starts = [
        schedule.time(Prayer::Fajr),
        schedule.time(Prayer::Dhuhr),
        schedule.time(Prayer::Asr),
        schedule.time(Prayer::Maghrib),
        schedule.time(Prayer::Isha),
        tomorrow.time(Prayer::Fajr),
    ]
    .map(|start| start.with_timezone(&zone));
    (starts[1].date_naive() == date && starts.windows(2).all(|pair| pair[0] < pair[1]))
        .then_some(starts)
}

pub fn next_start(
    starts: &[DateTime<Tz>; 6],
    now: DateTime<Utc>,
) -> Option<(&'static str, DateTime<Tz>)> {
    ["Fajr", "Dhuhr", "Asr", "Maghrib", "Isha", "Fajr"]
        .into_iter()
        .zip(starts.iter().copied())
        .find(|(_, start)| *start > now)
}

pub fn next_prayer_card_data(
    mosque: &MosqueResponse,
    now: DateTime<Utc>,
    calculated: Option<&[DateTime<Tz>; 6]>,
) -> NextPrayerCardData {
    let mosque_name = mosque
        .name
        .clone()
        .unwrap_or_else(|| UNNAMED_MOSQUE_NAME.to_string());
    let location = mosque.city.clone().unwrap_or_else(|| "Nearby".to_string());

    if let Some(times) = mosque.jamat_times.as_ref().or(mosque.adhan_times.as_ref()) {
        let zone = mosque
            .timezone
            .as_deref()
            .and_then(|name| name.parse::<Tz>().ok());
        let local = zone
            .map(|tz| now.with_timezone(&tz).naive_local())
            .unwrap_or_else(|| now.with_timezone(&Local).naive_local());
        let info = next_jamat(times, local.time(), local.weekday() == Weekday::Fri);
        let date = local.date() + TimeDelta::days(i64::from(info.is_tomorrow));
        let wall = date.and_time(info.time);
        let target = match zone {
            Some(tz) => tz.from_local_datetime(&wall).earliest().map(|t| t.to_utc()),
            None => Local
                .from_local_datetime(&wall)
                .earliest()
                .map(|t| t.to_utc()),
        };
        if let Some(target) = target {
            let label = if mosque.jamat_times.is_some() {
                "IQAMAH"
            } else {
                "ADHAN"
            };
            return NextPrayerCardData::new(
                mosque_name,
                location,
                info.name.to_owned(),
                label,
                format_iqamah(info.time),
                target,
            );
        }
    } else if let Some((name, start)) = calculated.and_then(|times| next_start(times, now)) {
        return NextPrayerCardData::new(
            mosque_name,
            location,
            name.to_owned(),
            "CALCULATED · MWL",
            format_iqamah(start.time()),
            start.to_utc(),
        );
    }
    NextPrayerCardData::without_times(mosque_name, location)
}
