use crate::app::AppState;
use crate::app::AppStateStoreFields;
use crate::components::cards::NextPrayerReminderCard;
use crate::components::cards::PrayerCard;
use crate::components::favorites::use_favorites;
use crate::components::skeleton::prayers;
use crate::models::api_responses::{MixedMosqueResponse, MosqueResponse};
use crate::models::location::GeoPosition;
use crate::server_functions::mosque::fetch_mosques_for_location;
use crate::utils::prayer::calculated_starts;
use crate::utils::prayer::format_iqamah;
use crate::utils::prayer::next_prayer_card_data;
use crate::utils::prayer::parse_prayer_time;
use chrono::Utc;
use chrono_tz::Tz;
use leptos::IntoView;
use leptos::prelude::*;
use leptos_use::use_interval_fn;
use reactive_stores::Store;

#[component]
pub fn TopTwoDailyPrayersSections() -> impl IntoView {
    let app_state = expect_context::<Store<AppState>>();
    let nearby = expect_context::<Resource<Option<Vec<MosqueResponse>>>>();
    let saved = expect_context::<Resource<Vec<MosqueResponse>>>();
    let favorites = use_favorites();
    let mosque = Resource::new(
        move || (app_state.coords().get(), favorites.revision()),
        move |(position, _)| async move {
            let favorites = saved.await;
            let Some(pos) = position else { return favorites.into_iter().next() };
            let distance = |row: &MosqueResponse| {
                pos.distance_km(&GeoPosition::new(row.location.0, row.location.1))
            };
            if let Some(favorite) = favorites.into_iter().min_by(|a, b| distance(a).total_cmp(&distance(b))) {
                return Some(favorite);
            }
            if let Some(closest) = nearby.await.and_then(|rows| rows.into_iter().next()) {
                return Some(closest);
            }
            // No mosque in the nearby radius. Fall back to the closest anywhere.
            fetch_mosques_for_location(pos.latitude, pos.longitude, true)
                .await
                .ok()
                .and_then(|res| res.data)
                .and_then(|rows| match rows {
                    MixedMosqueResponse::SingleMosque(row) => Some(row),
                    MixedMosqueResponse::MosquesVec(rows) => rows.into_iter().next(),
                })
        },
    );

    let (now, set_now) = signal(Utc::now());
    use_interval_fn(move || set_now.set(Utc::now()), 1000);
    let calculation = Memo::new(move |_| {
        let row = mosque.get().flatten()?;
        if row.jamat_times.is_some() || row.adhan_times.is_some() {
            return None;
        }
        let zone = row.timezone.as_deref()?.parse::<Tz>().ok()?;
        Some((row.location, now.get().with_timezone(&zone).date_naive(), zone))
    });
    let starts = Memo::new(move |_| {
        let (location, date, zone) = calculation.get()?;
        calculated_starts(location, date, zone)
    });
    let reminder = Memo::new(move |_| {
        let row = mosque.get().flatten()?;
        Some(next_prayer_card_data(&row, now.get(), starts.get().as_ref()))
    });
    let remaining = Signal::derive(move || {
        reminder.get().and_then(|card| card.target)
            .map(|target| (target.timestamp() - now.get().timestamp()).max(0) as u64)
            .unwrap_or_default()
    });

    view! {
        <Suspense fallback=prayers>
            {move || {
            let (Some(found), Some(card)) = (mosque.get().flatten(), reminder.get()) else {
                let message = if app_state.coords().get().is_none() {
                    "Allow location access or choose a favorite mosque to see prayer times."
                } else {
                    "No mosque is available for prayer times at this location."
                };
                return view! { <p role="status" class="text-sm text-foreground-600">{message}</p> }
                    .into_any();
            };
            let calculated = starts.get();
            let start_time = |index: usize| calculated.as_ref()
                .map(|times| format_iqamah(times[index].time()))
                .unwrap_or_else(|| "—".to_string());
            let prayer_name = card.prayer_name;

            let jamat_times = found.jamat_times;
            let adhan_times = found.adhan_times;

            let fajr_jamat_time = jamat_times
                .as_ref()
                .map(|times| format_iqamah(parse_prayer_time(&times.fajr)))
                .unwrap_or_else(|| "—".to_string());
            let fajr_adhan_time = adhan_times
                .as_ref()
                .map(|times| format_iqamah(parse_prayer_time(&times.fajr)))
                .unwrap_or_else(|| start_time(0));

            let dhuhr_jamat_time = jamat_times
                .as_ref()
                .map(|times| format_iqamah(parse_prayer_time(&times.dhuhr)))
                .unwrap_or_else(|| "—".to_string());
            let dhuhr_adhan_time = adhan_times
                .as_ref()
                .map(|times| format_iqamah(parse_prayer_time(&times.dhuhr)))
                .unwrap_or_else(|| start_time(1));

            let asr_jamat_time = jamat_times
                .as_ref()
                .map(|times| format_iqamah(parse_prayer_time(&times.asr)))
                .unwrap_or_else(|| "—".to_string());
            let asr_adhan_time = adhan_times
                .as_ref()
                .map(|times| format_iqamah(parse_prayer_time(&times.asr)))
                .unwrap_or_else(|| start_time(2));

            let maghrib_jamat_time = jamat_times
                .as_ref()
                .map(|times| format_iqamah(parse_prayer_time(&times.maghrib)))
                .unwrap_or_else(|| "—".to_string());
            let maghrib_adhan_time = adhan_times
                .as_ref()
                .map(|times| format_iqamah(parse_prayer_time(&times.maghrib)))
                .unwrap_or_else(|| start_time(3));

            let isha_jamat_time = jamat_times
                .as_ref()
                .map(|times| format_iqamah(parse_prayer_time(&times.isha)))
                .unwrap_or_else(|| "—".to_string());
            let isha_adhan_time = adhan_times
                .as_ref()
                .map(|times| format_iqamah(parse_prayer_time(&times.isha)))
                .unwrap_or_else(|| start_time(4));

            let jumuah_jamat_time = jamat_times
                .as_ref()
                .map(|times| format_iqamah(parse_prayer_time(&times.jumuah)))
                .unwrap_or_else(|| "—".to_string());
            let jumuah_adhan_time = adhan_times
                .as_ref()
                .map(|times| format_iqamah(parse_prayer_time(&times.jumuah)))
                .unwrap_or_else(|| "—".to_string());

            view! {
                <NextPrayerReminderCard
                    location=card.location
                    mosque_name=card.mosque_name
                    prayer_name=prayer_name.clone()
                    time_label=card.label
                    prayer_time=card.time
                    remaining=remaining
                />
                <div class="grid min-w-0 grid-cols-2 gap-3 sm:grid-cols-3 sm:gap-4 lg:grid-cols-6">
                    <PrayerCard
                        prayer_name="Fajr".to_string()
                        jamat_time=fajr_jamat_time
                        adhan_time=fajr_adhan_time
                        calculated=calculated.is_some()
                        is_current=prayer_name.as_str() == "Fajr"
                    />
                    <PrayerCard
                        prayer_name="Dhuhr".to_string()
                        jamat_time=dhuhr_jamat_time
                        adhan_time=dhuhr_adhan_time
                        calculated=calculated.is_some()
                        is_current=prayer_name.as_str() == "Dhuhr"
                    />
                    <PrayerCard
                        prayer_name="Asr".to_string()
                        jamat_time=asr_jamat_time
                        adhan_time=asr_adhan_time
                        calculated=calculated.is_some()
                        is_current=prayer_name.as_str() == "Asr"
                    />
                    <PrayerCard
                        prayer_name="Maghrib".to_string()
                        jamat_time=maghrib_jamat_time
                        adhan_time=maghrib_adhan_time
                        calculated=calculated.is_some()
                        is_current=prayer_name.as_str() == "Maghrib"
                    />
                    <PrayerCard
                        prayer_name="Isha".to_string()
                        jamat_time=isha_jamat_time
                        adhan_time=isha_adhan_time
                        calculated=calculated.is_some()
                        is_current=prayer_name.as_str() == "Isha"
                    />
                    <PrayerCard
                        prayer_name="Jumu'ah".to_string()
                        jamat_time=jumuah_jamat_time
                        adhan_time=jumuah_adhan_time
                        is_current=prayer_name.as_str() == "Jumu'ah"
                    />
                </div>
            }.into_any()

            }}
        </Suspense>
    }
}
