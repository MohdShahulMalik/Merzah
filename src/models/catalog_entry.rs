use serde::Deserialize;
use serde::Serialize;
#[cfg(feature = "ssr")]
use surrealdb::types::SurrealValue;

use crate::models::education::CourseOnClient;

#[cfg_attr(feature = "ssr", derive(SurrealValue))]
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct CatalogEntry {
    pub track_id: String,
    pub track_name: String,
    pub course: CourseOnClient,
}

impl CatalogEntry {
    pub fn new(track_id: String, track_name: String, course: CourseOnClient) -> Self {
        Self {
            track_id,
            track_name,
            course,
        }
    }
}
