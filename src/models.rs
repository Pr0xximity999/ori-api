use chrono::{DateTime, NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};


#[derive(Debug, Deserialize, Serialize, sqlx::FromRow)]
pub struct Sentence {
    pub id: String,
    pub sentence : String
}

#[derive(Deserialize, Serialize, sqlx::FromRow)]
pub struct Photo {
    pub id: String,
    pub title: String,
    pub url: String,
    pub description: String,
    pub taken_dt: NaiveDateTime
}
