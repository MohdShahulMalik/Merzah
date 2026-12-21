#[cfg(feature = "ssr")]
use std::collections::HashMap;

#[cfg(feature = "ssr")]
use chrono::Utc;
#[cfg(feature = "ssr")]
use garde::Validate;
use leptos::{
    prelude::ServerFnError,
    server_fn::codec::{DeleteUrl, Json, PatchJson},
    *,
};
#[cfg(feature = "ssr")]
use serde::{Deserialize, Serialize};
#[cfg(feature = "ssr")]
use surrealdb::types::{Datetime, RecordId, SurrealValue, ToSql};
#[cfg(feature = "ssr")]
use tracing::error;

#[cfg(feature = "ssr")]
use std::sync::Arc;
#[cfg(feature = "ssr")]
use std::time::Duration;

#[cfg(feature = "ssr")]
use crate::database::read::education_read;
use crate::models::api_responses::ApiResponse;
use crate::models::catalog_entry::CatalogEntry;
#[cfg(feature = "ssr")]
use crate::models::education::{
    Course, CourseRecord, EnrolledWithCourse, Lesson, LessonRecord, Module, ModuleRecord, Track,
    TrackCourseCount, UpdatedCourseRecord, UpdatedLessonRecord, UpdatedModuleRecord,
};
use crate::models::education::{
    CourseDetail, CourseLevel, CourseOnClient, CreateCourse as CreateCourseInput,
    CreateLesson as CreateLessonInput, CreateModule as CreateModuleInput, EnrollmentProgress,
    LessonDetail, TrackOnClient, UpdateCourse as UpdateCourseInput,
    UpdateLesson as UpdateLessonInput, UpdateModule as UpdateModuleInput,
};
#[cfg(feature = "ssr")]
use crate::models::education::{
    CourseStatus, EducatorInfo, LessonOnClient, ModuleLesson, ModuleWithLessons,
};
use crate::models::recommended_course_item::RecommendedCourseItem;
#[cfg(feature = "ssr")]
use crate::models::user::User;
#[cfg(feature = "ssr")]
use crate::services::achievement::check_and_award_achievements;
#[cfg(feature = "ssr")]
use crate::services::course_stats::{update_course_enrollment_count, update_course_lesson_count};
#[cfg(feature = "ssr")]
use crate::services::education_cache::{cached, invalidate_prefix, put};
#[cfg(feature = "ssr")]
use crate::services::streak::bump_streak;
#[cfg(feature = "ssr")]
use crate::utils::education_auth::{is_course_owner, is_educator_or_admin};
#[cfg(feature = "ssr")]
use crate::utils::parsing::parse_record_id;
#[cfg(feature = "ssr")]
use crate::utils::ssr::{
    ServerResponse, get_authenticated_user_and_context, get_server_context,
    merge_without_none_fields,
};
#[cfg(feature = "ssr")]
use crate::utils::token_generator::generate_token;

#[cfg(feature = "ssr")]
#[derive(Debug, Deserialize, SurrealValue)]
struct CountResult {
    pub count: i64,
}

#[cfg(feature = "ssr")]
#[derive(Debug, Deserialize, SurrealValue)]
struct CourseWithEducator {
    pub id: RecordId,
    pub title: String,
    pub slug: String,
    pub description: String,
    pub short_description: String,
    pub level: CourseLevel,
    pub thumbnail_url: Option<String>,
    pub video_url: Option<String>,
    pub duration_minutes: i32,
    pub lesson_count: i32,
    pub enrollment_count: i32,
    pub educator: User,
}

#[cfg(feature = "ssr")]
#[derive(Debug, Deserialize, SurrealValue)]
struct RelationId {
    pub id: RecordId,
}

#[cfg(feature = "ssr")]
#[derive(Debug, Deserialize, SurrealValue)]
struct EnrolledWithLessonId {
    pub out: RecordId,
}

#[cfg(feature = "ssr")]
#[derive(Debug, Serialize, SurrealValue)]
struct EnrollmentUpdate {
    pub progress_percent: f32,
    pub last_accessed_at: Datetime,
    pub completed_at: Option<Datetime>,
}

#[server(input = Json, output = Json, prefix = "/education", endpoint = "tracks")]
pub async fn fetch_tracks() -> Result<ApiResponse<Vec<TrackOnClient>>, ServerFnError> {
    let (response_options, db) = match get_server_context::<Vec<TrackOnClient>>().await {
        Ok(ctx) => ctx,
        Err(e) => {
            return Ok(ApiResponse {
                data: None,
                error: e.error,
            });
        }
    };
    let responder = ServerResponse::new(response_options);

    let result = db
        .query(
            r#"SELECT * FROM tracks WHERE deleted = false ORDER BY sort_order ASC;
               SELECT track, count() AS total FROM courses
               WHERE status = "published" AND deleted = false GROUP BY track;"#,
        )
        .await
        .and_then(|response| response.check())
        .and_then(|mut response| {
            let tracks: Vec<Track> = response.take(0)?;
            let counts: Vec<TrackCourseCount> = response.take(1)?;
            Ok((tracks, counts))
        });
    let (tracks, counts) = match result {
        Ok(rows) => rows,
        Err(e) => {
            error!(?e, "Failed to fetch tracks");
            return Ok(responder.internal_server_error("Failed to fetch tracks".to_string()));
        }
    };

    let counts: HashMap<_, _> = counts
        .into_iter()
        .map(|row| (row.track, row.total as usize))
        .collect();
    let payload = tracks
        .into_iter()
        .map(|track| {
            let count = counts.get(&track.id).copied().unwrap_or_default();
            TrackOnClient::new(track, count)
        })
        .collect();

    Ok(responder.ok(payload))
}

#[server(input = Json, output = Json, prefix = "/education", endpoint = "home-courses")]
pub async fn fetch_home_courses() -> Result<ApiResponse<Vec<RecommendedCourseItem>>, ServerFnError> {
    let enrolled = load_enrollments(true).await?;
    if let Some(error) = enrolled.error {
        return Ok(ApiResponse::error(error));
    }
    let enrolled = enrolled.data.unwrap_or_default();
    if !enrolled.is_empty() {
        return Ok(ApiResponse::data(
            enrolled.iter().map(RecommendedCourseItem::from_enrollment).collect(),
        ));
    }

    fetch_home_catalog().await
}

#[server(input = Json, output = Json, prefix = "/education", endpoint = "home-catalog")]
pub async fn fetch_home_catalog() -> Result<ApiResponse<Vec<RecommendedCourseItem>>, ServerFnError> {
    let catalog = load_catalog(None, true).await?;
    if let Some(error) = catalog.error {
        return Ok(ApiResponse::error(error));
    }
    Ok(ApiResponse::data(
        catalog.data.unwrap_or_default().iter()
            .map(|entry| RecommendedCourseItem::from_course(&entry.course))
            .collect(),
    ))
}

#[server(input = Json, output = Json, prefix = "/education", endpoint = "catalog")]
pub async fn fetch_course_catalog(
    recommended_for: Option<String>,
) -> Result<ApiResponse<Vec<CatalogEntry>>, ServerFnError> {
    load_catalog(recommended_for, false).await
}

