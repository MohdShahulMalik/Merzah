use crate::app::AppState;
use crate::app::AppStateStoreFields;
use crate::components::cards::NextPrayerReminderCard;
use crate::components::cards::PrayerCard;
use crate::components::favorites::use_favorites;
use crate::models::api_responses::{MixedMosqueResponse, MosqueResponse};
use crate::models::location::GeoPosition;
use crate::models::prayer::NextPrayerCardData;
use crate::server_functions::mosque::fetch_mosques_for_location;
use crate::utils::prayer::format_iqamah;
use crate::utils::prayer::next_prayer_card_data;
use crate::utils::prayer::parse_prayer_time;
use chrono::Datelike;
use chrono::Local;
use chrono::Weekday;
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

    let (recompute, set_recompute) = signal(0_u32);
    let (remaining, set_remaining) = signal(0_u64);
    let (has_times, set_has_times) = signal(false);

    // Reading the resource here is fine: effects never run while SSR HTML is
    // being rendered, so this only syncs the countdown once data arrives.
    Effect::new(move |_| {
        recompute.get();
        let now = Local::now();

        if let Some(found) = mosque.get().flatten() {
            let card = next_prayer_card_data(
                &found,
                now.time(),
                now.weekday() == Weekday::Fri,
            );
            set_remaining.set(card.total_seconds);
            set_has_times.set(card.has_times);
        }
    });

    use_interval_fn(
        move || {
            if remaining.get() > 0 {
                set_remaining.update(|secs| *secs -= 1);
            } else if has_times.get() {
                set_recompute.update(|value| *value += 1);
            }
        },
        1000,
    );

    view! {
        <Suspense fallback=move || view! {
            <p class="text-sm text-foreground-600">"Loading prayer times…"</p>
        }>
            {move || {
            recompute.get();
            let now = Local::now();
            let found = mosque.get().flatten();
            let card: Option<NextPrayerCardData> = found.as_ref().map(|mosque| {
                next_prayer_card_data(mosque, now.time(), now.weekday() == Weekday::Fri)
            });
            let location = card
                .as_ref()
                .map(|card| card.location.clone())
                .unwrap_or_else(|| "Locating…".to_string());
            let mosque_name = card
                .as_ref()
                .map(|card| card.mosque_name.clone())
                .unwrap_or_else(|| "Finding your mosque…".to_string());
            let prayer_name = card
                .as_ref()
                .map(|card| card.prayer_name.clone())
                .unwrap_or_else(|| "—".to_string());
            let iqamah_time = card
                .as_ref()
                .map(|card| card.iqamah_time.clone())
                .unwrap_or_else(|| "—".to_string());

            let jamat_times = found
                .as_ref()
                .and_then(|mosque| mosque.jamat_times.clone());
            let adhan_times = found
                .as_ref()
                .and_then(|mosque| mosque.adhan_times.clone());

            let fajr_jamat_time = jamat_times
                .as_ref()
                .map(|times| format_iqamah(parse_prayer_time(&times.fajr)))
                .unwrap_or_else(|| "—".to_string());
            let fajr_adhan_time = adhan_times
                .as_ref()
                .map(|times| format_iqamah(parse_prayer_time(&times.fajr)))
                .unwrap_or_else(|| "—".to_string());

            let dhuhr_jamat_time = jamat_times
                .as_ref()
                .map(|times| format_iqamah(parse_prayer_time(&times.dhuhr)))
                .unwrap_or_else(|| "—".to_string());
            let dhuhr_adhan_time = adhan_times
                .as_ref()
                .map(|times| format_iqamah(parse_prayer_time(&times.dhuhr)))
                .unwrap_or_else(|| "—".to_string());

            let asr_jamat_time = jamat_times
                .as_ref()
                .map(|times| format_iqamah(parse_prayer_time(&times.asr)))
                .unwrap_or_else(|| "—".to_string());
            let asr_adhan_time = adhan_times
                .as_ref()
                .map(|times| format_iqamah(parse_prayer_time(&times.asr)))
                .unwrap_or_else(|| "—".to_string());

            let maghrib_jamat_time = jamat_times
                .as_ref()
                .map(|times| format_iqamah(parse_prayer_time(&times.maghrib)))
                .unwrap_or_else(|| "—".to_string());
            let maghrib_adhan_time = adhan_times
                .as_ref()
                .map(|times| format_iqamah(parse_prayer_time(&times.maghrib)))
                .unwrap_or_else(|| "—".to_string());

            let isha_jamat_time = jamat_times
                .as_ref()
                .map(|times| format_iqamah(parse_prayer_time(&times.isha)))
                .unwrap_or_else(|| "—".to_string());
            let isha_adhan_time = adhan_times
                .as_ref()
                .map(|times| format_iqamah(parse_prayer_time(&times.isha)))
                .unwrap_or_else(|| "—".to_string());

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
                    location=location
                    mosque_name=mosque_name
                    prayer_name=prayer_name.clone()
                    iqamah_time=iqamah_time
                    remaining=remaining
                />
                <div class="grid min-w-0 grid-cols-2 gap-3 sm:grid-cols-3 sm:gap-4 lg:grid-cols-6">
                    <PrayerCard
                        prayer_name="Fajr".to_string()
                        jamat_time=fajr_jamat_time
                        adhan_time=fajr_adhan_time
                        is_current=prayer_name.as_str() == "Fajr"
                    />
                    <PrayerCard
                        prayer_name="Dhuhr".to_string()
                        jamat_time=dhuhr_jamat_time
                        adhan_time=dhuhr_adhan_time
                        is_current=prayer_name.as_str() == "Dhuhr"
                    />
                    <PrayerCard
                        prayer_name="Asr".to_string()
                        jamat_time=asr_jamat_time
                        adhan_time=asr_adhan_time
                        is_current=prayer_name.as_str() == "Asr"
                    />
                    <PrayerCard
                        prayer_name="Maghrib".to_string()
                        jamat_time=maghrib_jamat_time
                        adhan_time=maghrib_adhan_time
                        is_current=prayer_name.as_str() == "Maghrib"
                    />
                    <PrayerCard
                        prayer_name="Isha".to_string()
                        jamat_time=isha_jamat_time
                        adhan_time=isha_adhan_time
                        is_current=prayer_name.as_str() == "Isha"
                    />
                    <PrayerCard
                        prayer_name="Jumu'ah".to_string()
                        jamat_time=jumuah_jamat_time
                        adhan_time=jumuah_adhan_time
                        is_current=prayer_name.as_str() == "Jumu'ah"
                    />
                </div>
            }

            }}
        </Suspense>
    }
}
