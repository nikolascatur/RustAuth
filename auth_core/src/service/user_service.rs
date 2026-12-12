use std::sync::Arc;

use anyhow::Ok;
use axum::{extract::Query, response::IntoResponse, Extension};

use crate::{
    config::AppState,
    model::{
        session::UserSession,
        users::{CreateUser, LoginUser, Logout, ValidateUser},
    },
    repository::user_repo::UserRepo,
    util::{error::HttpError, validation::is_valid_email},
};

pub async fn is_user_exist(
    Query(query_param): Query<ValidateUser>,
    Extension(app_state): Extension<Arc<AppState>>,
) -> Result<impl IntoResponse, HttpError> {
    let check_user = app_state
        .db_client
        .check_user(&query_param.email)
        .await
        .map_err(|err| HttpError::server_error(err.to_string()));

    Ok(check_user)
}
// #[derive(Debug)]
// #[async_trait]
// pub struct UserService {
//     user_repo: UserRepo,
// }

// impl UserService {
//     pub fn new(db: &PgPool) -> Self {
//         Self {
//             user_repo: UserRepo::new(db),
//         }
//     }

//     pub async fn create_user(&self, input: CreateUser) -> Result<UserSession, sqlx::Error> {
//         let user = self.user_repo.create_user(input).await;
//         user
//     }

//     pub async fn is_user_exist(&self, email: &String) -> Result<bool, sqlx::Error> {
//         if !is_valid_email(email) {
//             return Err(anyhow!("Invalid email format"));
//         }
//         let count = self.user_repo.check_user(email).await;
//         count
//     }

//     pub async fn login(&self, login: &LoginUser) -> Result<UserSession, sqlx::Error> {
//         let user_session = self.user_repo.login(login).await;
//         user_session
//     }

//     pub async fn logout(&self, logout: &Logout) -> Result<bool, sqlx::Error> {
//         let logout = self.user_repo.delete_session(logout).await;
//         logout
//     }
// }
