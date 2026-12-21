use chrono::Utc;
use leptos::prelude::*;
use leptos_router::components::Outlet;
use leptos_router::hooks::use_location;
use reactive_stores::Store;

use crate::app::{AppState, AppStateStoreFields};
use crate::components::favorites::use_favorites;
use crate::components::nav::Nav;
use crate::models::api_responses::{MixedMosqueResponse, MosqueResponse};
use crate::models::catalog_entry::CatalogEntry;
use crate::models::education::EnrollmentProgress;
use crate::pages::prefetch::provide_prefetch;
use crate::server_functions::education::{fetch_course_catalog, fetch_my_courses};
use crate::server_functions::events::fetch_users_favorite_mosques_events;
use crate::server_functions::mosque::{fetch_mosques_for_location, get_favorite_mosque};

pub type Enrollments = Resource<Option<Vec<EnrollmentProgress>>>;
pub type Catalog = Resource<Option<Vec<CatalogEntry>>>;

// Home shows the first five enrollments, so share the same request with
// Continue Learning. Revalidate when going back up the learning hierarchy,
// when entering Home, or after a minute on the next route change.
pub fn learning_visit(path: &str, previous: Option<(bool, i64)>, now: i64) -> Option<(bool, i64)> {
    let path = path.trim_end_matches('/');
    if path == "/home" {
        return Some((true, now));
    }
    let index = path == "/learn";
    if !index && !path.starts_with("/learn/courses/")
        && !path.starts_with("/learn/lessons/") && !path.starts_with("/learn/roadmaps/")
    {
        return None;
    }
    let started = previous
        .filter(|(at_root, start)| (!index || *at_root) && (0..60_000).contains(&(now - start)))
        .map_or(now, |(_, start)| start);
    Some((index, started))
}

fn provide_learning_data() {
    provide_prefetch();
    let path = use_location().pathname;
    let started = Utc::now().timestamp_millis();
    let visit = Memo::new(move |previous: Option<&Option<(bool, i64)>>| {
        // The initial server and client renders must agree on the resource
        // key or hydration refetches and replaces the streamed Suspense
        // content. A fixed initial stamp keeps them identical; real
        // timestamps (and the 60s revisit window) apply from the first
        // client-side navigation onward.
        let now = if previous.is_none() {
            0
        } else {
            Utc::now().timestamp_millis() - started
        };
        path.with(|path| learning_visit(path, previous.copied().flatten(), now))
    });
    let enrolled = Resource::new(
        move || visit.get().map(|(_, start)| start),
        |key| async move {
            if key.is_none() {
                return None;
            }
            fetch_my_courses()
                .await
                .ok()
                .and_then(|res| res.data)
        },
    );
    provide_context(enrolled);

    // Learn already has the ordered catalog. A direct course visit only
    // needs three recommendations, and a direct lesson needs neither.
    let catalog_key = Memo::new(move |previous: Option<&Option<(i64, Option<String>)>>| {
        let (_, start) = visit.get()?;
        if path.with(|path| path.trim_end_matches('/') == "/home") {
            return None;
        }
        if path.with(|path| path.trim_end_matches('/') == "/learn") || matches!(previous, Some(Some((stamp, None))) if *stamp == start) {
            return Some((start, None));
        }
        path.with(|path| path.trim_end_matches('/').strip_prefix("/learn/courses/")
            .map(|id| (start, Some(id.to_string()))))
    });
    let catalog = Resource::new(
        move || catalog_key.get(),
        |key| async move {
            let Some((_, id)) = key else { return Some(Vec::new()) };
            let rows = fetch_course_catalog(id.clone())
                .await
                .ok()
                .and_then(|res| res.data);
            // Retry a failed full catalog read once. A successful empty
            // catalog is authoritative, and recommendations are optional.
            if rows.is_some() || id.is_some() {
                return rows;
            }
            fetch_course_catalog(None).await.ok().and_then(|res| res.data)
        },
    );
    provide_context(catalog);
}

fn mosque_list(response: MixedMosqueResponse) -> Vec<MosqueResponse> {
    match response {
        MixedMosqueResponse::SingleMosque(mosque) => vec![mosque],
        MixedMosqueResponse::MosquesVec(mosques) => mosques,
    }
}

#[component]
pub fn AppLayout() -> impl IntoView {
    let state = expect_context::<Store<AppState>>();
    let path = use_location().pathname;
    let favorites = use_favorites();
    provide_learning_data();
    // Key by the data each route needs, so navigation between consumers
    // reuses the same in-flight request and its result.
    let events = Resource::new(
        move || path.with(|path| {
            matches!(path.trim_end_matches('/'), "/home" | "/events")
                .then(|| (state.coords().get(), favorites.revision()))
        }),
        |key| async move {
            let Some((position, _)) = key else { return Vec::new() };
            fetch_users_favorite_mosques_events(
                position.map(|pos| pos.latitude),
                position.map(|pos| pos.longitude),
            )
            .await
            .ok()
            .and_then(|res| res.data)
            .unwrap_or_default()
        },
    );
    provide_context(events);

    let nearby = Resource::new(
        move || path.with(|path| {
            matches!(path.trim_end_matches('/'), "/home" | "/mosques")
                .then(|| state.coords().get())
                .flatten()
        }),
        |position| async move {
            let position = position?;
            fetch_mosques_for_location(position.latitude, position.longitude, false)
                .await
                .ok()
                .and_then(|res| res.data)
                .map(mosque_list)
        },
    );
    provide_context(nearby);

    // Events needs only the event list. Keep favorites on the trip back to
    // Home, but skip the extra request when opening Events directly.
    let saved_key = Memo::new(move |previous: Option<&Option<u64>>| {
        path.with(|path| match path.trim_end_matches('/') {
            "/home" | "/mosques" => Some(favorites.revision()),
            "/events" => previous.copied().flatten(),
            _ => None,
        })
    });
    let saved = Resource::new(
        move || saved_key.get(),
        |key| async move {
            if key.is_none() {
                return Vec::new();
            }
            get_favorite_mosque(None, None)
                .await
                .ok()
                .and_then(|res| res.data)
                .map(mosque_list)
                .unwrap_or_default()
        },
    );
    provide_context(saved);
    Effect::new(move |_| {
        saved.map(|rows| favorites.set_ids(rows.iter().map(|row| row.id.clone()).collect()));
    });

    view! {
        <div class="lg:grid lg:min-h-screen lg:grid-cols-[16rem_minmax(0,1fr)]">
            <Nav/>
            <main class="mx-auto min-w-0 w-full max-w-6xl px-4 pb-24 sm:px-6 lg:pb-8 lg:pr-8">
                <Outlet/>
            </main>
        </div>
    }
}
