use super::{
    ApiResponse, Client, CourseOnClient, CourseStatus, TrackOnClient, create_course_record,
    create_track, create_user_with_role, get_test_db, load_education_schema, spawn_app,
};
use std::collections::BTreeMap;

#[tokio::test]
async fn track_counts_and_course_search_respect_visibility_and_filters() {
    let db = get_test_db().await;
    load_education_schema(&db).await;
    let (teacher, _) = create_user_with_role(&db, "Teacher", "educator").await;
    for (order, name, published) in [
        (1, "first", 3),
        (2, "empty", 0),
        (3, "last", 2),
        (0, "hidden", 1),
    ] {
        let track = create_track(&db, name, name, order).await;
        for index in 0..published {
            create_course_record(
                &db,
                &track.id,
                &teacher.id,
                "Éthique",
                &format!("{name}-{index}"),
                CourseStatus::Published,
            )
            .await;
        }
        if name == "empty" {
            create_course_record(
                &db,
                &track.id,
                &teacher.id,
                "Éthique",
                "removed",
                CourseStatus::Published,
            )
            .await;
        }
    }
    db.query(
        "UPDATE courses SET deleted = true WHERE slug = 'removed';
              UPDATE tracks SET deleted = true WHERE slug = 'hidden';",
    )
    .await
    .unwrap()
    .check()
    .unwrap();
    let addr = spawn_app(db);
    let client = Client::new();
    let post = |path: &str| client.post(format!("{addr}/education/{path}"));
    let tracks = post("tracks")
        .json(&BTreeMap::<String, String>::new())
        .send()
        .await
        .unwrap()
        .json::<ApiResponse<Vec<TrackOnClient>>>()
        .await
        .unwrap()
        .data
        .unwrap();
    assert_eq!(
        tracks
            .iter()
            .map(|t| (t.slug.as_str(), t.course_count))
            .collect::<Vec<_>>(),
        [("first", 3), ("empty", 0), ("last", 2)]
    );
    for (keyword, level, count) in [
        ("  ÉTHIQUE FULL  ", "beginner", 6),
        ("intro first-", "beginner", 3),
        ("éthique", "advanced", 0),
    ] {
        let courses = post("search")
            .json(&BTreeMap::from([("keyword", keyword), ("level", level)]))
            .send()
            .await
            .unwrap()
            .json::<ApiResponse<Vec<CourseOnClient>>>()
            .await
            .unwrap()
            .data
            .unwrap();
        assert_eq!(courses.len(), count);
    }
}
