use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub struct Photo {
    pub id: String,
    pub title: String,
    pub url: String,
    pub description: Option<String>,
    pub taken_dt: NaiveDateTime,
}

#[derive(Deserialize, Serialize)]
pub struct PhotoCreate {
    pub title: String,
    pub url: String,
    pub description: Option<String>,
    pub taken_dt: NaiveDateTime
}
