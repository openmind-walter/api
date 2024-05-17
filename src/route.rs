use std::sync::Arc;

use axum::{
    middleware,
    routing::{get, post},
    Router,
};

use crate::{
    handler_auth::{
        get_me_handler,
        health_checker_handler,
        login_user_handler,
        logout_handler,
        proxy_handler,
        refresh_access_token_handler, // login_uuid_handler
    },
    jwt_auth::auth,
    AppState,
};

pub fn create_router(app_state: Arc<AppState>) -> Router {
    let mut app = Router::new()
        .route("/api/healthchecker", get(health_checker_handler))
        .route("/v1/api/adminLogin", post(login_user_handler))
        .route(
            "/v1/api/refresh",
            post(refresh_access_token_handler)
                .route_layer(middleware::from_fn_with_state(app_state.clone(), auth)),
        )
        .route(
            "/api/users/me",
            get(get_me_handler)
                .route_layer(middleware::from_fn_with_state(app_state.clone(), auth)),
        )
        .with_state(app_state.clone());

    app = app.route(
        "/v1/auth/*remaining",
        post(|req| {
            let prefix = "/v1/auth/".to_string();
            proxy_handler(axum::extract::State(app_state), (prefix, req))
        }),
    );

    return app;
}
