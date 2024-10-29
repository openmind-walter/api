use std::sync::Arc;

use axum::{
    body::Body,
    extract::State,
    http::{Request, StatusCode},
    middleware::Next,
    response::IntoResponse,
    response::Response,
    routing::{get, post},
    Json, Router,
};
use axum_extra::extract::CookieJar;
use serde_json::json;
// use axum_extra::extract::cookie::CookieJar;
use axum::body::to_bytes;
use serde::{Deserialize, Serialize};

use crate::AppState;

// use axum_client_ip::{InsecureClientIp, SecureClientIp};

use ipgeolocate::{Locator, Service};

use country_parser;

async fn ip_handler(req: Request<Body>) -> String {
    // let forwarded = ForwardedFor::get_forwarded_for_ip(&req.headers());
    format!("Headers {:?}", req.headers());
    let ip = req.headers().get("x-real-ip").unwrap().to_str().unwrap();
    let service = Service::IpApi;
    let country_code = match Locator::get(ip, service).await {
        Ok(ip) => {
            println!(
                "{} - {} ({}) {} {} {:?}",
                ip.ip,
                ip.city,
                ip.country,
                ip.latitude,
                ip.longitude,
                country_parser::parse(&ip.country).unwrap()
            );
            country_parser::parse(&ip.country).unwrap().iso2
        }
        Err(error) => {
            println!("Error: {}", error);
            "Unknown"
        }
        .to_owned(),
    };
    let wrapped_json = json!({"status": "ok", "country": country_code});
    return serde_json::to_string(&wrapped_json).unwrap();
}

pub fn create_router(app_state: Arc<AppState>) -> Router {
    let app = Router::new().route("/v1/api/ip", get(ip_handler)).route(
        "/v1/api/auth/*remaining",
        post(|req| {
            let prefix = "/v1/api/auth/".to_string();
            proxy_handler(axum::extract::State(app_state), (prefix, req))
        }),
    );
    return app;
}

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub status: &'static str,
    pub message: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct JWTAuthMiddleware {
    pub redis_data: String,
}

use reqwest::Client;

pub async fn renew(
    // cookie_jar: CookieJar,
    State(app_state): State<Arc<AppState>>,
    mut req: Request<Body>,
    next: Next,
) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
    let dest_url = format!("{}{}", app_state.env.auth_service_url, "/renew");
    // println!("Destination URL {}", dest_url);

    // let client = Client::builder()
    //     .cookie_store(true) // Enable cookie store
    //     .build()
    //     .unwrap();

    // Build the request to forward
    let proxy_req = app_state.reqwest_client
        .post(dest_url)
        .headers(req.headers().clone())
        .send()
        .await
        .unwrap();

    // Extract the response parts
    let status = proxy_req.status();
    if status != StatusCode::OK {
        return Err((
            status,
            Json(ErrorResponse {
                status: "error",
                message: "access_token".to_owned(),
            }),
        ));
    }
    let body = proxy_req.bytes().await.unwrap();
    let session_data = String::from_utf8(body.to_vec()).unwrap();
    println!("renew session_data: {}", session_data);
    // req.extensions_mut().insert(JWTAuthMiddleware {
    //     redis_data: session_data,
    // });
    Ok(next.run(req).await)
}

pub async fn auth(
    // cookie_jar: CookieJar,
    State(app_state): State<Arc<AppState>>,
    mut req: Request<Body>,
    next: Next,
) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
    let dest_url = format!("{}{}", app_state.env.auth_service_url, "/validate");
    // println!("Destination URL {}", dest_url);

    let client = Client::builder()
        .cookie_store(true) // Enable cookie store
        .build()
        .unwrap();

    // Build the request to forward
    let proxy_req = client
        .post(dest_url)
        .headers(req.headers().clone())
        .send()
        .await
        .unwrap();

    // Extract the response parts
    let status = proxy_req.status();
    if status != StatusCode::OK {
        return Err((
            status,
            Json(ErrorResponse {
                status: "error",
                message: "access_token".to_owned(),
            }),
        ));
    }
    let body = proxy_req.bytes().await.unwrap();
    let session_data = String::from_utf8(body.to_vec()).unwrap();
    println!("session_data: {}", session_data);
    req.extensions_mut().insert(JWTAuthMiddleware {
        redis_data: session_data,
    });
    Ok(next.run(req).await)
}

// Login and Logout are handled thru proxy_handler
pub async fn proxy_handler(
    State(app_state): State<Arc<AppState>>,
    (prefix, req): (String, Request<axum::body::Body>),
) -> Result<Response<axum::body::Body>, StatusCode> {
    let uri = req.uri().clone();
    // println!("{}", uri);
    let root_path_len = prefix.len();
    let ep = &uri.path()[root_path_len - 1..];

    let client = Client::builder()
        .cookie_store(true) // Enable cookie store
        .build()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let headers = req.headers().clone();
    let method = req.method().clone();
    // Extract the body
    let body_bytes = to_bytes(req.into_body(), 1024)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Build the request to forward
    let dest_url = format!("{}{}", app_state.env.auth_service_url, &ep);
    // println!("Destination URL {}", dest_url);
    let proxy_req = client
        .request(method, dest_url)
        .headers(headers)
        .body(body_bytes)
        .send()
        .await
        .map_err(|_| StatusCode::BAD_REQUEST)?;

    // Extract the response parts
    let status = proxy_req.status();
    let headers = proxy_req.headers().clone();
    let body = proxy_req
        .bytes()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Build the response
    let mut response = Response::builder().status(status);

    for (key, value) in headers.iter() {
        response = response.header(key, value);
    }

    println!("BODY {:?}", body.clone());
    let response = response
        .body(axum::body::Body::from(body))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(response)
}
