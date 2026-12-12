use uuid::Uuid;

pub struct LoginResponse {
    pub id: Uuid,
    pub user_id: Uuid,
    pub session_token: String,
    pub refresh_token: String,
    pub timeout: i64,
}

pub struct ValidateUserResponse {
    pub is_exist: bool,
}

pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

pub struct ValidateUserRequest {
    pub email: String,
}
