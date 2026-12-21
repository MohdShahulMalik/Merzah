use chrono::Utc;
use futures::future::{BoxFuture, FutureExt, Shared};
use leptos::prelude::*;
use leptos::reactive::spawn_local;

use crate::models::education::{CourseDetail, LessonDetail};
use crate::server_functions::education::{fetch_course_details, fetch_lesson_details};

// Keep only recent public details in the current layout. A click can join
// an in-flight prefetch or reuse its result without a second HTTP request.
type Requests<T> = StoredValue<Vec<(String, i64, Shared<BoxFuture<'static, Option<T>>>)>>;

pub fn provide_prefetch() {
    provide_context(Requests::<CourseDetail>::new(Vec::new()));
    provide_context(Requests::<LessonDetail>::new(Vec::new()));
}

pub fn courses() -> Requests<CourseDetail> {
    expect_context()
}

pub fn lessons() -> Requests<LessonDetail> {
    expect_context()
}

pub async fn course(id: String) -> Option<CourseDetail> {
    fetch_course_details(id).await.ok()?.data
}

pub async fn lesson(id: String) -> Option<LessonDetail> {
    fetch_lesson_details(id).await.ok()?.data
}

pub fn warm<T: Clone + Send + Sync + 'static>(
    requests: Requests<T>,
    id: String,
    fetch: impl Future<Output = Option<T>> + Send + 'static,
) {
    let now = Utc::now().timestamp_millis();
    let mut pending = None;
    requests.try_update_value(|entries| {
        entries.retain(|(_, time, _)| (0..60_000).contains(&(now - time)));
        if entries.iter().any(|(key, _, _)| key == &id) {
            return;
        }
        if entries.len() >= 4 {
            drop(entries.remove(0));
        }
        let shared = fetch.boxed().shared();
        entries.push((id, now, shared.clone()));
        pending = Some(shared);
    });
    if let Some(request) = pending {
        spawn_local(async move {
            request.await;
        });
    }
}

pub async fn take<T: Clone + Send + Sync + 'static>(
    requests: Requests<T>,
    id: &str,
) -> Option<T> {
    let mut pending = None;
    requests.try_update_value(|entries| {
        if let Some(index) = entries.iter().position(|(key, _, _)| key == id) {
            let (_, time, request) = entries.remove(index);
            if (0..60_000).contains(&(Utc::now().timestamp_millis() - time)) {
                pending = Some(request);
            }
        }
    });
    pending?.await
}
