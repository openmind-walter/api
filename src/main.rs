mod config;
mod handler_db;
mod route_auth;
mod route_db;

use axum::extract::{MatchedPath, Request};
use axum::middleware::{self, Next};
use axum::response::IntoResponse;
use http::{HeaderValue, StatusCode};
use tower_http::cors::{AllowOrigin, CorsLayer};
// use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use config::Config;
use deadpool_postgres::{Manager, Pool};
use std::future::ready;
use std::process;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio_postgres::NoTls;

use axum::Router;
use axum::{
    http::{
        header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE},
        // HeaderValue,
        Method,
    },
    routing::get,
};
use dotenv::dotenv;
use route_auth::create_router;
use route_db::create_router_db;

// use lazy_static::lazy_static;
// use prometheus::HistogramOpts;
// use prometheus::HistogramVec;
// use prometheus::IntCounter;
// use prometheus::IntCounterVec;
// use prometheus::IntGauge;
// use prometheus::Opts;
// use prometheus::Registry;

// // https://blog.logrocket.com/using-prometheus-metrics-in-a-rust-web-service/
// lazy_static! {
//     pub static ref REGISTRY: Registry = Registry::new();
//     pub static ref INCOMING_REQUESTS: IntCounter =
//         IntCounter::new("incoming_requests", "Incoming Requests").expect("metric can be created");
//     pub static ref CONNECTED_CLIENTS: IntGauge =
//         IntGauge::new("connected_clients", "Connected Clients").expect("metric can be created");
//     pub static ref RESPONSE_CODE_COLLECTOR: IntCounterVec = IntCounterVec::new(
//         Opts::new("response_code", "Response Codes"),
//         &["env", "statuscode", "type"]
//     )
//     .expect("metric can be created");
//     pub static ref RESPONSE_TIME_COLLECTOR: HistogramVec = HistogramVec::new(
//         HistogramOpts::new("response_time", "Response Times"),
//         &["env"]
//     )
//     .expect("metric can be created");
// }

// fn register_custom_metrics() {
//     REGISTRY
//         .register(Box::new(INCOMING_REQUESTS.clone()))
//         .expect("collector can be registered");

//     REGISTRY
//         .register(Box::new(CONNECTED_CLIENTS.clone()))
//         .expect("collector can be registered");

//     REGISTRY
//         .register(Box::new(RESPONSE_CODE_COLLECTOR.clone()))
//         .expect("collector can be registered");

//     REGISTRY
//         .register(Box::new(RESPONSE_TIME_COLLECTOR.clone()))
//         .expect("collector can be registered");
// }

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
    env: Config,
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
    let pool_size: usize = 12; //env::var("POSTGRES_POOL_SIZE").ok().and_then(|value_str| value_str.parse::<usize>().ok()).unwrap_or(12);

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

    // let allowed_origins = config.allowed_origins.iter()
    // .map(|origin| origin.parse::<HeaderValue>().unwrap())
    // .collect::<Vec<_>>();

    let allowed_origins = config
        .allowed_origins
        .split(',')
        .map(|origin| origin.trim().parse::<HeaderValue>().unwrap())
        .collect::<Vec<_>>();

    let cors = CorsLayer::new()
        // .allow_origin(AllowOrigin::list([
        //     "http://localhost:4200".parse::<HeaderValue>().unwrap(),
        //     "http://localhost".parse::<HeaderValue>().unwrap(),
        //     "https://admin.aggregator.club"
        //         .parse::<HeaderValue>()
        //         .unwrap(),
        // ]))
        .allow_origin(AllowOrigin::list(allowed_origins))
        .allow_credentials(true) // Allow credentials
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([AUTHORIZATION, ACCEPT, CONTENT_TYPE]);

    let app_state = Arc::new(AppState {
        pool: pool,
        env: config.clone(),
    });

    let auth_routes = create_router(app_state.clone());

    let db_routes = create_router_db(app_state.clone());

    let app = Router::new()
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

// async fn metrics_handler() -> (StatusCode, String) {
//     INCOMING_REQUESTS.inc();
//     use prometheus::Encoder;
//     let encoder = prometheus::TextEncoder::new();

//     let mut buffer = Vec::new();
//     if let Err(e) = encoder.encode(&REGISTRY.gather(), &mut buffer) {
//         eprintln!("could not encode custom metrics: {}", e);
//     };
//     let mut res = match String::from_utf8(buffer.clone()) {
//         Ok(v) => v,
//         Err(e) => {
//             eprintln!("custom metrics could not be from_utf8'd: {}", e);
//             String::default()
//         }
//     };
//     buffer.clear();

//     let mut buffer = Vec::new();
//     if let Err(e) = encoder.encode(&prometheus::gather(), &mut buffer) {
//         eprintln!("could not encode prometheus metrics: {}", e);
//     };
//     let res_custom = match String::from_utf8(buffer.clone()) {
//         Ok(v) => v,
//         Err(e) => {
//             eprintln!("prometheus metrics could not be from_utf8'd: {}", e);
//             String::default()
//         }
//     };
//     buffer.clear();

//     res.push_str(&res_custom);
//     // Ok(res)
//     (StatusCode::OK, res_custom)
// }

// const ENVS: &'static [&'static str] = &["testing", "production"];

// async fn data_collector() {
//     let mut collect_interval = tokio::time::interval(Duration::from_millis(10));
//     loop {
//         collect_interval.tick().await;
//         let mut rng = thread_rng();
//         let response_time: f64 = rng.gen_range(0.001, 10.0);
//         let response_code: usize = rng.gen_range(100, 599);
//         let env_index: usize = rng.gen_range(0, 2);

//         track_status_code(response_code, ENVS.get(env_index).expect("exists"));
//         track_request_time(response_time, ENVS.get(env_index).expect("exists"))
//     }
// }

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
