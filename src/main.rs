mod config;
mod handler_db;
mod route_auth;
mod route_db;

use axum::body::Body;
use axum::extract::{MatchedPath, Request};
use axum::middleware::{self, Next};
use axum::response::IntoResponse;
use http::{HeaderName, HeaderValue};
// use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use config::Config;
use deadpool_postgres::{Manager, Pool};
use tower::ServiceBuilder;
use tower_http::set_header::SetResponseHeaderLayer;
use std::future::ready;
use std::process;
use std::sync::Arc;
use std::time::Instant;
use tokio_postgres::NoTls;

use reqwest::Client;

use axum::Router;
use axum::{
    http::{
        header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE},
        // HeaderValue,
        Method,
        StatusCode,
    },
    routing::get,
};
use dotenv::dotenv;
use route_auth::create_router;
use route_db::create_router_db;
use tower_http::cors::{AllowOrigin, CorsLayer};

// // https://blog.logrocket.com/using-prometheus-metrics-in-a-rust-web-service/

use metrics_exporter_prometheus::{Matcher, PrometheusBuilder, PrometheusHandle};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
fn metrics_app() -> Router {
    let recorder_handle = setup_metrics_recorder();
    Router::new().route("/metrics", get(move || ready(recorder_handle.render())))
}

async fn start_metrics_server() {
    let app = metrics_app();

    // NOTE: expose metrics endpoint on a different port
    let listener = tokio::net::TcpListener::bind("0.0.0.0:9090").await.unwrap();
    tracing::debug!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}

pub struct AppState {
    pool: Pool,
    pool_ro: Pool,
    env: Config,
    reqwest_client: Client
}

use std::net::SocketAddr;

