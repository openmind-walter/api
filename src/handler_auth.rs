use std::sync::Arc;

// use argon2::{password_hash::SaltString, Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use axum::{
    body::Body,
    extract::State,
    http::{header, HeaderMap, Request, Response, StatusCode},
    response::IntoResponse,
    Extension, Json,
};
use axum_extra::extract::{
    cookie::{Cookie, SameSite},
    CookieJar,
};
use http::Uri;
// use rand_core::OsRng;
use serde_json::json;

use crate::{
    jwt_auth::JWTAuthMiddleware,
    model::{LoginUserSchema, RegisterUserSchema, User},
    response::FilteredUser,
    token::{self, extract_token, TokenDetails},
    AppState,
};
use serde_json::Value;

use walter_db::query_and_serializev2;

//use deadpool_postgres::{Client, Pool, PoolError};
use redis::AsyncCommands;

pub async fn health_checker_handler() -> impl IntoResponse {
    const MESSAGE: &str = "JWT Access and Refresh Tokens";

    let json_response = serde_json::json!({
        "status": "success",
        "message": MESSAGE
    });

    Json(json_response)
}

// pub async fn register_user_handler(
//     State(data): State<Arc<AppState>>,
//     Json(body): Json<RegisterUserSchema>,
// ) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
//     // let user_exists: Option<bool> =
//     //     sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM users WHERE email = $1)")
//     //         .bind(body.email.to_owned().to_ascii_lowercase())
//     //         .fetch_one(&data.db)
//     //         .await
//     //         .map_err(|e| {
//     //             let error_response = serde_json::json!({
//     //                 "status": "fail",
//     //                 "message": format!("Database error: {}", e),
//     //             });
//     //             (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
//     //         })?;

//     // if let Some(exists) = user_exists {
//     //     if exists {
//     //         let error_response = serde_json::json!({
//     //             "status": "fail",
//     //             "message": "User with that email already exists",
//     //         });
//     //         return Err((StatusCode::CONFLICT, Json(error_response)));
//     //     }
//     // }

//     // let salt = SaltString::generate(&mut OsRng);
//     // let hashed_password = Argon2::default()
//     //     .hash_password(body.password.as_bytes(), &salt)
//     //     .map_err(|e| {
//     //         let error_response = serde_json::json!({
//     //             "status": "fail",
//     //             "message": format!("Error while hashing password: {}", e),
//     //         });
//     //         (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
//     //     })
//     //     .map(|hash| hash.to_string())?;

//     // let user = sqlx::query_as!(
//     //     User,
//     //     "INSERT INTO users (name,email,password) VALUES ($1, $2, $3) RETURNING *",
//     //     body.name.to_string(),
//     //     body.email.to_string().to_ascii_lowercase(),
//     //     hashed_password
//     // )
//     // .fetch_one(&data.db)
//     // .await
//     // .map_err(|e| {
//     //     let error_response = serde_json::json!({
//     //         "status": "fail",
//     //         "message": format!("Database error: {}", e),
//     //     });
//     //     (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
//     // })?;

//     let user = User { name: "walter".to_string(), ..Default::default() } ;
//     let user_response = serde_json::json!({"status": "success","data": serde_json::json!({
//         "user": filter_user_record(&user)
//     })});

//     Ok(Json(user_response))
// }

