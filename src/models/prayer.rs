use chrono::{DateTime, NaiveTime, Utc};

/// Next iqamah with its countdown components.
#[derive(Debug, Clone, PartialEq)]
pub struct NextPrayerInfo {
    pub name: &'static str,
    pub time: NaiveTime,
    pub is_tomorrow: bool,
    pub hours: u64,
    pub minutes: u64,
    pub seconds: u64,
}

impl NextPrayerInfo {
    pub fn new(
        name: &'static str,
        time: NaiveTime,
        is_tomorrow: bool,
        hours: u64,
        minutes: u64,
        seconds: u64,
    ) -> Self {
        Self {
            name,
            time,
            is_tomorrow,
            hours,
            minutes,
            seconds,
        }
    }
}

/// Render-ready strings for `NextPrayerReminderCard`.
#[derive(Debug, Clone, PartialEq)]
pub struct NextPrayerCardData {
    pub mosque_name: String,
    pub location: String,
    pub prayer_name: String,
    pub label: &'static str,
    pub time: String,
    pub target: Option<DateTime<Utc>>,
}

impl NextPrayerCardData {
    pub fn new(
        mosque_name: String,
        location: String,
        prayer_name: String,
        label: &'static str,
        time: String,
        target: DateTime<Utc>,
    ) -> Self {
        Self {
            mosque_name,
            location,
            prayer_name,
            label,
            time,
            target: Some(target),
        }
    }

    pub fn without_times(mosque_name: String, location: String) -> Self {
        Self {
            mosque_name,
            location,
            prayer_name: "Times not set".to_string(),
            label: "IQAMAH",
            time: "--".to_string(),
            target: None,
        }
    }
}
