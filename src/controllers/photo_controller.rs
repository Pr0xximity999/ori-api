use axum::{
    Extension,
    http::StatusCode,
    response::Json,
};
use log::error;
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
) -> Result<StatusCode, StatusCode> {

    sqlx::query!(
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
        })?;

    Ok(StatusCode::CREATED)
}
