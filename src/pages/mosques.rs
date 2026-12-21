use leptos::prelude::*;
use leptos_leaflet::prelude::{Circle, MapContainer, Marker, Popup, Position, TileLayer, Tooltip};
use leptos_meta::Stylesheet;
use reactive_stores::Store;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;
#[cfg(target_arch = "wasm32")]
use leptos::reactive::spawn_local;

use crate::app::AppState;
use crate::app::AppStateStoreFields;
use crate::components::modal::MosqueInfoDialog;
use crate::models::api_responses::MosqueResponse;
use crate::models::nearby_mosque::UNNAMED_MOSQUE_NAME;
use reactive_stores::OptionStoreExt;

const DEFAULT_ZOOM: f64 = 14.0;
const FALLBACK_CENTER: (f64, f64) = (21.4225, 39.8262);

// Leaflet binds to window.L. Share the script request across map visits
// and mount the map only after the library has initialized.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(inline_js = r#"
let leaflet;
export function load_leaflet() {
    if (window.L) return Promise.resolve(true);
    return leaflet ??= new Promise(resolve => {
        const script = document.createElement('script');
        script.src = 'https://unpkg.com/leaflet@1.9.4/dist/leaflet.js';
        script.onload = () => resolve(!!window.L);
        script.onerror = () => {
            leaflet = undefined;
            script.remove();
            resolve(false);
        };
        document.head.appendChild(script);
    });
}
"#)]
extern "C" {
    async fn load_leaflet() -> JsValue;
}

fn map_skeleton() -> impl IntoView {
    view! {
        <div role="status" class="relative h-[65vh] overflow-hidden rounded-2xl border border-stroke-muted bg-surface-700 motion-safe:animate-pulse">
            <span class="sr-only">"Loading nearby mosques"</span>
            <div class="absolute left-3 top-3 h-16 w-8 rounded bg-foreground-400/20"></div>
            <div class="absolute left-1/2 top-1/2 size-32 -translate-x-1/2 -translate-y-1/2 rounded-full bg-sky-400/15"></div>
        </div>
    }
}