#[cfg(feature = "ssr")]
async fn load_catalog(
    recommended_for: Option<String>,
    preview: bool,
) -> Result<ApiResponse<Vec<CatalogEntry>>, ServerFnError> {
    let (options, db) = match get_server_context::<Vec<CatalogEntry>>().await {
        Ok(ctx) => ctx,
        Err(e) => return Ok(e),
    };
    let responder = ServerResponse::new(options);

    // Preview and recommendations are slices of the same ordered full
    // catalog, so one cached query serves all three shapes.
    let recommended_id = match recommended_for {
        Some(id) => match parse_record_id(&id, "course_id") {
            Ok(id) => Some(id.to_sql()),
            Err(e) => return Ok(e),
        },
        None => None,
    };

    let db_loader = db.clone();
    let full = cached::<Arc<Vec<CatalogEntry>>, _>(
        "catalog:full",
        Duration::from_secs(60),
        async move {
            let entries = education_read(&db_loader, async |db| {
                db.query(
                    r#"SELECT track.sort_order AS track_order, type::string(track) AS track_id,
                              track.name AS track_name, id,
                              {
                                  id: type::string(id), title: title, slug: slug,
                                  short_description: short_description, level: level,
                                  thumbnail_url: thumbnail_url, video_url: video_url,
                                  duration_minutes: duration_minutes, lesson_count: lesson_count,
                                  enrollment_count: enrollment_count, educator_name: educator.display_name
                              } AS course
                       FROM courses
                       WHERE status = "published" AND deleted = false AND track.deleted = false
                       ORDER BY track_order, track_id, id"#,
                )
                .await
                .and_then(|response| response.check())
                .and_then(|mut response| response.take(0))
            })
            .await?;
            Ok(Some(Arc::new(entries)))
        },
    )
    .await;

    let full = match full {
        Ok(Some(entries)) => entries,
        Ok(None) => return Ok(responder.ok(Vec::new())),
        Err(e) => {
            error!(?e, "Failed to fetch course catalog");
            return Ok(responder.internal_server_error("Failed to fetch courses".to_string()));
        }
    };

    let entries = if let Some(exclude_id) = recommended_id {
        full.iter()
            .filter(|entry| entry.course.id != exclude_id)
            .take(3)
            .cloned()
            .collect::<Vec<_>>()
    } else if preview {
        match full.first() {
            Some(first) => {
                let first_track = first.track_id.clone();
                full.iter()
                    .filter(|entry| entry.track_id == first_track)
                    .take(5)
                    .cloned()
                    .collect::<Vec<_>>()
            }
            None => Vec::new(),
        }
    } else {
        (*full).clone()
    };

    Ok(responder.ok(entries))
}

#[server(input = Json, output = Json, prefix = "/education", endpoint = "track-courses")]
pub async fn fetch_track_courses(
    track_id: String,
) -> Result<ApiResponse<Vec<CourseOnClient>>, ServerFnError> {
    let (response_options, db) = match get_server_context::<Vec<CourseOnClient>>().await {
        Ok(ctx) => ctx,
        Err(e) => {
            return Ok(ApiResponse {
                data: None,
                error: e.error,
            });
        }
    };
    let responder = ServerResponse::new(response_options);

    let track_id: RecordId = match parse_record_id(&track_id, "track_id") {
        Ok(id) => id,
        Err(e) => return Ok(e),
    };

    let mut response = match db
        .query(
            "SELECT id, title, slug, description, short_description, level, thumbnail_url, video_url, duration_minutes, lesson_count, enrollment_count, educator FROM courses WHERE track = $track_id AND status = \"published\" AND deleted = false FETCH educator",
        )
        .bind(("track_id", track_id))
        .await
    {
        Ok(res) => res,
        Err(e) => {
            error!(?e, "Failed to fetch track courses");
            return Ok(responder.internal_server_error("Failed to fetch courses".to_string()));
        }
    };

    let courses: Vec<CourseWithEducator> = match response.take(0) {
        Ok(v) => v,
        Err(e) => {
            error!(?e, "Failed to parse track courses from db response");
            return Ok(responder.internal_server_error("Failed to fetch courses".to_string()));
        }
    };
    let payload = courses
        .into_iter()
        .map(|course| CourseOnClient {
            id: course.id.to_sql(),
            title: course.title,
            slug: course.slug,
            short_description: course.short_description,
            level: course.level,
            thumbnail_url: course.thumbnail_url,
            video_url: course.video_url,
            duration_minutes: course.duration_minutes,
            lesson_count: course.lesson_count,
            enrollment_count: course.enrollment_count,
            educator_name: course.educator.display_name,
        })
        .collect::<Vec<_>>();

    Ok(responder.ok(payload))
}

#[server(input = Json, output = Json, prefix = "/education", endpoint = "course")]
pub async fn fetch_course_details(
    course_id: String,
) -> Result<ApiResponse<CourseDetail>, ServerFnError> {
    let (response_options, db) = match get_server_context::<CourseDetail>().await {
        Ok(ctx) => ctx,
        Err(e) => {
            return Ok(ApiResponse {
                data: None,
                error: e.error,
            });
        }
    };
    let responder = ServerResponse::new(response_options);

    let course_id: RecordId = match parse_record_id(&course_id, "course_id") {
        Ok(id) => id,
        Err(e) => return Ok(e),
    };

    let cache_key = format!("course:{}", course_id.to_sql());
    if let Ok(Some(detail)) =
        cached::<Arc<CourseDetail>, _>(&cache_key, Duration::from_secs(60), async { Ok(None) })
            .await
    {
        return Ok(responder.ok((*detail).clone()));
    }

    // Return the course, ordered modules and lesson summaries in one round trip.
    let result = education_read(&db, async |db| {
        db.query(
            r#"SELECT * FROM courses WHERE id = $course_id AND status = "published"
                      AND deleted = false FETCH educator;
                   LET $modules = (SELECT * FROM modules WHERE course = $course_id
                      AND deleted = false);
                   SELECT * FROM $modules ORDER BY sort_order ASC;
                   SELECT module, sort_order, {
                       id: type::string(id), title: title, content_type: content_type,
                       thumbnail_url: thumbnail_url, duration_minutes: duration_minutes,
                       sort_order: sort_order, is_preview: is_preview, is_completed: false
                   } AS lesson FROM lessons
                   WHERE module IN $modules.id AND deleted = false ORDER BY sort_order ASC;"#,
            )
            .bind(("course_id", course_id.clone()))
            .await
            .and_then(|response| response.check())
            .and_then(|mut response| {
                let course: Option<CourseWithEducator> = response.take(0)?;
                let modules: Vec<Module> = response.take(2)?;
                let lessons: Vec<ModuleLesson> = response.take(3)?;
                Ok((course, modules, lessons))
            })
    })
    .await;
    let (course, modules, lessons) = match result {
        Ok((Some(course), modules, lessons)) => (course, modules, lessons),
        Ok((None, _, _)) => return Ok(responder.not_found("Course not found".to_string())),
        Err(e) => {
            error!(?e, "Failed to fetch course details");
            return Ok(responder.internal_server_error("Failed to fetch course details".to_string()));
        }
    };
    let mut by_module: HashMap<RecordId, Vec<LessonOnClient>> = HashMap::new();
    for row in lessons {
        by_module.entry(row.module).or_default().push(row.lesson);
    }

    let mut module_payload = Vec::with_capacity(modules.len());
    for module in modules {
        let lessons_payload = by_module.remove(&module.id).unwrap_or_default();
        module_payload.push(ModuleWithLessons {
            id: module.id.to_sql(),
            title: module.title,
            description: module.description,
            sort_order: module.sort_order,
            lessons: lessons_payload,
        });
    }

    let payload = CourseDetail {
        id: course.id.to_sql(),
        title: course.title,
        slug: course.slug,
        description: course.description,
        short_description: course.short_description,
        level: course.level,
        thumbnail_url: course.thumbnail_url,
        video_url: course.video_url,
        duration_minutes: course.duration_minutes,
        lesson_count: course.lesson_count,
        enrollment_count: course.enrollment_count,
        educator: EducatorInfo {
            id: course.educator.id.to_sql(),
            display_name: course.educator.display_name,
        },
        modules: module_payload,
        is_enrolled: false,
        progress_percent: 0.0,
    };

    put::<Arc<CourseDetail>>(
        &cache_key,
        Duration::from_secs(60),
        Arc::new(payload.clone()),
    )
    .await;
    Ok(responder.ok(payload))
}

