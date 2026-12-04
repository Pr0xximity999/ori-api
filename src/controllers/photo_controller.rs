use axum::{Extension, Json, http::StatusCode, response::Response};
use log::{error, warn};
use sqlx::{MySql, Pool, query_as};
use uuid::Uuid;

use crate::models::photo::{Photo, PhotoCreate};

pub async fn get_photos(
    Extension(pool): Extension<Pool<MySql>>,
) -> Result<Json<Vec<Photo>>, StatusCode> {
    // Query database
    let photos = query_as!(
        Photo,
        "SELECT id, title, url, description, taken_dt  FROM photos"
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| {
        error!("Something went wrong while querying all photos: {e}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    // Return data
    Ok(Json(photos))
}

pub async fn create_photo(
    Extension(pool): Extension<Pool<MySql>>,
    Json(new_photo): Json<PhotoCreate>,
) -> StatusCode {
    // Check input
    if new_photo.title.is_empty() || new_photo.url.is_empty() {
        warn!("Tried adding a photo with empty title or url.");
        return StatusCode::CREATED;
    }

    if new_photo.url.contains("ichor.ivorylotus.dev/album/") {
        warn!("Tried adding a photo with a non ichor url.");
        return StatusCode::CREATED;
    }

    // Update database
    let _ = sqlx::query!(
        "INSERT INTO photos (id, title, url, description, taken_dt) 
        VALUES (?, ?, ?, ?, ?);",
        Uuid::new_v4(),
        new_photo.title,
        new_photo.url,
        new_photo.description,
        new_photo.taken_dt
    )
    .execute(&pool)
    .await
    .map_err(|e| {
        error!("Failed to add photo to database: {e}");
        StatusCode::INTERNAL_SERVER_ERROR
    });

    StatusCode::CREATED
}