async fn start_main_server() {
    dotenv().ok();

    // register_custom_metrics();

    let config = Config::init();
    println!("Config {:?}", config);

    // tracing_subscriber::fmt().with_target(true).compact().init();

    let database_url = config.database_url.to_owned(); //env::var("POSTGRES_URL").expect("POSTGRES_URL must be set.");
    println!("DatabaseURL {}", database_url);
    let pool_size: usize = 200; //env::var("POSTGRES_POOL_SIZE").ok().and_then(|value_str| value_str.parse::<usize>().ok()).unwrap_or(12);

    // TODO Exit if DB connection fails
    let manager = Manager::new(
        database_url
            .parse()
            .expect("Invalid database connection url"),
        NoTls,
    );
    let pool = Pool::builder(manager)
        .max_size(pool_size)
        .build()
        .expect("Failed to create pool");

    let client = match pool.get().await {
        Ok(conn) => {
            println!("✅Connection to the database is successful!");
            conn
        }
        Err(err) => {
            println!("🔥 Failed to connect to the database: {:?}", err);
            std::process::exit(1);
        }
    };
    drop(client); // Release Connection


    let mut pool_ro = pool.clone() ;
    let database_url_ro = config.database_url_ro.to_owned(); 
    if database_url_ro.is_empty() == false {
        println!("ReadOnly DatabaseURL {}", database_url_ro);
        let pool_size_ro: usize = 200; //env::var("POSTGRES_POOL_SIZE").ok().and_then(|value_str| value_str.parse::<usize>().ok()).unwrap_or(12);

        let manager_ro = Manager::new(
            database_url_ro
                .parse()
                .expect("Invalid database connection url"),
            NoTls,
        );
        pool_ro = Pool::builder(manager_ro)
            .max_size(pool_size_ro)
            .build()
            .expect("Failed to create pool for RO");

        let client = match pool_ro.get().await {
            Ok(conn) => {
                println!("✅Connection to the database is successful!");
                conn
            }
            Err(err) => {
                println!("🔥 Failed to connect to the database: {:?}", err);
                std::process::exit(1);
            }
        };
        drop(client); // Release Connection
    }

    let allowed_origins = config
        .allowed_origins
        .split(',')
        .map(|origin| origin.trim().parse::<HeaderValue>().unwrap())
        .collect::<Vec<_>>();

    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list(allowed_origins))
        .allow_credentials(true) // Allow credentials
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([
            AUTHORIZATION,
            ACCEPT,
            CONTENT_TYPE,
            HeaderName::from_static("refresh-token"),
        ]);

    let reqwest_client = Client::builder()
        .cookie_store(true)
        .build()
        .expect("Failed to build client");

    let app_state = Arc::new(AppState {
        pool: pool,
        pool_ro: pool_ro,
        env: config.clone(),
        reqwest_client
    });


    let auth_routes = create_router(app_state.clone());

    let db_routes = create_router_db(app_state.clone());

    let app = Router::new()
        // .layer(
        //     ServiceBuilder::new()
        //     .layer(SetResponseHeaderLayer::overriding(
        //         HeaderName::from_static("server"),
        //         HeaderValue::from_static("secure-server"), // Generic value or empty
        //     ))
        //     .layer(SetResponseHeaderLayer::overriding(
        //         HeaderName::from_static("x-content-type-options"),
        //         HeaderValue::from_static("nosniff"),
        //     ))
        //     .layer(SetResponseHeaderLayer::overriding(
        //         HeaderName::from_static("content-security-policy"),
        //         HeaderValue::from_static("default-src 'self'; script-src 'self'; style-src 'self';"),
        //     ))
        //     .layer(SetResponseHeaderLayer::overriding(
        //         HeaderName::from_static("strict-transport-security"),
        //         HeaderValue::from_static("max-age=31536000; includeSubDomains; preload"),
        //     ))
        //     .layer(SetResponseHeaderLayer::overriding(
        //         HeaderName::from_static("x-frame-options"),
        //         HeaderValue::from_static("DENY"),
        //     ))                
        //     // .layer(SetResponseHeaderLayer::overriding(HeaderName::from_static("Date"), HeaderValue::from_static("")))
        // )
        // .route("/h", get(print_headers))
        .route("/restart", get(exit_handler))
        // .route("/metrics", get(metrics_handler))
        .merge(auth_routes)
        .merge(db_routes)
        .layer(cors)
        .route_layer(middleware::from_fn(track_metrics));

    // tokio::task::spawn(data_collector());

    let ip_address = "0.0.0.0";
    let port = config.server_port;

    // Create a SocketAddr object
    let addr: SocketAddr = format!("{}:{}", ip_address, port)
        .parse()
        .expect("Invalid address format");

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    tracing::debug!("listening on {:?}", listener);
    println!("🚀 Server {}", addr);
    axum::serve(listener, app).await.unwrap()
}

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "handler_db=debug,walter_db=debug,api=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // The `/metrics` endpoint should not be publicly available. If behind a reverse proxy, this
    // can be achieved by rejecting requests to `/metrics`. In this example, a second server is
    // started on another port to expose `/metrics`.
    let (_main_server, _metrics_server) = tokio::join!(start_main_server(), start_metrics_server());
}

async fn exit_handler() -> () {
    println!("Restarting...");
    process::exit(0);
}

async fn print_headers(req: Request<Body>) -> impl IntoResponse {
    let headers = req.headers();

    println!("Received headers:");
    for (key, value) in headers.iter() {
        println!("{}: {:?}", key, value);
    }

    (StatusCode::OK, "Check console for headers")
}

fn setup_metrics_recorder() -> PrometheusHandle {
    const EXPONENTIAL_SECONDS: &[f64] = &[
        0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0,
    ];

    PrometheusBuilder::new()
        .set_buckets_for_metric(
            Matcher::Full("http_requests_duration_seconds".to_string()),
            EXPONENTIAL_SECONDS,
        )
        .unwrap()
        .install_recorder()
        .unwrap()
}

async fn track_metrics(req: Request, next: Next) -> impl IntoResponse {
    let start = Instant::now();
    let path = if let Some(matched_path) = req.extensions().get::<MatchedPath>() {
        matched_path.as_str().to_owned()
    } else {
        req.uri().path().to_owned()
    };
    let method = req.method().clone();

    let response = next.run(req).await;

    let latency = start.elapsed().as_secs_f64();
    let status = response.status().as_u16().to_string();

    let labels = [
        ("method", method.to_string()),
        ("path", path),
        ("status", status),
    ];

    metrics::counter!("http_requests_total", &labels).increment(1);
    metrics::histogram!("http_requests_duration_seconds", &labels).record(latency);

    response
}