#[server(input = Json, output = Json, prefix = "/education", endpoint = "lesson")]
pub async fn fetch_lesson_details(
    lesson_id: String,
) -> Result<ApiResponse<LessonDetail>, ServerFnError> {
    let (response_options, db) = match get_server_context::<LessonDetail>().await {
        Ok(ctx) => ctx,
        Err(e) => {
            return Ok(ApiResponse {
                data: None,
                error: e.error,
            });
        }
    };
    let responder = ServerResponse::new(response_options);

    let lesson_id: RecordId = match parse_record_id(&lesson_id, "lesson_id") {
        Ok(id) => id,
        Err(e) => return Ok(e),
    };

    let cache_key = format!("lesson:{}", lesson_id.to_sql());
    if let Ok(Some(detail)) =
        cached::<Arc<LessonDetail>, _>(&cache_key, Duration::from_secs(60), async { Ok(None) })
            .await
    {
        return Ok(responder.ok((*detail).clone()));
    }

    // Resolve the hierarchy, sidebar and optional quiz in one cloud round trip.
    let result = education_read(&db, async |db| {
        db
            .query(
                r#"LET $lesson = (SELECT * FROM lessons WHERE id = $id AND deleted = false);
                   LET $module = (SELECT * FROM modules WHERE id = $lesson[0].module AND deleted = false);
                   SELECT * FROM $lesson;
                   SELECT * FROM $module;
                   SELECT * FROM courses WHERE id = $module[0].course AND deleted = false
                       AND status = "published";
                   SELECT type::string(id) AS id, title, content_type, thumbnail_url,
                       duration_minutes, sort_order, is_preview, false AS is_completed
                       FROM lessons WHERE module = $module[0].id AND deleted = false
                       ORDER BY sort_order ASC;
                   SELECT id FROM quizzes WHERE lesson = $id LIMIT 1;"#,
            )
            .bind(("id", lesson_id.clone()))
            .await
            .and_then(|response| response.check())
            .and_then(|mut response| {
                let lesson: Option<Lesson> = response.take(2)?;
                let module: Option<Module> = response.take(3)?;
                let course: Option<Course> = response.take(4)?;
                let siblings: Vec<LessonOnClient> = response.take(5)?;
                let quiz: Option<RelationId> = response.take(6)?;
                Ok((lesson, module, course, siblings, quiz.is_some()))
            })
    })
    .await;
    let (lesson, module, course, module_lessons, has_quiz) = match result {
        Ok((Some(l), Some(m), Some(c), rows, quiz)) => (l, m, c, rows, quiz),
        Ok((None, ..)) => return Ok(responder.not_found("Lesson not found".to_string())),
        Ok((_, None, ..)) => return Ok(responder.not_found("Module not found".to_string())),
        Ok(_) => return Ok(responder.not_found("Course not found".to_string())),
        Err(e) => {
            error!(?e, "Failed to fetch lesson details");
            return Ok(responder.internal_server_error("Failed to fetch lesson".to_string()));
        }
    };

    let id = lesson.id.to_sql();
    let mut next_lesson_id = None;
    let mut prev_lesson_id = None;
    for (idx, item) in module_lessons.iter().enumerate() {
        if item.id == id {
            if idx > 0 {
                prev_lesson_id = Some(module_lessons[idx - 1].id.clone());
            }
            if idx + 1 < module_lessons.len() {
                next_lesson_id = Some(module_lessons[idx + 1].id.clone());
            }
            break;
        }
    }

    let payload = LessonDetail {
        id,
        title: lesson.title,
        content_type: lesson.content_type,
        content: lesson.content,
        video_url: lesson.video_url,
        video_duration_seconds: lesson.video_duration_seconds,
        audio_url: lesson.audio_url,
        pdf_url: lesson.pdf_url,
        external_url: lesson.external_url,
        thumbnail_url: lesson.thumbnail_url,
        duration_minutes: lesson.duration_minutes,
        module_id: module.id.to_sql(),
        module_title: module.title,
        course_id: course.id.to_sql(),
        course_title: course.title,
        is_completed: false,
        next_lesson_id,
        prev_lesson_id,
        module_lessons,
        has_quiz,
    };

    put::<Arc<LessonDetail>>(
        &cache_key,
        Duration::from_secs(60),
        Arc::new(payload.clone()),
    )
    .await;
    Ok(responder.ok(payload))
}

#[server(input = Json, output = Json, prefix = "/education", endpoint = "search")]
pub async fn search_courses(
    keyword: String,
    level: Option<CourseLevel>,
) -> Result<ApiResponse<Vec<CourseOnClient>>, ServerFnError> {
    let (response_options, db) = match get_server_context::<Vec<CourseOnClient>>().await {
        Ok(ctx) => ctx,
        Err(e) => {
            return Ok(ApiResponse {
                data: None,
                error: e.error,
            });
        }
    };
    let responder = ServerResponse::new(response_options);

    let keyword = keyword.trim().to_lowercase();
    if keyword.is_empty() {
        return Ok(responder.ok(Vec::new()));
    }

    let mut response = match db
        .query(
            r#"SELECT type::string(id) AS id, title, slug, short_description,
                      level, thumbnail_url, video_url, duration_minutes, lesson_count,
                      enrollment_count, educator.display_name AS educator_name
               FROM courses WHERE status = "published" AND deleted = false
               AND ($level = NONE OR level = $level)
               AND string::lowercase(string::join(' ', title, description, short_description, slug))
                   CONTAINS $keyword"#,
        )
        .bind(("level", level))
        .bind(("keyword", keyword))
        .await
    {
        Ok(res) => res,
        Err(e) => {
            error!(?e, "Failed to search courses");
            return Ok(responder.internal_server_error("Failed to search courses".to_string()));
        }
    };
    let courses: Vec<CourseOnClient> = match response.take(0) {
        Ok(v) => v,
        Err(e) => {
            error!(?e, "Failed to parse searched courses from db response");
            return Ok(responder.internal_server_error("Failed to search courses".to_string()));
        }
    };

    Ok(responder.ok(courses))
}

#[server(input = Json, output = Json, prefix = "/education", endpoint = "enroll")]
pub async fn enroll_course(course_id: String) -> Result<ApiResponse<String>, ServerFnError> {
    let (response_options, db, user) = match get_authenticated_user_and_context::<String>().await {
        Ok(ctx) => ctx,
        Err(e) => return Ok(e),
    };
    let responder = ServerResponse::new(response_options);

    let course_id: RecordId = match parse_record_id(&course_id, "course_id") {
        Ok(id) => id,
        Err(e) => return Ok(e),
    };

    let course: Option<Course> = match db.select(course_id.clone()).await {
        Ok(v) => v,
        Err(e) => {
            error!(?e, "Failed to fetch course");
            return Ok(responder.internal_server_error("Failed to fetch course".to_string()));
        }
    };
    let course = match course {
        Some(course) => course,
        None => return Ok(responder.not_found("Course not found".to_string())),
    };

    if course.deleted || course.status != CourseStatus::Published {
        return Ok(responder.not_found("Course not found".to_string()));
    }

    let mut existing_response = match db
        .query("SELECT id FROM enrolled WHERE in = $user_id AND out = $course_id LIMIT 1")
        .bind(("user_id", user.id.clone()))
        .bind(("course_id", course_id.clone()))
        .await
    {
        Ok(res) => res,
        Err(e) => {
            error!(?e, "Failed to check existing enrollment");
            return Ok(responder.internal_server_error("Failed to enroll in course".to_string()));
        }
    };
    let existing: Option<RelationId> = match existing_response.take(0) {
        Ok(v) => v,
        Err(e) => {
            error!(?e, "Failed to parse existing enrollment from db response");
            return Ok(responder.internal_server_error("Failed to enroll in course".to_string()));
        }
    };
    if existing.is_some() {
        return Ok(responder.conflict("Already enrolled in course".to_string()));
    }

    let enroll_query = r#"
        BEGIN TRANSACTION;
        RELATE $user_id -> enrolled -> $course_id SET enrolled_at = time::now(), progress_percent = 0, last_accessed_at = time::now();
        COMMIT TRANSACTION;
    "#;
    let enroll_result = db
        .query(enroll_query)
        .bind(("user_id", user.id.clone()))
        .bind(("course_id", course_id.clone()))
        .await;

    if let Err(err) = enroll_result {
        error!(?err, "Failed to enroll in course");
        return Ok(responder.conflict("Already enrolled in course".to_string()));
    }

    let _ = update_course_enrollment_count(&course_id, &db).await;
    invalidate_prefix::<Arc<Vec<EnrollmentProgress>>>(&format!("enrollments:{}", user.id.to_sql()))
        .await;

    Ok(responder.ok("Enrolled successfully".to_string()))
}

