use axum::{
    Extension, Router,
    body::Body,
    extract::{ConnectInfo, Path, Request},
    http::{HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{Html, Json, Response},
    routing::get,
};
use dotenv::dotenv;
use log::{error, info};
use sqlx::{MySql, Pool, mysql::MySqlPoolOptions, query_as};
use std::{env, net::SocketAddr};
use tokio::net::TcpListener;
use tower::ServiceBuilder;
use tower_http::cors::CorsLayer;

use crate::models::{Photo, Sentence};
const DEFAULT_PORT: u16 = 5483;

// File imports
mod models;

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

    // Create 2 copies with www. and just the apex domain
    let origin_str_1 = format!("https://www.{origin_str}");
    let origin_str_2 = format!("https://{origin_str}");

    //DB connection
    info!("Connecting to database with url: {db_url}");
    let pool = match MySqlPoolOptions::new()
        .max_connections(10)
        .connect(&db_url)
        .await
    {
        Ok(pool) => {
            info!("Successfully connected to db!");
            pool
        }
        Err(e) => {
            error!("Failed to connect to db: {e}");
            std::process::exit(1);
        }
    };

    // CORS middleware
    let cors_layer = CorsLayer::new()
        .allow_origin(origin_str_1.parse::<HeaderValue>().unwrap())
        .allow_origin(origin_str_2.parse::<HeaderValue>().unwrap());

    // Load API
    info!("Configuring router");
    let addr = format!("0.0.0.0:{port}");

    let app = Router::new()
        .route("/", get(|| code(Path(200))))
        .route("/code/{code}", get(code))
        .route("/zin/all", get(sentence_all))
        .fallback(|| code(Path(404)))
        .layer(Extension(pool))
        .layer(middleware::from_fn(log_request))
        .layer(ServiceBuilder::new().layer(cors_layer));

    let listener: TcpListener = tokio::net::TcpListener::bind(addr.clone()).await.unwrap();
    info!("Successfully started listening on {addr}");

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .unwrap();
}

async fn log_request(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    req: Request,
    next: Next,
) -> Response {
    let method = req.method().clone();
    let endpoint = req.uri().clone();
    // let headers = req.headers().clone().keys();
    let ip = addr.ip();

    let (parts, body) = req.into_parts();

    let bytes = match axum::body::to_bytes(body, usize::MAX).await {
        Ok(val) => val,
        Err(e) => panic!("Error while byte-converting incoming request body: {e}"),
    };

    let body_json = String::from_utf8_lossy(&bytes);

    info!(
        "Incoming request:\n  IP: {ip}\n  Method: {method}\n  Endpoint: {endpoint}\n  Body: {body_json}\n"
    );

    let req = Request::from_parts(parts, Body::from(bytes));
    next.run(req).await
}

async fn code(Path(code): Path<u16>) -> Result<Html<String>, StatusCode> {
    let hypertext = format!("<head>
        <meta property='og:type' content='website'>
        <meta property='og:title' content='Ori API!'>
        <meta property='og:description' content='Jarvis, show an embed with a status code {code} cate from the http.cat website'>
        <meta property='og:image' content='https://http.cat/images/{code}.jpg'>
        <meta property='og:image:width' content='400'>
        <meta property='og:image:height' content='400'>
    </head>
    <img src='https://http.cat/{code}'></img>
    ");
    Ok(Html(hypertext))
}

async fn sentence_all(
    Extension(pool): Extension<Pool<MySql>>,
) -> Result<Json<Vec<Sentence>>, StatusCode> {
    // Query database
    let sentences = query_as!(Sentence, "SELECT * FROM sentences")
        .fetch_all(&pool)
        .await
        .map_err(error)?;

    // Return data
    Ok(Json(sentences))
}

async fn photos_all(
    Extension(pool): Extension<Pool<MySql>>
    ) -> Result<Json<Vec<Photo>>, StatusCode> {
    // Query database
    let photos = query_as!(Photo, "SELECT * FROM photos")
        .fetch_all(&pool)
        .await
        .map_err(|e| error!("Something went wrong while querying all photos: {e}"));

    // Return data
    Ok(Json(photos))
}
