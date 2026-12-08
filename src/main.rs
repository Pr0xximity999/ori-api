use axum::{
    Extension, Router, extract::Path, http::{HeaderValue, Method, StatusCode, header, method}, middleware::{self}, response::{Html, IntoResponse, Response}, routing::{delete, get, post, put},
};
use dotenv::dotenv;
use log::{error, info};
use sqlx::mysql::MySqlPoolOptions;
use std::{env, net::SocketAddr};
use tokio::net::TcpListener;
use tower::ServiceBuilder;
use tower_http::cors::{AllowOrigin, CorsLayer};

const DEFAULT_PORT: u16 = 5483;

// File imports
mod controllers;
mod custom_middleware;
mod models;

use crate::controllers::{photo_controller, sentence_controller};

#[tokio::main]
async fn main() {
    // Init logging
    simple_logger::init_with_level(log::Level::Debug).unwrap();

    // Load env variables
    info!("Loading environment variables");
    dotenv().ok();
    let port = env::var("ORI_PORT")
        .ok()
        .and_then(|port| port.parse::<u16>().ok())
        .unwrap_or(DEFAULT_PORT);

    let db_url = env::var("DATABASE_URL").expect("Database url not set");

    let origin_str = env::var("ALLOW_ORIGIN").expect("CORS allow origin not set");
    let origin_str2 = env::var("ALLOW_ORIGIN2").expect("CORS allow origin not set");
    let origin_str3 = env::var("ALLOW_ORIGIN3").expect("CORS allow origin not set");

    // Create 2 copies with www. and just the apex domain
    let origin_str_1 = format!("https://www.{origin_str}");
    let origin_str_2 = format!("https://{origin_str}");
    let origin_str_3 = format!("http://{origin_str2}");
    let origin_str_4 = format!("http://{origin_str3}");

    //DB connection
    info!("Connecting to database with url: {db_url}");
    let pool = MySqlPoolOptions::new()
        .max_connections(10)
        .connect(&db_url)
        .await
        .unwrap_or_else(|e| {
            error!("Failed to connect to db: {e}");
            std::process::exit(1);
        });

    info!("Successfully connected to db!");

    // CORS middleware
    let origins: Vec<HeaderValue> = vec![
        origin_str_1.parse().unwrap(),
        origin_str_2.parse().unwrap(),
        origin_str_3.parse().unwrap(),
        origin_str_4.parse().unwrap(),
    ];

    let cors_layer = CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([Method::GET, Method::POST, Method::DELETE, Method::OPTIONS, Method::PUT])
        .allow_headers([header::CONTENT_TYPE]);

    // Load API
    info!("Configuring router");
    let addr = format!("0.0.0.0:{port}");

    let app = Router::new()
        .route("/photo/bye", delete(photo_controller::delete_photo))
        .route("/photo/hi", post(photo_controller::create_photo))
        .route("/photo/{id}", put(photo_controller::edit_photo))
        .layer(middleware::from_fn(custom_middleware::access_control))
        .route("/photo/all", get(photo_controller::get_photos))
        .route("/photo/{id}", get(photo_controller::get_photo))
        .route("/", get(|| code(Path(200))))
        .route("/code/{code}", get(code))
        .route("/zin/all", get(sentence_controller::get_sentences))
        .route("/john", get(john))
        .fallback(|| code(Path(404)))
        .layer(
            ServiceBuilder::new()
                .layer(middleware::from_fn(custom_middleware::log_request))
                .layer(cors_layer)
                .layer(Extension(pool)),
        );

    let listener: TcpListener = tokio::net::TcpListener::bind(addr.clone()).await.unwrap();
    info!("Successfully started listening on {addr}");

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .unwrap();
}

async fn code(Path(code): Path<u16>) -> Response {
    status_response(code)
}

fn status_response(code: u16) -> Response {
    let status = StatusCode::from_u16(200).unwrap();
    let body =
    Html(format!("<head>
        <meta property='og:type' content='website'>
        <meta property='og:title' content='Ori API!'>
        <meta property='og:description' content='Jarvis, show an embed with a status code {code} cate from the http.cat website'>
        <meta property='og:image' content='https://http.cat/images/{code}.jpg'>
        <meta property='og:image:width' content='400'>
        <meta property='og:image:height' content='400'>
    </head>
    <img src='https://http.cat/{code}'></img>
    "));

    (status, body).into_response()
}

async fn john() -> Response {
    let status = StatusCode::from_u16(200).unwrap();
    let body = Html(format!(
        "<head>
        <meta property='og:type' content='website'>
        <meta property='og:title' content='Ori API!'>
        <meta property='og:description' content='John'>
    </head>
    john"
    ));

    (status, body).into_response()
}
