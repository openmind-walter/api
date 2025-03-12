use axum::{
    middleware,
    routing::{get, post},
    Extension, Router,
};
use tower_http::cors::CorsLayer;
extern crate walter_db;
extern crate walter_util;

use crate::{
    handler_db::{extract_path_params, extract_path_params_noauth, not_found},
    route_auth::auth,
    AppState,
};

// use crate::Config;
// use lazy_static::lazy_static;
// type GlobalMap = IndexMap<String, String>;
// lazy_static! {
//     static ref global_map: GlobalMap = load_properties("PgSQLdef.properties");
// }

// use crate::{
//     // handler_db::{
//     //     not_found, query_and_serializev2, extract_path_params,
//     // },
//     jwt_auth::auth,
//     AppState,
// };

// use walter_db::query_and_serializev2;

// use serde_json::{ self };
// use std::collections::HashMap;
// use indexmap::IndexMap;
// use axum_client_ip::{InsecureClientIp, SecureClientIp, SecureClientIpSource};
use std::{collections::{HashMap, HashSet}, sync::Arc};
use tower_http::compression::CompressionLayer;
use tower_http::trace::{self, TraceLayer};
use tracing::Level;

pub fn create_router_db(app_state: Arc<AppState>) -> Router {
    let mut app = Router::new();
    // app = app
    //     .route("/_ip", get(handler_ip))
    //     .layer(SecureClientIpSource::ConnectInfo.into_extension());

    // app = app.route("/debug", get(debug_handler));

    // app = app.route("/api/:lid/qr/:sid", get(generate_qr_code));

    let global_map: HashMap<String, String> = app_state.env.global_map.iter()
        .map(|(key, value)| {
            let new_key = if key.starts_with('_') {
                key.trim_start_matches('_').to_string() // Remove "_" prefix
            } else {
                key.clone() // Keep unchanged
            };
            (new_key, value.clone()) // Store in new map
        })
        .collect();

    for (key, value) in global_map.iter() {
        println!("{} => {}", key, value);
        // if key.starts_with("login.") {
        //     let route_key = key.trim_start_matches("login.");
        //     tracing::info!("Auth Routes {:?} => {:?}", key, value);
        //     app = app.route(route_key, post(login_handler).with_state(app_state.clone())) ;
        //     continue ;
        // }
        if key.starts_with("Roles.get..") {
            continue;
        }
        if key.starts_with("Roles.post..") {
            continue;
        }
        if key.starts_with("get..") {
            continue;
        }
        if key.starts_with("post..") {
            continue;
        }
        if key.starts_with("get.") {
            let route_key = key.trim_start_matches("get.");
            let role_access = format!("Roles.get..{}", &route_key);

            let need_role_to_access = app_state.env.global_map.contains_key(&role_access);
            if need_role_to_access {
                tracing::info!("Protected Route: {:?} {:?}", route_key, role_access);
                app = app.route(
                    route_key,
                    get(extract_path_params)
                        .route_layer(middleware::from_fn_with_state(app_state.clone(), auth)),
                );
            } else {
                app = app.route(
                    route_key,
                    get(extract_path_params_noauth).with_state(app_state.clone()),
                );
            }
        } else if key.starts_with("post.") {
            let route_key = key.trim_start_matches("post.");
            let role_access = format!("Roles.post..{}", &route_key);
            let need_role_to_access = app_state.env.global_map.contains_key(&role_access);
            if need_role_to_access {
                app = app.route(
                    route_key,
                    post(extract_path_params)
                        .route_layer(middleware::from_fn_with_state(app_state.clone(), auth)),
                );
            } else {
                app = app.route(
                    route_key,
                    post(extract_path_params_noauth).with_state(app_state.clone()),
                );
            }
        }
    }
    let comression_layer: CompressionLayer = CompressionLayer::new()
        .br(true)
        .deflate(true)
        .gzip(true)
        .zstd(true);

    app = app
        .layer(Extension(app_state))
        .layer(comression_layer)
        .fallback(not_found);
    // .layer(PropagateHeaderLayer::new(HeaderName::from_static(
    //     "x-request-id",
    //   )))
    // .layer(SetRequestHeaderLayer::if_not_present(
    //         HeaderName::from_static("x-request-id"),
    //         |_req: &_| {
    //             let uuid = uuid::Uuid::new_v4();
    //             HeaderValue::from_str(uuid.to_string().as_str()).ok()
    //         },
    //    ));
    app.layer(CorsLayer::permissive()).layer(
        TraceLayer::new_for_http()
            .on_request(trace::DefaultOnRequest::new().level(Level::INFO))
            .make_span_with(trace::DefaultMakeSpan::new().level(Level::INFO))
            .on_response(trace::DefaultOnResponse::new().level(Level::INFO)),
    )
}