pub async fn login_user_handler(
    State(data): State<Arc<AppState>>,
    Json(body): Json<LoginUserSchema>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    let mut wrapped_json = json!({
        "status": "Fail",
        "error": "Unknown Problem"
    });

    // let stmt = format!("SELECT ID as USER_ID, Type as USER_ROLE FROM qupuser WHERE name = '{}'", &body.email.to_ascii_lowercase());
    let stmt = format!(
        "select * from doLogin ('{}', '{}')",
        &body.USERNAME, &body.PASSWORD
    );
    // let stmt = format!("SELECT id user_id, Type user_role, email user_email FROM qupuser WHERE email = '{}' and pwd = '{}'", &body.email.to_ascii_lowercase(), &body.password.to_ascii_lowercase());
    let user = match query_and_serializev2(&data.pool, &stmt).await {
        Ok(result) => {
            let result_json = json!({
                "status": "ok",
                "result": result,
            });
            result_json
        }
        Err(err) => {
            wrapped_json["error"] = serde_json::Value::String("err".to_string());
            tracing::error!(">> 500 query_and_serializev2 {:?}", &wrapped_json);
            return Err((StatusCode::INTERNAL_SERVER_ERROR, Json(wrapped_json)));
        }
    };
    let mut luser = None;
    if let Some(result_array) = user["result"].as_array() {
        if let Some(first_value) = result_array.get(0) {
            luser = result_array.get(0)
        } else {
            wrapped_json["error"] = serde_json::Value::String("Invalid Credentials".to_string());
            tracing::error!(">> 401 User NOT Found {:?}", &wrapped_json);
            return Err((StatusCode::UNAUTHORIZED, Json(wrapped_json)));
        }
    } else {
        wrapped_json["error"] = serde_json::Value::String("Invalid Credentials".to_string());
        tracing::error!(">> 401 Error in getting User {:?}", &wrapped_json);
        return Err((StatusCode::UNAUTHORIZED, Json(wrapped_json)));
    }

    // let id = luser.and_then(|user| user.get("ID").and_then(Value::as_str)).expect("U_NotSet").to_string();
    // let name = luser.and_then(|user| user.get("NAME").and_then(Value::as_str)).expect("N_NotSet").to_string();
    // let roles: Vec<String> = luser
    //     .and_then(|user| user.get("ROLES").map(Value::as_str))
    //     .flatten()
    //     .expect("R_NotSet")
    //     .split(',')
    //     .map(String::from)
    //     .collect();
    // // let roles: String = luser.and_then(|user| user.get("ROLES").and_then(Value::as_str)).expect("R_NotSet").to_string();
    // let permissions: Vec<String> = luser
    //     .and_then(|user| user.get("PERMISSIONS").map(Value::as_str))
    //     .flatten()
    //     .expect("P_NotSet")
    //     .split(',')
    //     .map(String::from)
    //     .collect();
    // // let permissions = luser.and_then(|user| user.get("PERMISSIONS").and_then(Value::as_str)).expect("P_NotSet").to_string();
    // let email = luser.and_then(|user| user.get("EMAIL").and_then(Value::as_str)).expect("E_NotSet").to_string();
    let user_id: Value = luser
        .and_then(|user| user.get("ID").cloned()) // Use cloned() to convert Option<&Value> to Option<Value>
        .unwrap_or_else(|| Value::String("U_NotSet".to_string())); // Provide a default value if None

    let user_fields = luser.unwrap().clone();
    let access_token_details = token::generate_jwt_token(
        // user_fields.clone(),
        user_id.clone(),
        data.env.access_token_max_age,
        data.env.access_token_private_key.to_owned(),
    )
    .unwrap();
    // println!("Generate using {:?}", access_token_details);

    let refresh_token_details = token::generate_jwt_token(
        user_id.clone(),
        data.env.refresh_token_max_age,
        data.env.refresh_token_private_key.to_owned(),
    )
    .unwrap();

    save_token_data_to_redis(
        &data,
        &access_token_details,
        &user_fields,
        data.env.access_token_max_age,
    )
    .await?;
    save_token_data_to_redis(
        &data,
        &refresh_token_details,
        &user_fields,
        data.env.refresh_token_max_age,
    )
    .await?;

    let access_cookie = Cookie::build((
        "access_token",
        access_token_details.token.clone().unwrap_or_default(),
    ))
    .path("/")
    .max_age(time::Duration::minutes(data.env.access_token_max_age * 60))
    .same_site(SameSite::Lax)
    .http_only(true);

    let s_user_id = format!("{}", user_id);
    let refresh_cookie = Cookie::build((
        s_user_id,
        refresh_token_details.token_uuid.to_string(), //.clone().unwrap_or_default(),
    ))
    .path("/")
    .max_age(time::Duration::minutes(data.env.refresh_token_max_age))
    // .same_site(SameSite::Lax)
    .same_site(SameSite::None)
    .secure(true)
    .http_only(true);

    // let logged_in_cookie = Cookie::build(("logged_in", "true"))
    //     .path("/")
    //     .max_age(time::Duration::minutes(data.env.access_token_max_age))
    //     .same_site(SameSite::Lax)
    //     .http_only(false);

    let mut response = Response::new(
        json!({"status": "success", "access_token": access_token_details.token.unwrap_or_default(),  "user_fields": user_fields}) //json!({"IS_ACTIVE": true})})
            .to_string(), // json!({"status": "success", "access_token": access_token_details.token.unwrap()})
                          //     .to_string(),
    );
    let mut headers = HeaderMap::new();
    headers.append(
        header::SET_COOKIE,
        access_cookie.to_string().parse().unwrap(),
    );
    headers.append(
        header::SET_COOKIE,
        refresh_cookie.to_string().parse().unwrap(),
    );
    // headers.append(
    //     header::SET_COOKIE,
    //     logged_in_cookie.to_string().parse().unwrap(),
    // );

    response.headers_mut().extend(headers);
    Ok(response)
}

