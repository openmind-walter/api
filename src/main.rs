mod config;
mod handler_db;
mod route_auth;
mod route_db;

use http::HeaderValue;
use tower_http::cors::{AllowOrigin, CorsLayer};
// use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use config::Config;
use deadpool_postgres::{Manager, Pool};
use std::process;
use std::sync::Arc;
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

pub struct AppState {
    pool: Pool,
    env: Config,
}

use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    dotenv().ok();

    let config = Config::init();
    println!("Config {:?}", config);

    tracing_subscriber::fmt().with_target(true).compact().init();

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

    let debug_routes = Router::new().route("/restart", get(exit_handler));

    let auth_routes = create_router(app_state.clone());

    let db_routes = create_router_db(app_state.clone());

    let app = Router::new()
        .merge(debug_routes)
        .merge(auth_routes)
        .merge(db_routes)
        .layer(cors);

    println!("Curl Test is in test.sh");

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

async fn exit_handler() {
    println!("Restarting...");
    process::exit(0);
}
