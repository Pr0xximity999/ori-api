use axum::{Extension, Json, extract::Path, http::StatusCode};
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

pub async fn get_photo(
    Extension(pool): Extension<Pool<MySql>>,
    Path(id): Path<Uuid>,
) -> Result<Json<Photo>, StatusCode> {
    // Query database
    let photo = query_as!(
        Photo,
        "SELECT id, title, url, description, taken_dt  FROM photos WHERE id = ?",
        &id
    )
    .fetch_one(&pool)
    .await
    .map_err(|e| {
        error!("Something went wrong while querying all photos: {e}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    return Ok(Json(photo));
}

pub async fn create_photo(
    Extension(pool): Extension<Pool<MySql>>,
    Json(new_photo): Json<PhotoCreate>,
) -> StatusCode {
    // Check input
    if new_photo.title.is_empty() || new_photo.url.is_empty() {
        error!("Tried adding a photo with empty title or url.");
        return StatusCode::OK;
    }

    if !new_photo.url.contains("ichor.ivorylotus.dev/album/") {
        error!("Tried adding a photo with a non ichor url.");
        return StatusCode::OK;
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

pub async fn edit_photo(
    Extension(pool): Extension<Pool<MySql>>,
    Path(id): Path<Uuid>,
    Json(new_photo): Json<Photo>,
) -> Result<StatusCode, StatusCode> {
    // Check if ID exists
    let photo_exists = sqlx::query_scalar::<_, u16>("SELECT COUNT(1) FROM photos WHERE id = ?")
        .bind(&id)
        .fetch_one(&pool)
        .await
        .map_err(|e| {
            error!("Failed to check if photo ID exists for deletion, somehow: {e}");
            StatusCode::CREATED
        })?;

    if photo_exists != 1 {
        error!("Photo does NOT exist!!!!");
        return Ok(StatusCode::CREATED);
    }

    // Check input
    if new_photo.title.is_empty() || new_photo.url.is_empty() {
        error!("Tried adding a photo with empty title or url.");
        return Ok(StatusCode::CREATED);
    }

    if !new_photo.url.contains("ichor.ivorylotus.dev/album/") {
        error!("Tried adding a photo with a non ichor url.");
        return Ok(StatusCode::CREATED);
    }

    // Update database
    let _ = sqlx::query!(
        "UPDATE photos 
        SET title = ?, url = ?, description = ?, taken_dt = ?
        WHERE id = ?;",
        new_photo.title,
        new_photo.url,
        new_photo.description,
        new_photo.taken_dt,
        new_photo.id,
    )
    .execute(&pool)
    .await
    .map_err(|e| {
        error!("Failed to add photo to database: {e}");
        StatusCode::INTERNAL_SERVER_ERROR
    });

    Ok(StatusCode::OK)
}

pub async fn delete_photo(
    Extension(pool): Extension<Pool<MySql>>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    // Check if ID exists
    let photo_exists = sqlx::query_scalar::<_, u16>("SELECT COUNT(1) FROM photos WHERE id = ?")
        .bind(&id)
        .fetch_one(&pool)
        .await
        .map_err(|e| {
            error!("Failed to check if photo ID exists for deletion, somehow: {e}");
            StatusCode::CREATED
        })?;

    if photo_exists != 1 {
        error!("Photo does NOT exist!!!!");
        return Ok(StatusCode::CREATED);
    }

    // Delete photo!!!! (why would you do this)
    let _ = sqlx::query!("DELETE FROM photos WHERE id = ?;", &id)
        .execute(&pool)
        .await
        .map_err(|e| {
            error!("Failed to delete photo: {e}");
            StatusCode::INTERNAL_SERVER_ERROR
        });

    Ok(StatusCode::OK)
}