#[server(input = Json, output = Json, prefix = "/education", endpoint = "unenroll")]
pub async fn unenroll_course(course_id: String) -> Result<ApiResponse<String>, ServerFnError> {
    let (response_options, db, user) = match get_authenticated_user_and_context::<String>().await {
        Ok(ctx) => ctx,
        Err(e) => return Ok(e),
    };
    let responder = ServerResponse::new(response_options);

    let course_id: RecordId = match parse_record_id(&course_id, "course_id") {
        Ok(id) => id,
        Err(e) => return Ok(e),
    };

    let delete_query = "DELETE enrolled WHERE in = $user_id AND out = $course_id";
    match db
        .query(delete_query)
        .bind(("user_id", user.id.clone()))
        .bind(("course_id", course_id.clone()))
        .await
    {
        Ok(_) => {}
        Err(e) => {
            error!(?e, "Failed to unenroll from course");
            return Ok(
                responder.internal_server_error("Failed to unenroll from course".to_string())
            );
        }
    };

    let _ = update_course_enrollment_count(&course_id, &db).await;
    invalidate_prefix::<Arc<Vec<EnrollmentProgress>>>(&format!("enrollments:{}", user.id.to_sql()))
        .await;

    Ok(responder.ok("Unenrolled successfully".to_string()))
}

#[server(input = Json, output = Json, prefix = "/education", endpoint = "my-courses")]
pub async fn fetch_my_courses() -> Result<ApiResponse<Vec<EnrollmentProgress>>, ServerFnError> {
    load_enrollments(false).await
}

#[cfg(feature = "ssr")]
async fn load_enrollments(
    preview: bool,
) -> Result<ApiResponse<Vec<EnrollmentProgress>>, ServerFnError> {
    let (response_options, db, user) =
        match get_authenticated_user_and_context::<Vec<EnrollmentProgress>>().await {
            Ok(ctx) => ctx,
            Err(e) => return Ok(e),
        };
    let responder = ServerResponse::new(response_options);

    let cache_key = format!("enrollments:{}:{preview}", user.id.to_sql());
    if let Ok(Some(payload)) =
        cached::<Arc<Vec<EnrollmentProgress>>, _>(&cache_key, Duration::from_secs(30), async {
            Ok(None)
        })
        .await
    {
        return Ok(responder.ok((*payload).clone()));
    }

    let limit = if preview { "LIMIT 5" } else { "" };
    let mut response = match education_read(&db, async |db| {
        db.query(format!(
            "SELECT enrolled_at, progress_percent, last_accessed_at, out FROM enrolled
                 WHERE in = $user_id {limit} FETCH out"
        ))
        .bind(("user_id", user.id.clone()))
        .await
    })
    .await
    {
        Ok(res) => res,
        Err(e) => {
            error!(?e, "Failed to fetch enrolled courses");
            return Ok(
                responder.internal_server_error("Failed to fetch enrolled courses".to_string())
            );
        }
    };

    let rows: Vec<EnrolledWithCourse> = match response.take(0) {
        Ok(v) => v,
        Err(e) => {
            error!(?e, "Failed to parse enrolled courses from db response");
            return Ok(
                responder.internal_server_error("Failed to fetch enrolled courses".to_string())
            );
        }
    };
    let payload = rows
        .into_iter()
        .map(EnrollmentProgress::new)
        .collect::<Vec<_>>();

    put::<Arc<Vec<EnrollmentProgress>>>(
        &cache_key,
        Duration::from_secs(30),
        Arc::new(payload.clone()),
    )
    .await;
    Ok(responder.ok(payload))
}