#[component]
pub fn Mosques() -> impl IntoView {
    let app_state = expect_context::<Store<AppState>>();
    let user_pos = move || {
        app_state
            .coords()
            .map(|coords| coords.read().as_lat_lon())
    };

    let mosques = expect_context::<Resource<Option<Vec<MosqueResponse>>>>();

    let center = Memo::new(move |_| match user_pos() {
        Some((lat, lon)) => Position::new(lat, lon),
        None => Position::new(FALLBACK_CENTER.0, FALLBACK_CENTER.1),
    });

    let has_pos = Memo::new(move |_| user_pos().is_some());
    let ready = RwSignal::new(None::<bool>);
    #[cfg(target_arch = "wasm32")]
    Effect::new(move |_| {
        spawn_local(async move {
            let loaded = load_leaflet().await.as_bool().unwrap_or(false);
            ready.try_set(Some(loaded));
        });
    });

    let dialog_open = RwSignal::new(false);
    let selected_mosque = RwSignal::new(None::<MosqueResponse>);

    view! {
        <Stylesheet href="https://unpkg.com/leaflet@1.9.4/dist/leaflet.css" />
        <div class="min-w-0 space-y-4 mt-4 mb-4">
            <div class="flex min-w-0 flex-col gap-1 sm:flex-row sm:flex-wrap sm:items-center sm:justify-between sm:gap-3">
                <h1 class="min-w-0 text-xl font-bold text-foreground-900 sm:text-2xl text-balance">"Nearby Mosques Map"</h1>
                <p class="text-sm text-foreground-400">
                    <Suspense fallback=|| view! { <span class="inline-block h-4 w-32 rounded bg-foreground-400/20 motion-safe:animate-pulse"></span> }>
                        {move || {
                            let count = mosques.with(|m| m.as_ref().and_then(Option::as_ref).map_or(0, Vec::len));
                            format!("{} mosques nearby", count)
                        }}
                    </Suspense>
                </p>
            </div>

            <Show
                when=move || has_pos.get() && ready.get() == Some(true)
                fallback=move || {
                    if ready.get() == Some(false) {
                        return view! { <p role="alert">"The map could not load. Refresh the page to retry."</p> }.into_any();
                    }
                    if has_pos.get() {
                        return map_skeleton().into_any();
                    }
                    view! {
                        <div class="relative">
                            {map_skeleton()}
                            <div class="absolute inset-x-4 top-16 mx-auto max-w-sm rounded-2xl border border-stroke-muted bg-surface-700 p-6 text-center shadow-sm">
                                <p class="text-sm text-foreground-600">
                                    "Please allow location access to see mosques around you on the map."
                                </p>
                            </div>
                        </div>
                    }.into_any()
                }
            >
                {move || {
                    let map_center = center.get();
                    view! {
                        <div class="overflow-hidden rounded-2xl border border-stroke-muted shadow-sm">
                            <MapContainer
                                style="height: 65vh; width: 100%; z-index: 0;"
                                center=map_center
                                zoom=DEFAULT_ZOOM
                                set_view=true
                            >
                                <TileLayer
                                    url="https://tile.openstreetmap.org/{z}/{x}/{y}.png"
                                    attribution="© <a href=\"https://www.openstreetmap.org/copyright\">OpenStreetMap</a> contributors"
                                />
                                // User location marker + accuracy circle.
                                {move || {
                                    user_pos()
                                        .map(|(lat, lon)| {
                                            let user_position = Position::new(lat, lon);
                                            view! {
                                                <Circle
                                                    center=user_position
                                                    radius=300.0
                                                    color="blue"
                                                />
                                                <Marker position=user_position>
                                                    <Popup>"You are here"</Popup>
                                                    <Tooltip permanent=true direction="top">
                                                        "You are here"
                                                    </Tooltip>
                                                </Marker>
                                            }
                                        })
                                }}
                                // Mosque markers fetched for the user's location.
                                <Suspense fallback=|| ()>
                                {move || {
                                    mosques
                                        .get()
                                        .flatten()
                                        .unwrap_or_default()
                                        .into_iter()
                                        .map(|mosque: MosqueResponse| {
                                            let position = Position::new(
                                                mosque.location.0,
                                                mosque.location.1,
                                            );
                                            let name = mosque
                                                .name
                                                .clone()
                                                .unwrap_or_else(|| UNNAMED_MOSQUE_NAME.to_string());
                                            let detail = mosque
                                                .street
                                                .clone()
                                                .or(mosque.city.clone())
                                                .unwrap_or_default();
                                            let popup_name = name.clone();
                                            let tooltip_name = name.clone();
                                            let popup_detail = detail.clone();
                                            let open_dialog = move |_| {
                                                selected_mosque.set(Some(mosque.clone()));
                                                dialog_open.set(true);
                                            };
                                            view! {
                                                <Marker position=position>
                                                    <Popup>
                                                        <strong>{popup_name}</strong>
                                                        <br />
                                                        <span>{popup_detail}</span>
                                                        <button
                                                            type="button"
                                                            class="mt-1 inline-flex min-h-[44px] items-center text-sm font-bold text-sky-700 hover:text-sky-900"
                                                            on:click=open_dialog
                                                        >
                                                            "View mosque →"
                                                        </button>
                                                    </Popup>
                                                    <Tooltip direction="top">{tooltip_name}</Tooltip>
                                                </Marker>
                                            }
                                        })
                                        .collect::<Vec<_>>()
                                }}
                                </Suspense>
                            </MapContainer>
                        </div>
                    }
                }}
            </Show>

            <MosqueInfoDialog
                open=dialog_open
                mosque=Signal::derive(move || selected_mosque.get())
            />
        </div>
    }
}