pub async fn refresh_access_token_handler(
    cookie_jar: CookieJar,
    State(data): State<Arc<AppState>>,
    req: Request<axum::body::Body>,
    // ) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    for cookie in cookie_jar.iter() {
        tracing::info!("Received cookie: {}={}", cookie.name(), cookie.value());
    }

    let access_token = cookie_jar
        .get("access_token")
        .map(|cookie| cookie.value().to_string())
        .or_else(|| {
            req.headers()
                .get(header::AUTHORIZATION)
                .and_then(|auth_header| auth_header.to_str().ok())
                .and_then(|auth_value| {
                    if auth_value.starts_with("Bearer ") {
                        Some(auth_value[7..].to_owned())
                    } else {
                        None
                    }
                })
        });

    let message = "could not refresh access token";
    let mut wrapped_json = json!({
        "status": "Fail",
        "error": message.to_string()
    });
    let access_token = access_token.ok_or_else(|| {
        let error_response = serde_json::json!({
            "status": "fail",
            "message": message
        });
        tracing::error!("[refresh] error  access_token {:?}", &error_response);
        (StatusCode::UNAUTHORIZED, Json(error_response))
    });

    tracing::info!("Received access_token: {:?}", access_token);
    let refresh_token = extract_token(
        data.env.access_token_public_key.to_owned(),
        &access_token.unwrap(),
    )
    .unwrap();
    // match o_token {
    //     Ok(details) => {
    //         println!("Token details: {:?}", details);
    //         // details
    //     }
    //     Err(e) => {
    //         let error_response = serde_json::json!({
    //             "status": "fail",
    //             "message": message
    //         });
    //         eprintln!("Error verifying token: {:?}", e);
    //         // (StatusCode::UNAUTHORIZED, Json(error_response))
    //     }
    // };
    tracing::info!(
        "[refresh] access_token: {:?}",
        refresh_token.token_uuid.to_string()
    );

    // //TODO: USER ID from access token
    // let user_id = "\"IHeS\"";
    // let refresh_token = cookie_jar
    //     .get(user_id)
    //     .map(|cookie| cookie.value().to_string())
    //     .ok_or_else(|| {
    //         let error_response = serde_json::json!({
    //             "status": "fail",
    //             "message": message
    //         });
    //         tracing::error!(">> refresh_token error {:?}", &error_response);
    //         (StatusCode::FORBIDDEN, Json(error_response))
    //     })?;

    tracing::error!("1*** Refresh token found {:?}", refresh_token);
    // let refresh_token_details =
    //     match token::verify_jwt_token(data.env.refresh_token_public_key.to_owned(), &refresh_token)
    //     {
    //         Ok(token_details) => token_details,
    //         Err(e) => {
    //             let error_response = serde_json::json!({
    //                 "status": "fail",
    //                 "message": format_args!("{:?}", e)
    //             });
    //             tracing::error!(">> refresh_token details {:?}", &error_response);
    //             return Err((StatusCode::UNAUTHORIZED, Json(error_response)));
    //         }
    //     };
    // tracing::error!("2*** Refresh token not found");

    let mut redis_client = data
        .redis_client
        .get_multiplexed_async_connection()
        .await
        .map_err(|e| {
            let error_response = serde_json::json!({
                "status": "error",
                "message": format!("Redis error: {}", e),
            });
            tracing::error!(">> 500 redis client {:?}", &error_response);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
        })?;
    tracing::error!("3*** Refresh token not found");

    let redis_token_user_id = redis_client
        .get::<_, String>(refresh_token.token_uuid.to_string())
        .await
        .map_err(|_| {
            let error_response = serde_json::json!({
                "status": "error",
                "message": "Token is invalid or session has expired",
            });
            tracing::error!(
                ">> 401 Invalid token, session expired {:?}",
                &error_response
            );
            (StatusCode::UNAUTHORIZED, Json(error_response))
        })?;
    tracing::error!("4*** Refresh token not found");

    let user_id_uuid = &redis_token_user_id;

    let stmt = format!(
        "SELECT id user_id, Type as user_role, email user_email FROM qupuser WHERE id = '{}'",
        &user_id_uuid
    );
    tracing::error!("5*** Refresh token not found");
    let user = match query_and_serializev2(&data.pool, &stmt).await {
        Ok(result) => {
            let result_json = json!({
                "status": "ok",
                "result": result,
            });
            result_json
        }
        Err(err) => {
            wrapped_json["error"] = serde_json::Value::String("User Not Found?".to_string());
            tracing::error!(">> 500 query_and_serializev2 {:?}", &wrapped_json);
            return Err((StatusCode::INTERNAL_SERVER_ERROR, Json(wrapped_json)));
        }
    };
    tracing::error!("6*** Refresh token not found");
    let luser;
    if let Some(result_array) = user["result"].as_array() {
        if let Some(first_value) = result_array.get(0) {
            luser = result_array.get(0)
        } else {
            wrapped_json["error"] = serde_json::Value::String(
                "The user belonging to this token no longer exists".to_string(),
            );
            tracing::error!(">> 401 user for token not found {:?}", &wrapped_json);
            return Err((StatusCode::UNAUTHORIZED, Json(wrapped_json)));
        }
    } else {
        wrapped_json["error"] = serde_json::Value::String("Error Occurred".to_string());
        tracing::error!(">> 500 Error User Not Found ?? {:?}", &wrapped_json);
        return Err((StatusCode::INTERNAL_SERVER_ERROR, Json(wrapped_json)));
    }

    // let id = luser.and_then(|user| user.get("ID").and_then(Value::as_str)).expect("U_NotSet").to_string();
    // let name = luser.and_then(|user| user.get("NAME").and_then(Value::as_str)).expect("N_NotSet").to_string();
    // let roles: Vec<String> = luser
    //     .and_then(|user| user.get("ROLES").map(Value::as_str))
    //     .flatten()
    //     .expect("R_NotSet")
    //     .split(',')
    //     .map(String::from)
    //     .collect();
    // // let roles: String = luser.and_then(|user| user.get("ROLES").and_then(Value::as_str)).expect("R_NotSet").to_string();
    // let permissions: Vec<String> = luser
    //     .and_then(|user| user.get("PERMISSIONS").map(Value::as_str))
    //     .flatten()
    //     .expect("P_NotSet")
    //     .split(',')
    //     .map(String::from)
    //     .collect();
    // // let roles = luser.and_then(|user| user.get("ROLES").and_then(Value::as_str)).expect("R_NotSet").to_string();
    // // let permissions = luser.and_then(|user| user.get("PERMISSIONS").and_then(Value::as_str)).expect("P_NotSet").to_string();
    // let email = luser.and_then(|user| user.get("EMAIL").and_then(Value::as_str)).expect("E_NotSet").to_string();

    let user_id: Value = luser
        .and_then(|user| user.get("ID").cloned()) // Use cloned() to convert Option<&Value> to Option<Value>
        .unwrap_or_else(|| Value::String("U_NotSet".to_string())); // Provide a default value if None

    let user_fields = luser.unwrap().clone();
    let access_token_details = token::generate_jwt_token(
        user_id.clone(),
        data.env.access_token_max_age,
        data.env.access_token_private_key.to_owned(),
    )
    .unwrap();

    save_token_data_to_redis(
        &data,
        &access_token_details,
        &user_fields,
        data.env.access_token_max_age,
    )
    .await?;

    let access_cookie = Cookie::build((
        "access_token",
        access_token_details.token_uuid.to_string(), //.unwrap_or_default(),
    ))
    .path("/")
    .max_age(time::Duration::minutes(data.env.access_token_max_age * 60))
    .same_site(SameSite::Lax)
    .http_only(true);

    let logged_in_cookie = Cookie::build(("logged_in", "true"))
        .path("/")
        .max_age(time::Duration::minutes(data.env.access_token_max_age * 60))
        .same_site(SameSite::Lax)
        .http_only(false);

    let mut response = Response::new(
        json!({"status": "success", "access_token": access_token_details.token_uuid.to_string(),  "user_fields": user_fields}) //json!({"IS_ACTIVE": true}).to_string()})
            .to_string(),
    );
    let mut headers = HeaderMap::new();
    headers.append(
        header::SET_COOKIE,
        access_cookie.to_string().parse().unwrap(),
    );
    // headers.append(
    //     header::SET_COOKIE,
    //     logged_in_cookie.to_string().parse().unwrap(),
    // );

    response.headers_mut().extend(headers);
    Ok(response)
}

