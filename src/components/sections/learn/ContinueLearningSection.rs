use std::cmp::Reverse;

use leptos::prelude::*;

use crate::components::cards::ContinueLearningCard;
use crate::models::education::EnrollmentProgress;

fn lesson_progress(progress: &EnrollmentProgress) -> String {
    if progress.total_lessons <= 0 {
        return "No lessons yet".to_string();
    }

    let current = (progress.completed_lessons + 1).min(progress.total_lessons);

    format!("Lesson {current} of {}", progress.total_lessons)
}

#[component]
pub fn ContinueLearningSection(courses: Vec<EnrollmentProgress>) -> impl IntoView {
    let selected = courses
        .into_iter()
        .filter(|course| course.progress_percent < 100.0)
        .filter_map(|mut course| {
            let description = course.short_description.take()?;
            Some((course, description))
        })
        .min_by_key(|(course, _)| {
            (
                course.progress_percent <= 0.0,
                Reverse(course.last_accessed_at),
            )
        });

    view! {
        <section>
            {match selected {
                Some((progress, description)) => {
                    let remaining = (progress.total_lessons - progress.completed_lessons).max(0);
                    let lesson_label = lesson_progress(&progress);
                    view! {
                        <ContinueLearningCard
                            status="In Progress".to_string()
                            title=progress.course_title
                            description=description
                            time_remaining=format!("{remaining} lessons left")
                            lesson_progress=lesson_label
                            progress_percent=progress.progress_percent.clamp(0.0, 100.0).round() as u8
                            cta_label="Continue Learning".to_string()
                            cta_href=format!("/learn/courses/{}", progress.course_id)
                            img_link=progress.thumbnail_url.unwrap_or_else(|| {
                                "https://images.unsplash.com/photo-1501504905252-473c47e087f8?w=128&h=128&fit=crop"
                                    .to_string()
                            })
                            img_loading="eager".to_string()
                            img_fetchpriority="high".to_string()
                        />
                    }.into_any()
                }
                None => view! {
                    <p class="text-sm text-foreground-600">
                        "Enroll in a course to keep learning here."
                    </p>
                }.into_any(),
            }}
        </section>
    }
}