// Client IP - Tested
// http://localhost:3000/_ip
// async fn handler_ip(insecure_ip: InsecureClientIp, secure_ip: SecureClientIp) -> String {
//     format!("{insecure_ip:?} {secure_ip:?}")
// }

/*

https://github.com/kaleidawave/axum-shuttle-postgres-authentication-demo/blob/main/src/main.rs
https://www.shuttle.rs/blog/2023/12/06/using-axum-rust

use tower_http::services::{ServeDir, ServeFile};

// Serve Static File
fn init_router() -> Router {
    Router::new().nest_service(
         "/", ServeDir::new("dist")
        .not_found_service(ServeFile::new("dist/index.html")),
    )
}

use tower_http::services::ServeDir;
// Serve static dir
fn init_router() -> Router {
    Router::new()
        .nest_service("/", ServeDir::new("dist"))
}

// Middleware
use axum::{http::Request, middleware::Next};

async fn check_hello_world(
    req: Request,
    next: Next
) -> Result<Response, StatusCode> {
    // requires the http crate to get the header name
    if req.headers().get(CONTENT_TYPE).unwrap() != "application/json" {
        return Err(StatusCode::BAD_REQUEST);
    }

    Ok(next.run(req).await)
}

use axum::middleware::self;

fn init_router() -> Router {
    Router::new().route("/", get(hello_world)).layer(middleware::from_fn(check_hello_world))
}

use tower_http::compression::CompressionLayer;
use axum::{routing::get, Router};

fn init_router() -> Router {
    Router::new().route("/", get(hello_world)).layer(CompressionLayer::new)
}

use headers::ContentType;
use axum::{TypedHeader, headers::Origin}; // use this if on axum 0.6
use axum_extra::{TypedHeader, headers::Origin}; // use this if on axum 0.7

async fn my_function(
    TypedHeader(origin): TypedHeader<Origin>
) -> Result<ApiResponse, ApiError> {
    println!("{}", origin.hostname);

    // ... your code
}

async fn my_function(
    Form(form): Form<Submission>
) -> Result<ApiResponse, ApiError> {
    println!("{}", json.message);

    // ... your code
}
*/

// extern crate walter_util;
// extern crate walter_db;

// use walter_util::{
//     load_properties,
//     replace_placeholdersv2,
//     convert_json_to_hashmap,
//     process_payload,
// };

// use axum::{
//   Router,
//   Extension,
//   http::{ Uri, Method },
//   extract::{ MatchedPath, Path, Query,  Json},
//   routing::{get, post},
// };

// use serde_json::{json, Value};

// pub async fn not_found(method: Method, uri: Uri, payload: Option<Json<Value>>) -> String {
//     let wrapped_json = json!({
//         "status": "error",
//         "error": format!("No Route configured => {}",uri)
//     });
//     let body_json = process_payload(payload);
//     eprintln!("404 Missing Configuration => {}.{} {}",method.to_string().to_lowercase(), uri, body_json);
//     // println!("body: {}", );
//     serde_json::to_string(&wrapped_json).unwrap()
// }

// pub async fn extract_path_params(state: Extension<Arc<AppState>>, Extension(matched_path): Extension<MatchedPath>, method: Method, uri: Uri, Path(params): Path<HashMap<String, String>>, Query(query_params): Query<HashMap<String, String>>, payload: Option<Json<Value>>) -> String {
//     let route_key = matched_path.as_str();
//     // Add ':' prefix to the path keys in the HashMap
//     let path_params: HashMap<_, _> = params.into_iter().map(|(k, v)| (format!(":{}", k), v)).collect();
//     let path = uri.path().to_string();

