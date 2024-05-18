extern crate walter_db;
extern crate walter_util;
use crate::route_auth::JWTAuthMiddleware;
// use axum::response::IntoResponse;
// use futures_util::TryFutureExt;
// use http::response::Builder;
use serde::{Deserialize, Serialize};
use serde_json::to_string;
use serde_json::{json, Value};
use std::collections::HashMap;
use walter_db::query_and_serializev2;
use walter_util::{convert_json_to_hashmap, process_payload, replace_placeholdersv2};
// use qr_code::bits::render::svg;
// use qr_code::QrCode;
// use qrcode::QrCode;
// use qrcode::render::svg::Color;
// use futures_util::future::try_future::TryFutureExt;
use crate::AppState;
// use axum::response::Response;
use axum::{
    extract::{Json, MatchedPath, Path, Query},
    http::{HeaderMap, Method, StatusCode, Uri},
    Extension,
};
// use axum_extra::extract::cookie::Cookie;
// use axum_extra::extract::cookie::SameSite;
use std::sync::Arc;

pub async fn not_found(
    method: Method,
    uri: Uri,
    payload: Option<Json<Value>>,
) -> (StatusCode, String) {
    // Check if the URI is favicon.ico
    if uri.path() == "/favicon.ico" {
        return (StatusCode::NO_CONTENT, String::new());
    }

    let wrapped_json = json!({
        "status": "error",
        "error": format!("No Route configured => {}", uri)
    });

    let body_json = process_payload(payload);

    eprintln!(
        "404 Missing Configuration => {}.{} {}",
        method.to_string().to_lowercase(),
        uri,
        body_json
    );

    (
        StatusCode::NOT_FOUND,
        serde_json::to_string(&wrapped_json).unwrap(),
    )
}

// pub async fn not_found(method: Method, uri: Uri, payload: Option<Json<Value>>) -> String {
//     if uri == "/favicon.ico" {

//     }
//     let wrapped_json = json!({
//         "status": "error",
//         "error": format!("No Route configured => {}",uri)
//     });
//     let body_json = process_payload(payload);
//     eprintln!("404 Missing Configuration => {}.{} {}",method.to_string().to_lowercase(), uri, body_json);
//     // println!("body: {}", );
//     serde_json::to_string(&wrapped_json).unwrap()
// }

// fn insert_json_into_map(json_value: &Value) -> HashMap<String, String> {
//     match json_value.as_object() {
//         Some(map) => map
//             .iter()
//             .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
//             .collect(),
//         None => HashMap::new(),
//     }
// }

// fn insert_json_into_map(json_object: &Value) -> HashMap<String, String> {
//     let data: HashMap<String, String> = match json_object.as_object() {
//         Some(map) => map
//             .iter()
//             .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
//             .collect(),
//         None => HashMap::new(),
//     };
//     return data;
// }

// fn insert_json_into_map(json_object: &Value) -> HashMap<String, String> {
//     if let Value::Object(obj) = json_object {
//         obj.iter()
//             .filter_map(|(key, value)| {
//                 if let Value::String(s) = value {
//                     println!("{} {}", key.clone(), s.clone());
//                     Some((key.clone(), s.clone()))
//                 } else {
//                     None
//                 }
//             })
//             .collect()
//     } else {
//         println!("No Object");
//         HashMap::new()
//     }
// }