#[server(input = Json, output = Json, prefix = "/education", endpoint = "complete-lesson")]
pub async fn complete_lesson(lesson_id: String) -> Result<ApiResponse<String>, ServerFnError> {
    let (response_options, db, user) = match get_authenticated_user_and_context::<String>().await {
        Ok(ctx) => ctx,
        Err(e) => return Ok(e),
    };
    let responder = ServerResponse::new(response_options);

    let lesson_id: RecordId = match parse_record_id(&lesson_id, "lesson_id") {
        Ok(id) => id,
        Err(e) => return Ok(e),
    };

    let lesson: Option<Lesson> = match db.select(lesson_id.clone()).await {
        Ok(v) => v,
        Err(e) => {
            error!(?e, "Failed to fetch lesson");
            return Ok(responder.internal_server_error("Failed to fetch lesson".to_string()));
        }
    };
    let lesson = match lesson {
        Some(lesson) if !lesson.deleted => lesson,
        None => return Ok(responder.not_found("Lesson not found".to_string())),
        _ => return Ok(responder.not_found("Lesson not found".to_string())),
    };

    let module: Option<Module> = match db.select(lesson.module.clone()).await {
        Ok(v) => v,
        Err(e) => {
            error!(?e, "Failed to fetch lesson module");
            return Ok(responder.internal_server_error("Failed to fetch module".to_string()));
        }
    };
    let module = match module {
        Some(module) if !module.deleted => module,
        None => return Ok(responder.not_found("Module not found".to_string())),
        _ => return Ok(responder.not_found("Module not found".to_string())),
    };

    let course_id = module.course.clone();
    let mut enrolled_response = match db
        .query("SELECT id FROM enrolled WHERE in = $user_id AND out = $course_id LIMIT 1")
        .bind(("user_id", user.id.clone()))
        .bind(("course_id", course_id.clone()))
        .await
    {
        Ok(res) => res,
        Err(e) => {
            error!(?e, "Failed to fetch enrollment");
            return Ok(
                responder.internal_server_error("Failed to complete lesson".to_string())
            );
        }
    };
    let enrolled: Option<RelationId> = match enrolled_response.take(0) {
        Ok(v) => v,
        Err(e) => {
            error!(?e, "Failed to parse enrollment from db response");
            return Ok(
                responder.internal_server_error("Failed to complete lesson".to_string())
            );
        }
    };
    let enrolled = match enrolled {
        Some(enrolled) => enrolled,
        None => {
            return Ok(responder.forbidden("You are not enrolled in this course".to_string()));
        }
    };

    let mut completed_response = match db
        .query("SELECT id FROM completed WHERE in = $user_id AND out = $lesson_id LIMIT 1")
        .bind(("user_id", user.id.clone()))
        .bind(("lesson_id", lesson_id.clone()))
        .await
    {
        Ok(res) => res,
        Err(e) => {
            error!(?e, "Failed to fetch completed lesson");
            return Ok(
                responder.internal_server_error("Failed to complete lesson".to_string())
            );
        }
    };
    let completed: Option<RelationId> = match completed_response.take(0) {
        Ok(v) => v,
        Err(e) => {
            error!(?e, "Failed to parse completed lesson from db response");
            return Ok(
                responder.internal_server_error("Failed to complete lesson".to_string())
            );
        }
    };

    if completed.is_none() {
        let relate_query =
            "RELATE $user_id -> completed -> $lesson_id SET completed_at = time::now()";
        match db
            .query(relate_query)
            .bind(("user_id", user.id.clone()))
            .bind(("lesson_id", lesson_id.clone()))
            .await
        {
            Ok(_) => {}
            Err(e) => {
                error!(?e, "Failed to mark lesson as completed");
                return Ok(responder.internal_server_error("Failed to complete lesson".to_string()));
            }
        };
    }

    let mut course_lessons_response = match db
        .query(
            "SELECT * FROM lessons WHERE module IN (SELECT VALUE id FROM modules WHERE course = $course_id AND deleted = false) AND deleted = false ORDER BY sort_order ASC",
        )
        .bind(("course_id", course_id.clone()))
        .await
    {
        Ok(res) => res,
        Err(e) => {
            error!(?e, "Failed to fetch course lessons");
            return Ok(
                responder.internal_server_error("Failed to complete lesson".to_string())
            );
        }
    };
    let course_lessons: Vec<Lesson> = match course_lessons_response.take(0) {
        Ok(v) => v,
        Err(e) => {
            error!(?e, "Failed to parse course lessons from db response");
            return Ok(
                responder.internal_server_error("Failed to complete lesson".to_string())
            );
        }
    };
    let total_lessons = course_lessons.len() as f32;

    let lesson_ids = course_lessons
        .iter()
        .map(|lesson| lesson.id.to_sql())
        .collect::<std::collections::HashSet<_>>();

    let mut completed_rows_response = match db
        .query("SELECT out FROM completed WHERE in = $user_id")
        .bind(("user_id", user.id.clone()))
        .await
    {
        Ok(res) => res,
        Err(e) => {
            error!(?e, "Failed to fetch completed lessons");
            return Ok(
                responder.internal_server_error("Failed to complete lesson".to_string())
            );
        }
    };
    let completed_rows: Vec<EnrolledWithLessonId> = match completed_rows_response.take(0) {
        Ok(v) => v,
        Err(e) => {
            error!(?e, "Failed to parse completed lessons from db response");
            return Ok(
                responder.internal_server_error("Failed to complete lesson".to_string())
            );
        }
    };
    let completed_lessons = completed_rows
        .into_iter()
        .filter(|row| lesson_ids.contains(&row.out.to_sql()))
        .count() as f32;

    let progress_percent = if total_lessons > 0.0 {
        (completed_lessons / total_lessons) * 100.0
    } else {
        0.0
    };

    let last_accessed_at: Datetime = Utc::now().into();
    let completed_at: Option<Datetime> = if progress_percent >= 100.0 {
        Some(Utc::now().into())
    } else {
        None
    };
    match db
        .query("UPDATE ONLY $enrollment_id MERGE $record")
        .bind(("enrollment_id", enrolled.id.clone()))
        .bind((
            "record",
            merge_without_none_fields(EnrollmentUpdate {
                progress_percent,
                last_accessed_at,
                completed_at,
            }),
        ))
        .await
    {
        Ok(_) => {}
        Err(e) => {
            error!(?e, "Failed to update enrollment progress");
            return Ok(responder.internal_server_error("Failed to complete lesson".to_string()));
        }
    };

    if progress_percent >= 100.0 {
        let mut cert_response = match db
            .query(
                "SELECT id FROM certificates WHERE user = $user_id AND course = $course_id LIMIT 1",
            )
            .bind(("user_id", user.id.clone()))
            .bind(("course_id", course_id.clone()))
            .await
        {
            Ok(res) => res,
            Err(e) => {
                error!(?e, "Failed to fetch existing certificate");
                return Ok(
                    responder.internal_server_error("Failed to complete lesson".to_string())
                );
            }
        };
        let existing_cert: Option<RelationId> = match cert_response.take(0) {
            Ok(v) => v,
            Err(e) => {
                error!(?e, "Failed to parse certificate from db response");
                return Ok(
                    responder.internal_server_error("Failed to complete lesson".to_string())
                );
            }
        };
        if existing_cert.is_none() {
            let cert_number = generate_token();
            match db
                .query("CREATE certificates CONTENT { user: $user_id, course: $course_id, certificate_number: $cert_number, issued_at: time::now() }")
                .bind(("user_id", user.id.clone()))
                .bind(("course_id", course_id.clone()))
                .bind(("cert_number", cert_number))
                .await
            {
                Ok(_) => {},
                Err(e) => {
                    error!(?e, "Failed to create certificate");
                    return Ok(
                        responder.internal_server_error("Failed to complete lesson".to_string())
                    );
                }
            };
        }
    }

    let _ = bump_streak(&user.id, &db).await;
    let _ = check_and_award_achievements(&user.id, &db).await;
    invalidate_prefix::<Arc<Vec<EnrollmentProgress>>>(&format!("enrollments:{}", user.id.to_sql()))
        .await;

    Ok(responder.ok("Lesson marked as completed".to_string()))
}

#[server(input = Json, output = Json, prefix = "/education", endpoint = "progress")]
pub async fn fetch_course_progress(
    course_id: String,
) -> Result<ApiResponse<EnrollmentProgress>, ServerFnError> {
    let (response_options, db, user) =
        match get_authenticated_user_and_context::<EnrollmentProgress>().await {
            Ok(ctx) => ctx,
            Err(e) => return Ok(e),
        };
    let responder = ServerResponse::new(response_options);

    let course_id: RecordId = match parse_record_id(&course_id, "course_id") {
        Ok(id) => id,
        Err(e) => return Ok(e),
    };

    let mut response = match db
        .query("SELECT enrolled_at, progress_percent, last_accessed_at, out FROM enrolled WHERE in = $user_id AND out = $course_id FETCH out")
        .bind(("user_id", user.id.clone()))
        .bind(("course_id", course_id.clone()))
        .await
    {
        Ok(res) => res,
        Err(e) => {
            error!(?e, "Failed to fetch course progress");
            return Ok(
                responder.internal_server_error("Failed to fetch course progress".to_string())
            );
        }
    };
    let row: Option<EnrolledWithCourse> = match response.take(0) {
        Ok(v) => v,
        Err(e) => {
            error!(?e, "Failed to parse course progress from db response");
            return Ok(
                responder.internal_server_error("Failed to fetch course progress".to_string())
            );
        }
    };

    let row = match row {
        Some(row) => row,
        None => return Ok(responder.not_found("Enrollment not found".to_string())),
    };

    Ok(responder.ok(EnrollmentProgress::new(row)))
}

