#![cfg(feature = "ssr")]

use std::future::pending;
use std::time::Duration;

use anyhow::anyhow;
use merzah::database::read::bounded_read;
use merzah::pages::layout::learning_visit;
use tokio::time::{error::Elapsed, sleep};

#[test]
fn share_forward_navigation_but_refresh_on_return_expiry_or_exit() {
    let home = learning_visit("/home", None, 1);
    let learn = learning_visit("/learn/", home, 5_000);
    let course = learning_visit("/learn/courses/courses:1", learn, 10_000);
    let lesson = learning_visit("/learn/lessons/lessons:1", course, 15_000);
    for visit in [home, learn, course, lesson] {
        assert_eq!(visit.unwrap().1, 1);
    }
    assert_eq!(learning_visit("/learn", lesson, 20_000).unwrap().1, 20_000);
    assert_eq!(learning_visit("/learn/roadmaps/roadmaps:2", lesson, 60_001).unwrap().1, 60_001);
    assert_eq!(learning_visit("/login", lesson, 20_000), None);
    assert_eq!(learning_visit("/events", lesson, 20_000), None);
}

const LIMIT: Duration = Duration::from_secs(1);

#[tokio::test]
async fn ordinary_results_and_rejections_never_start_a_second_read() {
    for primary in [Ok(42), Err(anyhow!("rejected"))] {
        let expected = primary.is_ok();
        let result = bounded_read(
            async { primary },
            async { panic!("unexpected fallback") },
            Duration::ZERO,
            LIMIT,
        )
        .await;
        assert_eq!(result.is_ok(), expected);
    }
}

#[tokio::test]
async fn independent_read_can_rescue_a_stuck_socket() {
    let result = bounded_read(pending(), async { Ok(42) }, Duration::ZERO, LIMIT).await;
    assert_eq!(result.unwrap(), 42);
}

#[tokio::test]
async fn unavailable_fallback_does_not_cancel_the_primary() {
    let result = bounded_read(
        async {
            sleep(Duration::from_millis(20)).await;
            Ok(42)
        },
        async { Err(anyhow!("no connection")) },
        Duration::ZERO,
        LIMIT,
    )
    .await;
    assert_eq!(result.unwrap(), 42);
}

#[tokio::test]
async fn simultaneous_stalls_are_bounded_by_one_deadline() {
    let result = bounded_read::<()>(
        pending(),
        pending(),
        Duration::ZERO,
        Duration::from_millis(20),
    )
    .await;
    assert!(result.unwrap_err().is::<Elapsed>());
}
