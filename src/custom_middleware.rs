use std::{
    env,
    fmt::Write,
    net::{IpAddr, SocketAddr},
};

use axum::{
    body::Body,
    extract::{ConnectInfo, Request},
    http::StatusCode,
    middleware::Next,
    response::Response,
};
use log::{info, warn};

pub async fn log_request(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    req: Request,
    next: Next,
) -> Response {
    let (parts, body) = req.into_parts();
    let method = parts.method.clone();
    let endpoint = parts.uri.clone();

    // Grab body data from request
    let bytes = match axum::body::to_bytes(body, usize::MAX).await {
        Ok(val) => val,
        Err(e) => panic!("Error while byte-converting incoming request body: {e}"),
    };

    if endpoint != "/favicon.ico" {
        // Grab the x-real-ip IP address if it exists and is a valid ip address, otherwise default
        // to the request IP
        let ip = match parts.headers.clone().get("x-real-ip") {
            Some(v) => match v.to_str().ok().unwrap().parse::<IpAddr>() {
                Ok(v) => v,
                Err(_) => addr.ip(),
            },
            None => addr.ip(),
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
  Method: {method}\n
  Endpoint: {endpoint}\n
  Body: {body_json}"
        );
    }
    let req = Request::from_parts(parts, Body::from(bytes));
    next.run(req).await
}

pub async fn access_control(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // Grab the x-real-ip IP address if it exists and is a valid ip address, otherwise default
    // to the request IP
    let ip = match req.headers().clone().get("x-real-ip") {
        Some(v) => match v.to_str().ok().unwrap().parse::<IpAddr>() {
            Ok(v) => v,
            Err(_) => addr.ip(),
        },
        None => addr.ip(),
    };
    let ip_try = ip.to_string();
    let ip_real = env::var("ALLOWED_IP")
            .ok()
            .unwrap_or_else(|| "impossible IP to have".to_string());

    warn!("IP value: [{ip_try}] attempts to access a restricted end point, [{ip_real}] only allowed");

    if ip_try != ip_real
    {
        warn!("[{ip}] was DENIED!!!");
        return Ok(crate::status_response(404));
    }

    warn!("[{ip}] was allowed! :3");
    Ok(next.run(req).await)
}