#[server(input = Json, output = Json, prefix = "/education/educator", endpoint = "courses")]
pub async fn fetch_educator_courses() -> Result<ApiResponse<Vec<CourseOnClient>>, ServerFnError> {
    let (response_options, db, user) =
        match get_authenticated_user_and_context::<Vec<CourseOnClient>>().await {
            Ok(ctx) => ctx,
            Err(e) => return Ok(e),
        };
    let responder = ServerResponse::new(response_options);

    if let Err(_) = is_educator_or_admin(&user) {
        return Ok(responder.unauthorized("Unauthorized".to_string()));
    }

    let mut response = match db
        .query("SELECT * FROM courses WHERE educator = $educator AND deleted = false")
        .bind(("educator", user.id.clone()))
        .await
    {
        Ok(res) => res,
        Err(e) => {
            error!(?e, "Failed to fetch educator courses");
            return Ok(
                responder.internal_server_error("Failed to fetch educator courses".to_string())
            );
        }
    };
    let courses: Vec<Course> = match response.take(0) {
        Ok(v) => v,
        Err(e) => {
            error!(?e, "Failed to parse educator courses from db response");
            return Ok(
                responder.internal_server_error("Failed to fetch educator courses".to_string())
            );
        }
    };

    let payload = courses
        .into_iter()
        .map(|course| CourseOnClient {
            id: course.id.to_sql(),
            title: course.title,
            slug: course.slug,
            short_description: course.short_description,
            level: course.level,
            thumbnail_url: course.thumbnail_url,
            video_url: course.video_url,
            duration_minutes: course.duration_minutes,
            lesson_count: course.lesson_count,
            enrollment_count: course.enrollment_count,
            educator_name: user.display_name.clone(),
        })
        .collect::<Vec<_>>();

    Ok(responder.ok(payload))
}

#[server(input = Json, output = Json, prefix = "/education/educator", endpoint = "courses-create")]
pub async fn create_course(
    create_course: CreateCourseInput,
) -> Result<ApiResponse<String>, ServerFnError> {
    let (response_options, db, user) = match get_authenticated_user_and_context::<String>().await {
        Ok(ctx) => ctx,
        Err(e) => return Ok(e),
    };
    let responder = ServerResponse::new(response_options);

    if let Err(_) = is_educator_or_admin(&user) {
        return Ok(responder.unauthorized("Unauthorized".to_string()));
    }

    let validation_result = create_course.validate();
    if let Err(err) = validation_result {
        let errors = err
            .iter()
            .map(|(field, msg)| format!("{field}: {msg}"))
            .collect::<Vec<_>>();
        error!(?errors);
        return Ok(responder.unprocessable_entity("Invalid course data".to_string()));
    }

    let track: RecordId = match parse_record_id(&create_course.track, "track") {
        Ok(id) => id,
        Err(e) => return Ok(e),
    };

    let now: Datetime = Utc::now().into();
    let record = CourseRecord {
        title: create_course.title,
        slug: create_course.slug,
        description: create_course.description,
        short_description: create_course.short_description,
        track,
        educator: user.id.clone(),
        level: create_course.level,
        status: CourseStatus::Draft,
        language: create_course.language,
        thumbnail_url: create_course.thumbnail_url,
        video_url: None,
        duration_minutes: 0,
        lesson_count: 0,
        enrollment_count: 0,
        created_at: now.clone(),
        updated_at: now,
        deleted: false,
    };

    let create_query = "CREATE ONLY courses CONTENT $course";
    let create_result = db.query(create_query).bind(("course", record)).await;
    if let Err(err) = create_result {
        error!(?err, "Failed to create course");
        return Ok(responder.internal_server_error("Failed to create course".to_string()));
    }

    invalidate_prefix::<Arc<Vec<CatalogEntry>>>("catalog:").await;
    Ok(responder.created("Course created".to_string()))
}

#[server(input = PatchJson, output = Json, prefix = "/education/educator", endpoint = "courses-update")]
pub async fn update_course(
    course_id: String,
    update: UpdateCourseInput,
) -> Result<ApiResponse<String>, ServerFnError> {
    let (response_options, db, user) = match get_authenticated_user_and_context::<String>().await {
        Ok(ctx) => ctx,
        Err(e) => return Ok(e),
    };
    let responder = ServerResponse::new(response_options);

    let course_id: RecordId = match parse_record_id(&course_id, "course_id") {
        Ok(id) => id,
        Err(e) => return Ok(e),
    };

    if let Err(_) = is_educator_or_admin(&user) {
        return Ok(responder.unauthorized("Unauthorized".to_string()));
    }

    if let Err(err) = update.validate() {
        let errors = err
            .iter()
            .map(|(field, msg)| format!("{field}: {msg}"))
            .collect::<Vec<_>>();
        error!(?errors);
        return Ok(responder.unprocessable_entity("Invalid course data".to_string()));
    }

    if let Err(_) = is_course_owner(&user, &course_id, &db).await {
        return Ok(responder.unauthorized("Unauthorized".to_string()));
    }

    let track = match update.track {
        Some(track_id) => Some(match parse_record_id(&track_id, "track") {
            Ok(id) => id,
            Err(e) => return Ok(e),
        }),
        None => None,
    };

    let record = UpdatedCourseRecord {
        title: update.title,
        slug: update.slug,
        description: update.description,
        short_description: update.short_description,
        track,
        level: update.level,
        status: update.status,
        language: update.language,
        thumbnail_url: update.thumbnail_url,
        video_url: None,
        duration_minutes: update.duration_minutes,
        updated_at: Utc::now().into(),
    };

    let update_query = "UPDATE ONLY $course_id MERGE $record";
    let update_result = db
        .query(update_query)
        .bind(("course_id", course_id))
        .bind(("record", merge_without_none_fields(record)))
        .await;

    if let Err(err) = update_result {
        error!(?err, "Failed to update course");
        return Ok(responder.internal_server_error("Failed to update course".to_string()));
    }

    invalidate_prefix::<Arc<Vec<CatalogEntry>>>("catalog:").await;
    invalidate_prefix::<Arc<CourseDetail>>("course:").await;
    Ok(responder.ok("Course updated".to_string()))
}

#[server(input = Json, output = Json, prefix = "/education/educator", endpoint = "courses-publish")]
pub async fn publish_course(course_id: String) -> Result<ApiResponse<String>, ServerFnError> {
    let (response_options, db, user) = match get_authenticated_user_and_context::<String>().await {
        Ok(ctx) => ctx,
        Err(e) => return Ok(e),
    };
    let responder = ServerResponse::new(response_options);

    let course_id: RecordId = match parse_record_id(&course_id, "course_id") {
        Ok(id) => id,
        Err(e) => return Ok(e),
    };

    if let Err(_) = is_educator_or_admin(&user) {
        return Ok(responder.unauthorized("Unauthorized".to_string()));
    }

    if let Err(_) = is_course_owner(&user, &course_id, &db).await {
        return Ok(responder.unauthorized("Unauthorized".to_string()));
    }

    let mut module_count_response = match db
        .query("SELECT count() AS count FROM modules WHERE course = $course_id AND deleted = false")
        .bind(("course_id", course_id.clone()))
        .await
    {
        Ok(res) => res,
        Err(e) => {
            error!(?e, "Failed to fetch module count for publish check");
            return Ok(
                responder.internal_server_error("Failed to publish course".to_string())
            );
        }
    };
    let module_counts: Vec<CountResult> = match module_count_response.take(0) {
        Ok(v) => v,
        Err(e) => {
            error!(?e, "Failed to parse module count from db response");
            return Ok(
                responder.internal_server_error("Failed to publish course".to_string())
            );
        }
    };
    let module_count = module_counts.first().map(|c| c.count).unwrap_or(0);
    if module_count == 0 {
        return Ok(responder.bad_request("Course must have at least one module".to_string()));
    }

    let mut lesson_count_response = match db
        .query(
            "SELECT count() AS count FROM lessons WHERE module IN (SELECT VALUE id FROM modules WHERE course = $course_id AND deleted = false) AND deleted = false",
        )
        .bind(("course_id", course_id.clone()))
        .await
    {
        Ok(res) => res,
        Err(e) => {
            error!(?e, "Failed to fetch lesson count for publish check");
            return Ok(
                responder.internal_server_error("Failed to publish course".to_string())
            );
        }
    };
    let lesson_counts: Vec<CountResult> = match lesson_count_response.take(0) {
        Ok(v) => v,
        Err(e) => {
            error!(?e, "Failed to parse lesson count from db response");
            return Ok(
                responder.internal_server_error("Failed to publish course".to_string())
            );
        }
    };
    let lesson_count = lesson_counts.first().map(|c| c.count).unwrap_or(0);
    if lesson_count == 0 {
        return Ok(responder.bad_request("Course must have at least one lesson".to_string()));
    }

    let update_query =
        "UPDATE ONLY $course_id SET status = \"published\", updated_at = time::now()";
    match db.query(update_query).bind(("course_id", course_id)).await {
        Ok(_) => {}
        Err(e) => {
            error!(?e, "Failed to publish course");
            return Ok(responder.internal_server_error("Failed to publish course".to_string()));
        }
    };

    invalidate_prefix::<Arc<Vec<CatalogEntry>>>("catalog:").await;
    invalidate_prefix::<Arc<CourseDetail>>("course:").await;
    Ok(responder.ok("Course published".to_string()))
}