pub async fn extract_path_params(
    app_state: Extension<Arc<AppState>>,
    Extension(jwtauth): Extension<JWTAuthMiddleware>,
    Extension(matched_path): Extension<MatchedPath>,
    method: Method,
    uri: Uri,
    Path(params): Path<HashMap<String, String>>,
    Query(query_params): Query<HashMap<String, String>>,
    payload: Option<Json<Value>>,
) -> String {
    let route_key = matched_path.as_str();
    tracing::info!("Authenticated Route {}", jwtauth.redis_data);
    // Add ':' prefix to the path keys in the HashMap
    let path_params: HashMap<_, _> = params
        .into_iter()
        .map(|(k, v)| (format!(":{}", k), v))
        .collect();
    // let path = uri.path().to_string();

    let body_json = process_payload(payload);

    // tracing::info!("**** {} {:?} {:?} {}", route_key, &query_params, &path_params, body_json);

    let mut all_params = convert_json_to_hashmap(&body_json);
    all_params.extend(query_params);
    all_params.extend(path_params);

    tracing::info!("[auth] all params: {:?}", &all_params);

    let lookup_key = format!("{}.{}", method.to_string().to_lowercase(), &route_key);

    let role_access = format!(
        "Roles.{}..{}",
        method.to_string().to_lowercase(),
        &route_key
    );
    if app_state.env.global_map.contains_key(&role_access) {
        let roles = app_state.env.global_map.get(&role_access);
        let allowed_roles: Vec<&str> = roles
            .map(|s| s.trim())
            .unwrap_or_default()
            .split(',')
            .map(|s| s.trim())
            .collect();
        tracing::info!("[auth] allowed roles {:?}", &allowed_roles);

        let json_str = &jwtauth.redis_data;
        let json_value: Value = serde_json::from_str(json_str).unwrap();

        let hm = json_value
            .as_object()
            .unwrap()
            .iter()
            .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
            .collect::<HashMap<String, String>>();

        tracing::info!("[auth] session data {:?}", &hm);
        let user_role = format!(
            "{}",
            hm.get("ROLES")
                .map_or_else(|| "-".to_string(), |v| v.to_string())
        );
        tracing::info!("[auth] all_params {:?}", &user_role);
        let role_exists = allowed_roles.contains(&user_role.as_str());
        if role_exists {
            // tracing::info!("cfgd roles: {:?} current {:?}", allowed_roles, &user_fields) ;
            all_params.extend(hm);
        } else {
            let wrapped_json = json!({
                "status": "fail",
                "result": "access denied",
            });
            tracing::error!(
                "[authenticated] Required Roles: {:?} current role {:?}",
                allowed_roles,
                &hm["ROLES"]
            );
            return serde_json::to_string(&wrapped_json).unwrap();
        }
    }

    let sql_stmt = app_state.env.global_map.get(&lookup_key);
    let content = sql_stmt.unwrap(); //.trim_matches('"').to_string();
                                     // tracing::info!("^^^^ sql [{:?}]", content);
    let stmt = match replace_placeholdersv2(&content, &all_params, '@') {
        Ok(content) => content,
        Err(_error) => {
            let wrapped_json = json!({
                "status": "error",
                "error": format!("SQL Error> {:?} {:?}", content, &all_params)
            });
            tracing::error!("{:?}", wrapped_json);
            serde_json::to_string(&wrapped_json).unwrap()
        }
    };

    let mut q_response = WrappedResponse {
        status: "ok".to_string(),
        result: vec![],
    };
    let _s = match query_and_serializev2(&app_state.pool, &stmt).await {
        Ok(result) => {
            q_response.result = result;
        }
        Err(err) => {
            q_response.status = "error".to_string();
            q_response.result = vec![serde_json::Value::String(err.to_string())];
            tracing::error!("{:?}", q_response);
        }
    };
    if q_response.status == "ok" {
        let child_lookup_key = format!("{}.{}_", method.to_string().to_lowercase(), &route_key);
        if let Some(sql_stmt_child) = app_state.env.global_map.get(&child_lookup_key) {
            tracing::warn!(
                "1Experimental Implemented in RUST Executing Child SQL {:?}",
                sql_stmt_child
            );
            match process_child_sql(
                sql_stmt_child,
                &mut q_response.result,
                &all_params,
                &app_state,
            )
            .await
            {
                Ok(res) => {
                    let wrapped_json_with_child = json!({"status": "ok","result": res });
                    serde_json::to_string(&wrapped_json_with_child).unwrap()
                }
                Err(_) => {
                    format!("{:?}", q_response)
                }
            };
        }
    }
    let json_string = to_string(&q_response).expect("Failed to serialize to JSON");
    tracing::info!("*> {}", json_string);
    format!("{}", json_string)
}

#[derive(Debug, Serialize, Deserialize)]
struct WrappedResponse {
    status: String,
    result: Vec<Value>,
}