pub async fn logout_handler(
    cookie_jar: CookieJar,
    Extension(auth_guard): Extension<JWTAuthMiddleware>,
    State(data): State<Arc<AppState>>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    let message = "Token is invalid or session has expired";

    let user_id = "\"IHeS\"";
    let refresh_token = cookie_jar
        .get(user_id)
        .map(|cookie| cookie.value().to_string())
        .ok_or_else(|| {
            let error_response = serde_json::json!({
                "status": "fail",
                "message": message
            });
            tracing::error!(">> 403 logout {:?}", &error_response);
            (StatusCode::FORBIDDEN, Json(error_response))
        })?;

    // let refresh_token_details =
    //     match token::verify_jwt_token(data.env.refresh_token_public_key.to_owned(), &refresh_token)
    //     {
    //         Ok(token_details) => token_details,
    //         Err(e) => {
    //             let error_response = serde_json::json!({
    //                 "status": "fail",
    //                 "message": format_args!("{:?}", e)
    //             });
    //             tracing::error!(">> 401 logout {:?}", &error_response);
    //             return Err((StatusCode::UNAUTHORIZED, Json(error_response)));
    //         }
    //     };

    let mut redis_client = data
        .redis_client
        .get_multiplexed_async_connection()
        .await
        .map_err(|e| {
            let error_response = serde_json::json!({
                "status": "error",
                "message": format!("Redis error: {}", e),
            });
            tracing::error!(">> 500 redis connection {:?}", &error_response);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
        })?;

    redis_client
        .del(&[
            refresh_token,
            // auth_guard.access_token_uuid.to_string(),
        ])
        .await
        .map_err(|e| {
            let error_response = serde_json::json!({
                "status": "error",
                "message": format_args!("{:?}", e)
            });
            tracing::error!(">> 500 redis delete token {:?}", &error_response);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
        })?;

    let access_cookie = Cookie::build(("access_token", ""))
        .path("/")
        .max_age(time::Duration::minutes(-1))
        .same_site(SameSite::Lax)
        .http_only(true);
    let refresh_cookie = Cookie::build((user_id, ""))
        .path("/")
        .max_age(time::Duration::minutes(-1))
        .same_site(SameSite::None)
        .secure(true)
        .http_only(true);

    // let logged_in_cookie = Cookie::build(("logged_in", "true"))
    //     .path("/")
    //     .max_age(time::Duration::minutes(-1))
    //     .same_site(SameSite::Lax)
    //     .http_only(false);

    let mut headers = HeaderMap::new();
    headers.append(
        header::SET_COOKIE,
        access_cookie.to_string().parse().unwrap(),
    );
    headers.append(
        header::SET_COOKIE,
        refresh_cookie.to_string().parse().unwrap(),
    );
    // headers.append(
    //     header::SET_COOKIE,
    //     logged_in_cookie.to_string().parse().unwrap(),
    // );

    let mut response = Response::new(json!({"status": "success"}).to_string());
    response.headers_mut().extend(headers);
    Ok(response)
}

