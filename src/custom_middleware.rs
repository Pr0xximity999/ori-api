use std::{
    fmt::Write,
    net::{IpAddr, SocketAddr},
};

use axum::{
    body::Body,
    extract::{ConnectInfo, Request},
    middleware::Next,
    response::Response,
};
use log::info;

pub async fn log_request(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    req: Request,
    next: Next,
) -> Response {
    let (parts, body) = req.into_parts();
    let method = parts.method.clone();
    let endpoint = parts.uri.clone();
    let ip = addr.ip();

    // Grab body data from request
    let bytes = match axum::body::to_bytes(body, usize::MAX).await {
        Ok(val) => val,
        Err(e) => panic!("Error while byte-converting incoming request body: {e}"),
    };
    let body_json = String::from_utf8_lossy(&bytes);

    // Grab header values from request
    let mut headers = String::new();
    for (k, v) in parts.headers.iter() {
        let val = v.to_str().unwrap_or("unable to decode(non utf8)");
        let _ = writeln!(&mut headers, "\n    {k}:  {val}");
    }

    info!(
        "Incoming request:\n
  IP: {ip}\n
  Headers: {headers}
  Method: {method}\n
  Endpoint: {endpoint}\n
  Body: {body_json}");

    let req = Request::from_parts(parts, Body::from(bytes));
    next.run(req).await
}

pub async fn access_control(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    req: Request,
    next: Next,
) -> Response {
    // Grab the x-forwarded-for IP address if it exists and is a valid ip address, otherwise default
    // to the request IP
    let ip = match req.headers().get("x-forwarded-for") {
        Some(v) => match v.to_str().ok().unwrap().parse::<IpAddr>() {
            Ok(v) => v,
            Err(_) => addr.ip(),
        },
        None => addr.ip(),
    };

    let default_ip = addr.ip();
    info!("Local IP: {default_ip} IP: {ip}");

    next.run(req).await
}
