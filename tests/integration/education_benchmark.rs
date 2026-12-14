use super::{
    ApiResponse, Client, CourseOnClient, CourseStatus, TrackOnClient, create_course_record,
    create_track, create_user_with_role, get_test_db, load_education_schema, spawn_app,
};
use futures::{StreamExt, stream};
use merzah::models::catalog_entry::CatalogEntry;
use reqwest::RequestBuilder;
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};
use surrealdb::types::ToSql;

async fn sample(request: &RequestBuilder, validate: &impl Fn(&[u8])) -> Duration {
    let request = request.try_clone().unwrap();
    let start = Instant::now();
    let body = request
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .bytes()
        .await
        .unwrap();
    let latency = start.elapsed();
    validate(&body);
    latency
}

async fn measure(name: &str, request: RequestBuilder, validate: impl Fn(&[u8])) {
    for clients in [1, 4] {
        for _ in 0..5 {
            sample(&request, &validate).await;
        }
        let start = Instant::now();
        let mut times = stream::iter(0..80)
            .map(|_| sample(&request, &validate))
            .buffer_unordered(clients)
            .collect::<Vec<_>>()
            .await;
        let rate = times.len() as f64 / start.elapsed().as_secs_f64();
        times.sort_unstable();
        let ms = |percent: usize| {
            times[(times.len() * percent).div_ceil(100) - 1].as_secs_f64() * 1000.0
        };
        println!(
            "{name} clients={clients} p50={:.2}ms p95={:.2}ms rps={rate:.1}",
            ms(50),
            ms(95)
        );
    }
}

fn rows<T: DeserializeOwned>(body: &[u8]) -> Vec<T> {
    serde_json::from_slice::<ApiResponse<Vec<T>>>(body)
        .unwrap()
        .data
        .expect("missing response payload")
}

#[tokio::test]
#[ignore = "release HTTP benchmark, requires Docker"]
async fn education_http_benchmark() {
    let db = get_test_db().await;
    load_education_schema(&db).await;
    let (teacher, session) = create_user_with_role(&db, "Teacher", "educator").await;
    let addr = spawn_app(db.clone());
    let client = Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .unwrap();
    let post = |path: &str| client.post(format!("{addr}/education/{path}"));
    let mut first_track = String::new();
    let mut previous = 0;
    for tracks in [4, 32] {
        for i in previous..tracks {
            let slug = format!("track-{i}");
            let track = create_track(&db, &slug, &slug, i).await;
            if i == 0 {
                first_track = track.id.to_sql();
            }
            for j in 0..12 {
                let title = format!("Course {i}-{j}");
                create_course_record(
                    &db,
                    &track.id,
                    &teacher.id,
                    &title,
                    &format!("course-{i}-{j}"),
                    if j < 10 {
                        CourseStatus::Published
                    } else {
                        CourseStatus::Draft
                    },
                )
                .await;
            }
        }
        previous = tracks;
        let count = tracks as usize * 10;
        println!("tracks={tracks} published={count}");
        let empty = BTreeMap::<String, String>::new();
        measure("tracks", post("tracks").json(&empty), |body| {
            assert_eq!(rows::<TrackOnClient>(body).len(), tracks as usize);
        })
        .await;
        measure("catalog", post("catalog").json(&empty), |body| {
            assert_eq!(rows::<CatalogEntry>(body).len(), count);
        })
        .await;
        measure(
            "track",
            post("track-courses").json(&BTreeMap::from([("track_id", &first_track)])),
            |body| {
                assert_eq!(rows::<CourseOnClient>(body).len(), 10);
            },
        )
        .await;
        for (keyword, expected) in [
            ("0-0 short", tracks / 10 + 1),
            ("absent", 0),
            ("course", count as i32),
        ] {
            measure(
                keyword,
                post("search").json(&BTreeMap::from([("keyword", keyword)])),
                |body| {
                    assert_eq!(rows::<CourseOnClient>(body).len(), expected as usize);
                },
            )
            .await;
        }
        for page in ["learn", "home"] {
            let request = client
                .get(format!("{addr}/{page}"))
                .header("Cookie", format!("__Host-session={session}"));
            measure(page, request, |body| {
                assert!(
                    std::str::from_utf8(body)
                        .unwrap()
                        .contains("href=\"/learn/courses/")
                );
            })
            .await;
        }
    }
}
