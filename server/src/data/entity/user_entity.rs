use auth_core::model::{
    session::UserSession,
    users::{LoginUser, ValidateUser},
};

use crate::data::user::{LoginRequest, LoginResponse, ValidateUserRequest};

impl From<ValidateUserRequest> for ValidateUser {
    fn from(value: ValidateUserRequest) -> Self {
        ValidateUser { email: value.email }
    }
}

impl From<LoginRequest> for LoginUser {
    fn from(value: LoginRequest) -> Self {
        LoginUser {
            email: value.email,
            password: value.password,
        }
    }
}

impl From<UserSession> for LoginResponse {
    fn from(value: UserSession) -> Self {
        LoginResponse {
            id: value.id,
            user_id: value.user_id,
            session_token: value.session_token,
            refresh_token: value.refresh_token,
            timeout: value.timeout,
        }
    }
}