//     println!("key: {:?}", route_key);
//     println!("path params: {:?}", &path_params);
//     println!("query params: {:?}", &query_params);

//     let body_json = process_payload(payload);
//     println!("body: {}", body_json);
//     let mut all_params = convert_json_to_hashmap(&body_json);
//     all_params.extend(query_params);
//     all_params.extend(path_params);

//     println!("all params: {:?}", &all_params);

//     let lookup_key = format!("{}.{}", method.to_string().to_lowercase(), &route_key);
//     let role_access = format!("Roles.{}..{}", method.to_string().to_lowercase(), &route_key);
//     let sql_stmt = global_map.get(&lookup_key);
//     if global_map.contains_key(&role_access) {
//         let roles = global_map.get(&role_access);
//         let values: Vec<&str> = roles.map(|s| &**s).unwrap_or_default().split(',').collect();
//         println!("Required Roles: {:?}", values) ;
//         //TODO Check if the JWT has the correct role
//     }
//     println!("{:?} {:?}", lookup_key, sql_stmt.unwrap()) ;
//     format!("Path Parameters: {:?} {:?} {:?} {:?}", all_params, path, route_key, sql_stmt);

//     let content = sql_stmt.unwrap();
//     let stmt = match replace_placeholdersv2(content, &all_params, '@') {
//         Ok(content) => content,
//         Err(_error) => {
//             println!("Error occurred");
//             "".to_string()
//         }
//     };

//     println!("SQL> {:}", stmt) ;

//     match query_and_serializev2(&state.pool, &stmt).await {
//         Ok(result) => {
//             let wrapped_json = json!({
//                 "status": "ok",
//                 "result": result,
//             });
//             // TODO Call Child
//             let child_lookup_key = format!("{}.{}_", method.to_string().to_lowercase(), &route_key);
//             println!("Child {:?}", child_lookup_key);
//             if let Some(sql_stmt_child) = global_map.get(&child_lookup_key){
//               println!("NOT HANDLED in RUST Executing Child SQL {:?}", sql_stmt_child);
//               // process_child_sql(sql_stmt_child, &mut wrapped_json, &all_params, &state);
//             }
//             serde_json::to_string(&wrapped_json).unwrap()
//         }
//         Err(err) => {
//             let wrapped_json = json!({
//                 "status": "error",
//                 "error": err.to_string(),
//             });
//             serde_json::to_string(&wrapped_json).unwrap()
//         }
//     }
// }

// // TODO Handle Child Queries
// // fn process_child_sql(sql: &str, data: &mut  serde_json::Value, all_params: &HashMap<String, String>, state: &Extension<Arc<AppState>>) {
// //     let n = data["result"].as_array().map_or(0, |arr| arr.len());
// //     println!("Total records {}", n);
// //     for i in 0..n {
// //         println!("**{}",&data["result"][i] );
// //         let mut all_params_for_this_records = all_params.clone();
// //         all_params_for_this_records.extend(convert_json_to_hashmap(&data["result"][i].clone()));
// //         // add session values on top of all_params
// //         let stmt = match replace_placeholdersv2(sql, &all_params_for_this_records, '@') {
// //             Ok(content) => content,
// //             Err(_error) => {
// //                 println!("Error occurred");
// //                 "".to_string()
// //             }
// //         };
// //         println!("**TODO**{}", stmt) ;
// //         // let _s = match query_and_serializev2_sync(&state.pool, &stmt) {
// //         //     Ok(result) => {
// //         //         let wrapped_json = json!({
// //         //             "status": "ok",
// //         //             "result": result,
// //         //         });
// //         //         data["result"][i]["_D"] = wrapped_json["result"].clone();
// //         //     }
// //         //     Err(_error) => {
// //         //         println!("Error occurred");
// //         //         "".to_string();
// //         //     }
// //         // };
// //     }
// //     println!("NOT HANDLED in RUST Executing Child SQL {:?}", sql);
// // }