#[server(input = Json, output = Json, prefix = "/education/educator", endpoint = "modules-create")]
pub async fn create_module(
    create_module: CreateModuleInput,
) -> Result<ApiResponse<String>, ServerFnError> {
    let (response_options, db, user) = match get_authenticated_user_and_context::<String>().await {
        Ok(ctx) => ctx,
        Err(e) => return Ok(e),
    };
    let responder = ServerResponse::new(response_options);

    if let Err(_) = is_educator_or_admin(&user) {
        return Ok(responder.unauthorized("Unauthorized".to_string()));
    }

    if let Err(err) = create_module.validate() {
        let errors = err
            .iter()
            .map(|(field, msg)| format!("{field}: {msg}"))
            .collect::<Vec<_>>();
        error!(?errors);
        return Ok(responder.unprocessable_entity("Invalid module data".to_string()));
    }

    let course_id: RecordId = match parse_record_id(&create_module.course, "course") {
        Ok(id) => id,
        Err(e) => return Ok(e),
    };

    if let Err(_) = is_course_owner(&user, &course_id, &db).await {
        return Ok(responder.unauthorized("Unauthorized".to_string()));
    }

    let now: Datetime = Utc::now().into();
    let record = ModuleRecord {
        title: create_module.title,
        course: course_id.clone(),
        description: create_module.description,
        sort_order: create_module.sort_order.unwrap_or(0),
        created_at: now.clone(),
        updated_at: now,
        deleted: false,
    };

    let create_query = "CREATE ONLY modules CONTENT $module";
    match db.query(create_query).bind(("module", record)).await {
        Ok(_) => {}
        Err(e) => {
            error!(?e, "Failed to create module");
            return Ok(responder.internal_server_error("Failed to create module".to_string()));
        }
    };

    invalidate_prefix::<Arc<CourseDetail>>("course:").await;
    Ok(responder.created("Module created".to_string()))
}

#[server(input = PatchJson, output = Json, prefix = "/education/educator", endpoint = "modules-update")]
pub async fn update_module(
    module_id: String,
    update: UpdateModuleInput,
) -> Result<ApiResponse<String>, ServerFnError> {
    let (response_options, db, user) = match get_authenticated_user_and_context::<String>().await {
        Ok(ctx) => ctx,
        Err(e) => return Ok(e),
    };
    let responder = ServerResponse::new(response_options);

    if let Err(_) = is_educator_or_admin(&user) {
        return Ok(responder.unauthorized("Unauthorized".to_string()));
    }

    if let Err(err) = update.validate() {
        let errors = err
            .iter()
            .map(|(field, msg)| format!("{field}: {msg}"))
            .collect::<Vec<_>>();
        error!(?errors);
        return Ok(responder.unprocessable_entity("Invalid module data".to_string()));
    }

    let module_id: RecordId = match parse_record_id(&module_id, "module_id") {
        Ok(id) => id,
        Err(e) => return Ok(e),
    };

    let module: Option<Module> = match db.select(module_id.clone()).await {
        Ok(v) => v,
        Err(e) => {
            error!(?e, "Failed to fetch module");
            return Ok(responder.internal_server_error("Failed to fetch module".to_string()));
        }
    };
    let module = match module {
        Some(module) if !module.deleted => module,
        _ => return Ok(responder.not_found("Module not found".to_string())),
    };

    if let Err(_) = is_course_owner(&user, &module.course, &db).await {
        return Ok(responder.unauthorized("Unauthorized".to_string()));
    }

    let record = UpdatedModuleRecord {
        title: update.title,
        description: update.description,
        sort_order: update.sort_order,
        updated_at: Utc::now().into(),
    };

    let update_query = "UPDATE ONLY $module_id MERGE $record";
    match db
        .query(update_query)
        .bind(("module_id", module_id))
        .bind(("record", merge_without_none_fields(record)))
        .await
    {
        Ok(_) => {}
        Err(e) => {
            error!(?e, "Failed to update module");
            return Ok(responder.internal_server_error("Failed to update module".to_string()));
        }
    };

    invalidate_prefix::<Arc<CourseDetail>>("course:").await;
    Ok(responder.ok("Module updated".to_string()))
}

#[server(input = DeleteUrl, output = Json, prefix = "/education/educator", endpoint = "modules-delete")]
pub async fn delete_module(module_id: String) -> Result<ApiResponse<String>, ServerFnError> {
    let (response_options, db, user) = match get_authenticated_user_and_context::<String>().await {
        Ok(ctx) => ctx,
        Err(e) => return Ok(e),
    };
    let responder = ServerResponse::new(response_options);

    let module_id: RecordId = match parse_record_id(&module_id, "module_id") {
        Ok(id) => id,
        Err(e) => return Ok(e),
    };

    let module: Option<Module> = match db.select(module_id.clone()).await {
        Ok(v) => v,
        Err(e) => {
            error!(?e, "Failed to fetch module");
            return Ok(responder.internal_server_error("Failed to fetch module".to_string()));
        }
    };
    let module = match module {
        Some(module) if !module.deleted => module,
        _ => return Ok(responder.not_found("Module not found".to_string())),
    };

    if let Err(_) = is_course_owner(&user, &module.course, &db).await {
        return Ok(responder.unauthorized("Unauthorized".to_string()));
    }

    let update_query = "UPDATE ONLY $module_id SET deleted = true, updated_at = time::now()";
    match db.query(update_query).bind(("module_id", module_id)).await {
        Ok(_) => {}
        Err(e) => {
            error!(?e, "Failed to delete module");
            return Ok(responder.internal_server_error("Failed to delete module".to_string()));
        }
    };

    match db
        .query(
            "UPDATE lessons SET deleted = true, updated_at = time::now() WHERE module = $module_id",
        )
        .bind(("module_id", module.id.clone()))
        .await
    {
        Ok(_) => {}
        Err(e) => {
            error!(?e, "Failed to delete module lessons");
            return Ok(responder.internal_server_error("Failed to delete module".to_string()));
        }
    };

    let _ = update_course_lesson_count(&module.course, &db).await;

    invalidate_prefix::<Arc<CourseDetail>>("course:").await;
    Ok(responder.ok("Module deleted".to_string()))
}

