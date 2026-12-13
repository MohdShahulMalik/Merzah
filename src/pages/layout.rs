use leptos::prelude::*;
use leptos_router::components::Outlet;
use leptos_router::hooks::use_location;
use reactive_stores::Store;

use crate::app::{AppState, AppStateStoreFields};
use crate::components::favorites::use_favorites;
use crate::components::nav::Nav;
use crate::models::api_responses::{MixedMosqueResponse, MosqueResponse};
use crate::server_functions::events::fetch_users_favorite_mosques_events;
use crate::server_functions::mosque::{fetch_mosques_for_location, get_favorite_mosque};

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

    let saved = Resource::new(
        move || path.with(|path| {
            matches!(path.trim_end_matches('/'), "/home" | "/mosques" | "/events")
                .then(|| favorites.revision())
        }),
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