pub async fn get_me_handler(
    Extension(jwtauth): Extension<JWTAuthMiddleware>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    let json_response = serde_json::json!({
        "status":  "success",
        "data": serde_json::json!({
        "user_id": jwtauth.redis_data
        })
    });

    println!("JWT {:?}", jwtauth);
    Ok(Json(json_response))
}

// fn filter_user_record(user: &User) -> FilteredUser {
//     FilteredUser {
//         id: user.id.to_string(),
//         // email: user.email.to_owned(),
//         // name: user.name.to_owned(),
//         // photo: user.photo.to_owned(),
//         // role: user.role.to_owned(),
//         // verified: user.verified,
//         // createdAt: user.created_at.unwrap(),
//         // updatedAt: user.updated_at.unwrap(),
//     }
// }

// fn generate_token(
//     user_fields: Value,
//     max_age: i64,
//     private_key: String,
// ) -> Result<TokenDetails, (StatusCode, Json<serde_json::Value>)> {
//     token::generate_jwt_token(user_fields, max_age, private_key).map_err(|e| {
//         let error_response = serde_json::json!({
//             "status": "error",
//             "message": format!("error generating token: {}", e),
//         });
//         tracing::error!(">> 500 generate token {:?}", &error_response);
//         (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
//     })
// }