pub async fn extract_path_params_noauth(
    app_state: Extension<Arc<AppState>>,
    Extension(matched_path): Extension<MatchedPath>,
    method: Method,
    uri: Uri,
    Path(params): Path<HashMap<String, String>>,
    Query(query_params): Query<HashMap<String, String>>,
    payload: Option<Json<Value>>,
) -> String {
    tracing::info!("************* NOAUTH");
    let route_key = matched_path.as_str();
    // Add ':' prefix to the path keys in the HashMap
    // tracing::info!("**route_key {}", &route_key) ;
    let path_params: HashMap<_, _> = params
        .into_iter()
        .map(|(k, v)| (format!(":{}", k), v))
        .collect();
    // let path = uri.path().to_string();

    let body_json = process_payload(payload);

    // tracing::info!("{} {:?} {:?} {}", route_key, &query_params, &path_params, body_json);

    let mut all_params = convert_json_to_hashmap(&body_json);
    all_params.extend(query_params);
    all_params.extend(path_params);

    // tracing::info!("all params: {:?}", &all_params);

    let lookup_key = format!("{}.{}", method.to_string().to_lowercase(), &route_key);

    let sql_stmt = app_state.env.global_map.get(&lookup_key);
    let content = sql_stmt.unwrap(); //.trim_matches('"').to_string();
    tracing::info!("sql [{:?}]", content);
    tracing::info!("params: {:?}", &all_params);
    let stmt = match replace_placeholdersv2(&content, &all_params, '@') {
        Ok(content) => content,
        Err(_error) => {
            let wrapped_json = json!({
                "status": "error",
                "error": format!("SQL Error> {:?} {:?}", content, &all_params)
            });
            tracing::error!("{:?}", wrapped_json);
            serde_json::to_string(&wrapped_json).unwrap()
        }
    };

    let mut q_response = WrappedResponse {
        status: "ok".to_string(),
        result: vec![],
    };
    let _s = match query_and_serializev2(&app_state.pool, &stmt).await {
        Ok(result) => {
            q_response.result = result;
        }
        Err(err) => {
            q_response.status = "error".to_string();
            q_response.result = vec![serde_json::Value::String(err.to_string())];
            tracing::error!("{:?}", q_response);
        }
    };
    if q_response.status == "ok" {
        let child_lookup_key = format!("{}.{}_", method.to_string().to_lowercase(), &route_key);
        if let Some(sql_stmt_child) = app_state.env.global_map.get(&child_lookup_key) {
            tracing::warn!(
                "2Experimental Implemented in RUST Executing Child SQL {:?}",
                sql_stmt_child
            );
            match process_child_sql(
                sql_stmt_child,
                &mut q_response.result,
                &all_params,
                &app_state,
            )
            .await
            {
                Ok(res) => {
                    let wrapped_json_with_child = json!({"status": "ok","result": res });
                    serde_json::to_string(&wrapped_json_with_child).unwrap()
                }
                Err(err) => {
                    tracing::error!("*> {}", err.to_string());
                    format!("{:?}", q_response)
                }
            };
        }
    }
    let json_string = to_string(&q_response).expect("Failed to serialize to JSON");
    tracing::info!("No Child*> {}", json_string);
    format!("{}", json_string)
}

async fn process_child_sql(
    sql: &str,
    result: &mut Vec<Value>,
    all_params: &HashMap<String, String>,
    app_state: &Extension<Arc<AppState>>,
) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error + Send>> {
    let n = result.len(); //map_or(0, |arr| arr.len());
    for i in 0..n {
        println!("**{}", result[i]);
        let mut all_params_for_this_records = all_params.clone();
        all_params_for_this_records.extend(convert_json_to_hashmap(&result[i]));
        // add session values on top of all_params
        let stmt = match replace_placeholdersv2(sql, &all_params_for_this_records, '@') {
            Ok(content) => content,
            Err(_error) => {
                println!("Error occurred");
                break;
            }
        };
        println!("**TODO**{}", stmt);
        let _s = match query_and_serializev2(&app_state.pool, &stmt).await {
            Ok(cresult) => {
                result[i]["_D"] = serde_json::Value::Array(cresult);
                // result.clone()
            }
            Err(err) => {
                println!("Child Error occurred");
                let wrapped_json = json!({
                    "status": "error",
                    "error": err.to_string(),
                });
                tracing::error!("{:?}", wrapped_json);
            }
        };
    }
    println!("NOT HANDLED in RUST Executing Child SQL {:?}", sql);
    Ok(result.clone())
}

// pub async fn generate_qr_code(
//     headers: HeaderMap,
//     Path(params): Path<HashMap<String, String>>,
// ) -> String {
//     let host = headers
//         .get("Host")
//         .and_then(|value| value.to_str().ok())
//         .unwrap_or("example.com"); // Default if Host header is not present

//     // Add ':' prefix to the path keys in the HashMap
//     let path_params: HashMap<_, _> = params
//         .into_iter()
//         .map(|(k, v)| (format!(":{}", k), v))
//         .collect();

//     let scheme = headers
//         .get("X-Forwarded-Proto")
//         .and_then(|value| value.to_str().ok())
//         .unwrap_or("http"); // Default to http if not present

//     // tracing::info!("{:?}", scheme) ;

//     let url = format!(
//         "{}://{}/#/takequeue?{}",
//         scheme,
//         host,
//         &path_params.get(":sid").unwrap()
//     );

//     tracing::info!("{}", url);
//     // Generate the QR code
//     let code = QrCode::new(url).unwrap();
//     code.render::<qrcode::render::svg::Color>()
//         .build()
//         .to_string()
// }

// pub async fn debug_handler(app_state: Extension<Arc<AppState>>) -> String {
//     let json_array: Vec<_> = app_state
//         .env
//         .global_map
//         .iter()
//         .map(|(key, value)| json!({ "key": key, "value": value }))
//         .collect();
//     serde_json::to_string_pretty(&json_array).unwrap()
// }