#[server(input = Json, output = Json, prefix = "/education/educator", endpoint = "lessons-create")]
pub async fn create_lesson(
    create_lesson: CreateLessonInput,
) -> Result<ApiResponse<String>, ServerFnError> {
    let (response_options, db, user) = match get_authenticated_user_and_context::<String>().await {
        Ok(ctx) => ctx,
        Err(e) => return Ok(e),
    };
    let responder = ServerResponse::new(response_options);

    if let Err(_) = is_educator_or_admin(&user) {
        return Ok(responder.unauthorized("Unauthorized".to_string()));
    }

    if let Err(err) = create_lesson.validate() {
        let errors = err
            .iter()
            .map(|(field, msg)| format!("{field}: {msg}"))
            .collect::<Vec<_>>();
        error!(?errors);
        return Ok(responder.unprocessable_entity("Invalid lesson data".to_string()));
    }

    let module_id: RecordId = match parse_record_id(&create_lesson.module, "module") {
        Ok(id) => id,
        Err(e) => return Ok(e),
    };

    let module: Option<Module> = match db.select(module_id.clone()).await {
        Ok(v) => v,
        Err(e) => {
            error!(?e, "Failed to fetch module");
            return Ok(responder.internal_server_error("Failed to fetch module".to_string()));
        }
    };
    let module = match module {
        Some(module) if !module.deleted => module,
        _ => return Ok(responder.not_found("Module not found".to_string())),
    };

    if let Err(_) = is_course_owner(&user, &module.course, &db).await {
        return Ok(responder.unauthorized("Unauthorized".to_string()));
    }

    let now: Datetime = Utc::now().into();
    let record = LessonRecord {
        title: create_lesson.title,
        module: module_id.clone(),
        content_type: create_lesson.content_type,
        content: create_lesson.content,
        video_url: create_lesson.video_url,
        video_duration_seconds: create_lesson.video_duration_seconds,
        audio_url: create_lesson.audio_url,
        pdf_url: create_lesson.pdf_url,
        external_url: create_lesson.external_url,
        thumbnail_url: create_lesson.thumbnail_url,
        duration_minutes: create_lesson.duration_minutes.unwrap_or(5),
        sort_order: create_lesson.sort_order.unwrap_or(0),
        is_preview: create_lesson.is_preview.unwrap_or(false),
        created_at: now.clone(),
        updated_at: now,
        deleted: false,
    };

    let create_query = "CREATE ONLY lessons CONTENT $lesson";
    match db.query(create_query).bind(("lesson", record)).await {
        Ok(_) => {}
        Err(e) => {
            error!(?e, "Failed to create lesson");
            return Ok(responder.internal_server_error("Failed to create lesson".to_string()));
        }
    };

    let _ = update_course_lesson_count(&module.course, &db).await;

    invalidate_prefix::<Arc<LessonDetail>>("lesson:").await;
    invalidate_prefix::<Arc<CourseDetail>>("course:").await;
    Ok(responder.created("Lesson created".to_string()))
}

#[server(input = PatchJson, output = Json, prefix = "/education/educator", endpoint = "lessons-update")]
pub async fn update_lesson(
    lesson_id: String,
    update: UpdateLessonInput,
) -> Result<ApiResponse<String>, ServerFnError> {
    let (response_options, db, user) = match get_authenticated_user_and_context::<String>().await {
        Ok(ctx) => ctx,
        Err(e) => return Ok(e),
    };
    let responder = ServerResponse::new(response_options);

    if let Err(_) = is_educator_or_admin(&user) {
        return Ok(responder.unauthorized("Unauthorized".to_string()));
    }

    if let Err(err) = update.validate() {
        let errors = err
            .iter()
            .map(|(field, msg)| format!("{field}: {msg}"))
            .collect::<Vec<_>>();
        error!(?errors);
        return Ok(responder.unprocessable_entity("Invalid lesson data".to_string()));
    }

    let lesson_id: RecordId = match parse_record_id(&lesson_id, "lesson_id") {
        Ok(id) => id,
        Err(e) => return Ok(e),
    };

    let lesson: Option<Lesson> = match db.select(lesson_id.clone()).await {
        Ok(v) => v,
        Err(e) => {
            error!(?e, "Failed to fetch lesson");
            return Ok(responder.internal_server_error("Failed to fetch lesson".to_string()));
        }
    };
    let lesson = match lesson {
        Some(lesson) if !lesson.deleted => lesson,
        _ => return Ok(responder.not_found("Lesson not found".to_string())),
    };

    let module: Option<Module> = match db.select(lesson.module.clone()).await {
        Ok(v) => v,
        Err(e) => {
            error!(?e, "Failed to fetch lesson module");
            return Ok(responder.internal_server_error("Failed to fetch module".to_string()));
        }
    };
    let module = match module {
        Some(module) if !module.deleted => module,
        _ => return Ok(responder.not_found("Module not found".to_string())),
    };

    if let Err(_) = is_course_owner(&user, &module.course, &db).await {
        return Ok(responder.unauthorized("Unauthorized".to_string()));
    }

    let record = UpdatedLessonRecord {
        title: update.title,
        content_type: update.content_type,
        content: update.content,
        video_url: update.video_url,
        video_duration_seconds: update.video_duration_seconds,
        audio_url: update.audio_url,
        pdf_url: update.pdf_url,
        external_url: update.external_url,
        thumbnail_url: update.thumbnail_url,
        duration_minutes: update.duration_minutes,
        sort_order: update.sort_order,
        is_preview: update.is_preview,
        updated_at: Utc::now().into(),
    };

    let update_query = "UPDATE ONLY $lesson_id MERGE $record";
    match db
        .query(update_query)
        .bind(("lesson_id", lesson_id))
        .bind(("record", merge_without_none_fields(record)))
        .await
    {
        Ok(_) => {}
        Err(e) => {
            error!(?e, "Failed to update lesson");
            return Ok(responder.internal_server_error("Failed to update lesson".to_string()));
        }
    };

    let _ = update_course_lesson_count(&module.course, &db).await;

    invalidate_prefix::<Arc<LessonDetail>>("lesson:").await;
    invalidate_prefix::<Arc<CourseDetail>>("course:").await;
    Ok(responder.ok("Lesson updated".to_string()))
}

#[server(input = DeleteUrl, output = Json, prefix = "/education/educator", endpoint = "lessons-delete")]
pub async fn delete_lesson(lesson_id: String) -> Result<ApiResponse<String>, ServerFnError> {
    let (response_options, db, user) = match get_authenticated_user_and_context::<String>().await {
        Ok(ctx) => ctx,
        Err(e) => return Ok(e),
    };
    let responder = ServerResponse::new(response_options);

    let lesson_id: RecordId = match parse_record_id(&lesson_id, "lesson_id") {
        Ok(id) => id,
        Err(e) => return Ok(e),
    };

    let lesson: Option<Lesson> = match db.select(lesson_id.clone()).await {
        Ok(v) => v,
        Err(e) => {
            error!(?e, "Failed to fetch lesson");
            return Ok(responder.internal_server_error("Failed to fetch lesson".to_string()));
        }
    };
    let lesson = match lesson {
        Some(lesson) if !lesson.deleted => lesson,
        _ => return Ok(responder.not_found("Lesson not found".to_string())),
    };

    let module: Option<Module> = match db.select(lesson.module.clone()).await {
        Ok(v) => v,
        Err(e) => {
            error!(?e, "Failed to fetch lesson module");
            return Ok(responder.internal_server_error("Failed to fetch module".to_string()));
        }
    };
    let module = match module {
        Some(module) if !module.deleted => module,
        _ => return Ok(responder.not_found("Module not found".to_string())),
    };

    if let Err(_) = is_course_owner(&user, &module.course, &db).await {
        return Ok(responder.unauthorized("Unauthorized".to_string()));
    }

    let update_query = "UPDATE ONLY $lesson_id SET deleted = true, updated_at = time::now()";
    match db.query(update_query).bind(("lesson_id", lesson_id)).await {
        Ok(_) => {}
        Err(e) => {
            error!(?e, "Failed to delete lesson");
            return Ok(responder.internal_server_error("Failed to delete lesson".to_string()));
        }
    };

    let _ = update_course_lesson_count(&module.course, &db).await;

    invalidate_prefix::<Arc<LessonDetail>>("lesson:").await;
    invalidate_prefix::<Arc<CourseDetail>>("course:").await;
    Ok(responder.ok("Lesson deleted".to_string()))
}
