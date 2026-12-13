use chrono::Datelike;
use chrono::Local;
use chrono::Weekday;
use leptos::IntoView;
use leptos::prelude::*;
use reactive_stores::Store;

use crate::app::AppState;
use crate::app::AppStateStoreFields;
use crate::components::favorites::use_favorites;
use crate::components::cards::NearbyMosqueCard;
use crate::components::cards::DEFAULT_MOSQUE_IMAGE;
use crate::components::modal::MosqueInfoDialog;
use crate::models::api_responses::MosqueResponse;
use crate::models::location::GeoPosition;
use crate::models::nearby_mosque::NearbyMosqueCardItem;
use crate::models::nearby_mosque::UNNAMED_MOSQUE_NAME;
use crate::utils::prayer::format_iqamah;
use crate::utils::prayer::next_jamat;

const PREVIEW_SIZE: usize = 5;

#[component]
pub fn NearbyMosquesSection() -> impl IntoView {
    let app_state = expect_context::<Store<AppState>>();
    let favorites = use_favorites();
    let nearby = expect_context::<Resource<Option<Vec<MosqueResponse>>>>();
    let saved = expect_context::<Resource<Vec<MosqueResponse>>>();
    let dialog_open = RwSignal::new(false);
    let selected_mosque = RwSignal::new(None::<MosqueResponse>);

    view! {
        <div class="flex min-w-0 snap-x snap-mandatory gap-4 overflow-x-auto scrollbar-hide pb-4 sm:gap-5">
            <Suspense fallback=move || view! {
                <p class="text-sm text-foreground-600">"Finding mosques near you…"</p>
            }>
                {move || {
                let now = Local::now();
                let is_friday = now.weekday() == Weekday::Fri;
                let user_pos = app_state.coords().get();
                let preview = |rows: &[MosqueResponse]| {
                    rows.iter().take(PREVIEW_SIZE).cloned().collect::<Vec<_>>()
                };
                let all = if user_pos.is_some() {
                    nearby.with(|rows| preview(rows.as_ref().and_then(Option::as_deref).unwrap_or_default()))
                } else {
                    saved.with(|rows| preview(rows.as_deref().unwrap_or_default()))
                };

                // Each card keeps its own mosque alongside the display item so
                // the "View Mosque" button can hand the full data straight to
                // the info dialog without a lookup.
                let items: Vec<(NearbyMosqueCardItem, MosqueResponse)> = all
                    .into_iter()
                    .map(|mosque| {
                        let mosque_name = mosque
                            .name
                            .clone()
                            .unwrap_or_else(|| UNNAMED_MOSQUE_NAME.to_string());

                        let (iqamah_label, iqamah_time) = mosque
                            .jamat_times
                            .as_ref()
                            .map(|jamat| {
                                let info = next_jamat(jamat, now.time(), is_friday);
                                (
                                    format!("{} Iqamah", info.name),
                                    format_iqamah(info.time),
                                )
                            })
                            .unwrap_or_else(|| ("Iqamah".to_string(), "--".to_string()));

                        let distance = user_pos
                            .as_ref()
                            .map(|pos| {
                                pos.distance_km(&GeoPosition::new(
                                    mosque.location.0,
                                    mosque.location.1,
                                ))
                            })
                            .unwrap_or(0.0);

                        (
                            NearbyMosqueCardItem::new(
                                mosque.id.clone(),
                                mosque_name,
                                iqamah_label,
                                iqamah_time,
                                distance,
                                mosque.cover_img.clone(),
                            ),
                            mosque,
                        )
                    })
                    .collect::<Vec<(NearbyMosqueCardItem, MosqueResponse)>>();

                view! {
                    <For
                        each=move || items.clone()
                        key=|(item, _)| item.id.clone()
                        let((item, mosque))
                    >
                        {
                            let directions_url = format!(
                                "https://www.google.com/maps/search/?api=1&query={},{}",
                                mosque.location.0,
                                mosque.location.1,
                            );
                            view! {
                        <NearbyMosqueCard
                            mosque_name=item.mosque_name.clone()
                            iqamah_label=item.iqamah_label.clone()
                            iqamah_time=item.iqamah_time.clone()
                            distance=item.distance
                            is_favorite={
                                let favorite_id = item.id.clone();
                                Signal::derive(move || favorites.is_favorite(&favorite_id))
                            }
                            image_url=item
                                .image_url
                                .clone()
                                .unwrap_or_else(|| DEFAULT_MOSQUE_IMAGE.to_string())
                            on_view_mosque=Callback::new(move |_: ()| {
                                selected_mosque.set(Some(mosque.clone()));
                                dialog_open.set(true);
                            })
                            on_toggle_favorite={
                                let toggle_id = item.id.clone();
                                Callback::new(move |_: ()| {
                                    favorites.toggle_favorite(toggle_id.clone());
                                })
                            }
                            directions_url=directions_url
                        />
                            }
                        }
                    </For>
                }
                }}
            </Suspense>

            <MosqueInfoDialog
                open=dialog_open
                mosque=Signal::derive(move || selected_mosque.get())
            />
        </div>
    }
}
