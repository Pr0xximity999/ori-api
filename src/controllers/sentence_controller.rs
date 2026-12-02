use axum::{Extension, Json, http::StatusCode};
use log::error;
use sqlx::{MySql, Pool, query_as};

use crate::models::{sentence::Sentence};

pub async fn get_sentences(
    Extension(pool): Extension<Pool<MySql>>,
) -> Result<Json<Vec<Sentence>>, StatusCode> {
    // Query database
    let sentences = query_as!(Sentence, "SELECT * FROM sentences")
        .fetch_all(&pool)
        .await
        .map_err(|e| -> StatusCode {
            error!("Something went wrong while querying all sentences: {e}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    // Return data
    Ok(Json(sentences))
}
