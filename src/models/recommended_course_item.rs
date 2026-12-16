use serde::Deserialize;
use serde::Serialize;

use crate::models::education::EnrollmentProgress;
#[cfg(feature = "ssr")]
use crate::models::education::CourseOnClient;

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct RecommendedCourseItem {
    pub id: String,
    pub lesson_count: String,
    pub level: String,
    pub resource_title: String,
    pub resource_by: String,
    pub action_label: String,
    pub image_url: Option<String>,
}

impl RecommendedCourseItem {
    pub fn new(
        id: String,
        lesson_count: String,
        level: String,
        resource_title: String,
        resource_by: String,
        action_label: String,
        image_url: Option<String>,
    ) -> Self {
        Self {
            id,
            lesson_count,
            level,
            resource_title,
            resource_by,
            action_label,
            image_url,
        }
    }
}

impl RecommendedCourseItem {
    pub fn from_enrollment(progress: &EnrollmentProgress) -> Self {
        Self::new(
            progress.course_id.clone(),
            format!(
                "{}/{} lessons",
                progress.completed_lessons, progress.total_lessons
            ),
            "Enrolled".to_string(),
            progress.course_title.clone(),
            format!("{:.0}% complete", progress.progress_percent),
            "Continue Learning".to_string(),
            progress.thumbnail_url.clone(),
        )
    }

    #[cfg(feature = "ssr")]
    pub fn from_course(course: &CourseOnClient) -> Self {
        Self::new(
            course.id.clone(),
            format!("{} lessons", course.lesson_count),
            format!("{:?}", course.level),
            course.title.clone(),
            course.educator_name.clone(),
            "Start Course".to_string(),
            course.thumbnail_url.clone(),
        )
    }
}