async fn save_token_data_to_redis(
    data: &Arc<AppState>,
    token_details: &TokenDetails,
    user_fields: &Value,
    max_age: i64,
) -> Result<(), (StatusCode, Json<serde_json::Value>)> {
    let mut redis_client = data
        .redis_client
        .get_multiplexed_async_connection()
        .await
        .map_err(|e| {
            let error_response = serde_json::json!({
                "status": "error",
                "message": format!("Redis error: {}", e),
            });
            tracing::error!(">> 500 redis connectivity failed {:?}", &error_response);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
        })?;
    // let user_details = user_fields; //serde_json::to_string(&token_details.user_fields).unwrap();
    tracing::info!(
        "*** Redis Store token {:?} {:?}",
        token_details.token_uuid.to_string(),
        user_fields
    );
    redis_client
        .set_ex(
            token_details.token_uuid.to_string(),
            user_fields.to_string(),
            (max_age * 60) as u64,
        )
        .await
        .map_err(|e| {
            let error_response = serde_json::json!({
                "status": "error",
                "message": format_args!("{}", e),
            });
            tracing::error!(">> 500 redis error {:?}", &error_response);
            (StatusCode::UNPROCESSABLE_ENTITY, Json(error_response))
        })?;
    tracing::info!(
        "*** SUCCESS Redis Store token {:?}",
        token_details.token_uuid.to_string()
    );
    Ok(())
}

