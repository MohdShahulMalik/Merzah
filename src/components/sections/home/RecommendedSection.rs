use leptos::IntoView;
use leptos::prelude::*;

use crate::components::cards::EducationalResourceCard;
use crate::models::recommended_course_item::RecommendedCourseItem;
use crate::pages::layout::Enrollments;
use crate::server_functions::education::fetch_home_catalog;

#[component]
pub fn RecommendedSection() -> impl IntoView {
    let enrolled = expect_context::<Enrollments>();
    let courses = Resource::new(|| (), move |_| async move {
        let Some(rows) = enrolled.await else { return Vec::new() };
        if !rows.is_empty() {
            return rows.iter()
                .take(5)
                .map(RecommendedCourseItem::from_enrollment)
                .collect();
        }
        fetch_home_catalog()
            .await
            .ok()
            .and_then(|response| response.data)
            .unwrap_or_default()
    });

    view! {
        <div class="flex min-w-0 snap-x snap-mandatory gap-4 overflow-x-auto scrollbar-hide pb-4 sm:gap-5">
            <Suspense fallback=move || view! {
                <p class="text-sm text-foreground-600">"Loading recommendations…"</p>
            }>
                {move || {
                let items = courses.get().unwrap_or_default();
                let empty = items.is_empty();

                view! {
                    <For
                        each=move || items.clone()
                        key=|item| item.id.clone()
                        let(item)
                    >
                        <EducationalResourceCard
                            lesson_count=item.lesson_count.clone()
                            level=item.level.clone()
                            resource_title=item.resource_title.clone()
                            resource_by=item.resource_by.clone()
                            action_label=item.action_label.clone()
                            action_href=format!("/learn/courses/{}", item.id)
                            image_url=item
                                .image_url
                                .clone()
                                .unwrap_or_else(|| {
                                    "https://images.unsplash.com/photo-1542816417-0983c9c9ad53?auto=format&fit=crop&w=640&h=360&q=80"
                                        .to_string()
                                })
                        />
                    </For>
                    <Show when=move || empty>
                        <p class="text-sm text-foreground-600">"No recommended courses yet."</p>
                    </Show>
                }
                }}
            </Suspense>
        </div>
    }
}
