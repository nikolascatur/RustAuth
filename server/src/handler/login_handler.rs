use std::sync::Arc;

use auth_core::service::user_service::{self, UserService};
use axum::{extract::State, http::StatusCode, Json};

use crate::data::user::{LoginRequest, LoginResponse, ValidateUserRequest};

pub async fn login_handler(
    State(user_service): State<Arc<UserService>>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, (StatusCode, String)> {
    let request = &payload.into();
    let usr = user_service
        .login(request)
        .await
        .map_err(|err| err.to_string());

    return match usr {
        Ok(res) => Ok(LoginResponse(
            id = res.id,
            user_id = res.user_id,
            session_token = res.session_token,
            refresh_token = res.refresh_token,
            timeout = res.timeout,
        )),
        Err(err) => {}
    };
}

pub async fn validate_user_handler(
    State(user_service): State<Arc<UserService>>,
    Json(payload): Json<ValidateUserRequest>,
) {
    let user = user_service
        .is_user_exist(&payload.email)
        .await
        .map_err(|err| err.to_string());
}