// pub async fn login_uuid_handler(
//     State(data): State<Arc<AppState>>,
//     Json(body): Json<LoginUserSchema>,
// ) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
//     let mut wrapped_json = json!({
//         "status": "Fail",
//         "error": "Unknown Problem"
//     });
//     // let stmt = format!("SELECT ID as USER_ID, Type as USER_ROLE FROM qupuser WHERE name = '{}'", &body.email.to_ascii_lowercase());
//     // let stmt = format!("SELECT uid user_id, Type user_role, 'mobile@nowhere.com' user_email FROM DoLogin ( '{}' )", &body.password.to_ascii_lowercase());
//     let stmt = format!("select * from doLogin ('{}', '{}')", &body.USERNAME, &body.PASSWORD);
//     let user = match query_and_serializev2(&data.pool, &stmt).await {
//         Ok(result) => {
//             let result_json = json!({
//                 "status": "ok",
//                 "result": result,
//             });
//             result_json
//         }
//         Err(err) => {
//             wrapped_json["error"] = serde_json::Value::String("err".to_string());
//             tracing::error!(">> 500 query_and_serializev2 {:?}", &wrapped_json);
//             return Err((StatusCode::INTERNAL_SERVER_ERROR, Json(wrapped_json))) ;
//         }
//     };
//     let mut luser = None;
//     if let Some(result_array) = user["result"].as_array() {
//         if let Some(first_value) = result_array.get(0) {
//             luser = result_array.get(0)
//         } else {
//             wrapped_json["error"] = serde_json::Value::String("Invalid Credentials".to_string());
//             tracing::error!(">> 401 User NOT Found {:?}", &wrapped_json);
//             return Err((StatusCode::UNAUTHORIZED, Json(wrapped_json))) ;
//         }
//     } else {
//         wrapped_json["error"] = serde_json::Value::String("Invalid Credentials".to_string());
//         tracing::error!(">> 401 Error in getting User {:?}", &wrapped_json);
//         return Err((StatusCode::UNAUTHORIZED, Json(wrapped_json))) ;
//     }

//     let id = luser.and_then(|user| user.get("ID").and_then(Value::as_str)).expect("U_NotSet").to_string();
//     let roles: Vec<String> = luser
//     .and_then(|user| user.get("ROLES").map(Value::as_str))
//     .flatten()
//     .expect("R_NotSet")
//     .split(',')
//     .map(String::from)
//     .collect();
// // let roles: String = luser.and_then(|user| user.get("ROLES").and_then(Value::as_str)).expect("R_NotSet").to_string();
// let permissions: Vec<String> = luser
//     .and_then(|user| user.get("PERMISSIONS").map(Value::as_str))
//     .flatten()
//     .expect("P_NotSet")
//     .split(',')
//     .map(String::from)
//     .collect();
//     // let roles = luser.and_then(|user| user.get("ROLES").and_then(Value::as_str)).expect("R_NotSet").to_string();
//     // let permissions = luser.and_then(|user| user.get("PERMISSIONS").and_then(Value::as_str)).expect("P_NotSet").to_string();
//     let email = luser.and_then(|user| user.get("EMAIL").and_then(Value::as_str)).expect("E_NotSet").to_string();

//     let access_token_details: TokenDetails = generate_token(
//         id.to_owned(),
//         email.to_owned(),
//         roles.to_owned(),
//         permissions.to_owned(),
//         data.env.access_token_max_age,
//         data.env.access_token_private_key.to_owned(),
//     )?;
//     // // println!("Generate using {:?}", access_token_details);
//     // let refresh_token_details = generate_token(
//     //     user_id.to_owned(),
//     //     user_role.to_owned(),
//     //     user_email.to_owned(),
//     //     data.env.refresh_token_max_age,
//     //     data.env.refresh_token_private_key.to_owned(),
//     // )?;

//     // save_token_data_to_redis(&data, &access_token_details, data.env.access_token_max_age).await?;
//     // save_token_data_to_redis(
//     //     &data,
//     //     &refresh_token_details,
//     //     data.env.refresh_token_max_age,
//     // )
//     // .await?;

//     // let access_cookie = Cookie::build(
//     //     ("access_token",
//     //     access_token_details.token.clone().unwrap_or_default()),
//     // )
//     // .path("/")
//     // .max_age(time::Duration::minutes(data.env.access_token_max_age * 60))
//     // .same_site(SameSite::Lax)
//     // .http_only(true);

//     // let refresh_cookie = Cookie::build(
//     //     ("refresh_token",
//     //     refresh_token_details.token.unwrap_or_default()),
//     // )
//     // .path("/")
//     // .max_age(time::Duration::minutes(data.env.refresh_token_max_age * 60))
//     // .same_site(SameSite::Lax)
//     // .http_only(true);

//     let logged_in_cookie = Cookie::build(("logged_in", "true"))
//         .path("/")
//         .max_age(time::Duration::minutes(data.env.access_token_max_age * 60))
//         .same_site(SameSite::Lax)
//         .http_only(false);

//     let mut response = Response::new(
//         json!({"status": "success", "access_token": access_token_details.token.unwrap()})
//             .to_string(),
//     );
//     let mut headers = HeaderMap::new();
//     // headers.append(
//     //     header::SET_COOKIE,
//     //     access_cookie.to_string().parse().unwrap(),
//     // );
//     // headers.append(
//     //     header::SET_COOKIE,
//     //     refresh_cookie.to_string().parse().unwrap(),
//     // );
//     headers.append(
//         header::SET_COOKIE,
//         logged_in_cookie.to_string().parse().unwrap(),
//     );

//     response.headers_mut().extend(headers);
//     Ok(response)
// }

// pub async fn mqtt_handler(
//     Extension(jwtauth): Extension<JWTAuthMiddleware>,
// ) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
//     tracing::info!("MQTT Handler {:?}", jwtauth);
//     let json_response = serde_json::json!({
//         "status":  "success",
//         "data": serde_json::json!({
//             "user_id": jwtauth.user_fields
//         })
//     });
//     Ok(Json(json_response))
// }

// use axum::{
//     extract::{State},
//     http::{Request, Response, StatusCode, HeaderMap, HeaderValue},
//     response::IntoResponse,
//     routing::post,
//     Router,
// };
// use hyper::{Client, Uri};
// use std::convert::TryInto;
// use std::sync::Arc;
// use tower::ServiceExt; // for `oneshot`
// use axum::{
//     extract::{RequestParts, State},
//     http::{Request, Response, StatusCode},
//     response::IntoResponse,
//     routing::post,
//     Router,
// };
use reqwest::Client;

use axum::body::to_bytes;

// pub async fn login_proxy_handler(
//     State(state): State<Arc<AppState>>,
//     req: Request<axum::body::Body>,
// ) -> Result<Response<axum::body::Body>, StatusCode> {
//     let client = Client::builder()
//         .cookie_store(true) // Enable cookie store
//         .build()
//         .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

//     let headers = req.headers().clone();
//     // Extract the body
//     let body_bytes = to_bytes(req.into_body(), 1024)
//         .await
//         .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

//     // Build the request to forward
//     let login_service_url = format!("{}/login", "http://localhost:9000");
//     let proxy_req = client
//         .post(&login_service_url)
//         .headers(headers)
//         .body(body_bytes)
//         .send()
//         .await
//         .map_err(|_| StatusCode::BAD_GATEWAY)?;

//     // Extract the response parts
//     let status = proxy_req.status();
//     let headers = proxy_req.headers().clone();
//     let body = proxy_req
//         .bytes()
//         .await
//         .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

//     // Build the response
//     let mut response = Response::builder().status(status);

//     for (key, value) in headers.iter() {
//         response = response.header(key, value);
//     }

//     let response = response
//         .body(axum::body::Body::from(body))
//         .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

//     Ok(response)
// }

pub async fn proxy_handler(
    State(state): State<Arc<AppState>>,
    (prefix, req): (String, Request<axum::body::Body>),
) -> Result<Response<axum::body::Body>, StatusCode> {
    let uri = req.uri().clone();
    println!("{}", uri);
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
    let dest_url = format!("{}{}", "http://localhost:9000", &ep);
    println!("Destination URL {}", dest_url);
    let proxy_req = client
        .request(method, dest_url)
        // .post(&dest_url)
        .headers(headers)
        .body(body_bytes)
        .send()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;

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

    let response = response
        .body(axum::body::Body::from(body))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(response)
}
