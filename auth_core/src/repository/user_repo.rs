use crate::model::session::{CreateSession, UserSession};
use crate::model::users::{CountUser, CreateUser, InfoUser, LoginUser, Logout, Session, User};
use crate::repository::db::DbClient;
use crate::util::security::{hash_password, verify_passwrod};
use async_trait::async_trait;
use secrecy::SecretString;
use sqlx::types::{chrono, uuid};
use uuid::Uuid;

#[async_trait]
pub trait UserRepo {
    async fn create_user(&self, create: CreateUser) -> Result<UserSession, sqlx::Error>;
    async fn check_user(&self, email: &String) -> Result<bool, sqlx::Error>;
    async fn login(&self, login: &LoginUser) -> Result<UserSession, sqlx::Error>;
    async fn delete_session(&self, logout: &Logout) -> Result<bool, sqlx::Error>;
    async fn create_session(&self, session: CreateSession) -> Result<UserSession, sqlx::Error>;
    async fn is_session_active(&self, session_id: &String) -> Result<bool, sqlx::Error>;
    async fn info_user(&self, id: Uuid) -> Result<InfoUser, sqlx::Error>;
}

#[async_trait]
impl UserRepo for DbClient {
    async fn create_user(&self, create: CreateUser) -> Result<UserSession, sqlx::Error> {
        let password = SecretString::new(create.password);
        let password_hash = hash_password(&password).unwrap_or_else(|e| "".to_string());
        let user = sqlx::query_as!(
            User,
            r#"
        INSERT INTO users (name, email, password)
        VALUES ($1, $2, $3)
        RETURNING id, name, email, password
        "#,
            create.name,
            create.email,
            password_hash
        )
        .fetch_one(&self.db)
        .await?;
        let session = self
            .create_session(CreateSession { user_id: user.id })
            .await?;
        Ok(session)
    }

    async fn check_user(&self, email: &String) -> Result<bool, sqlx::Error> {
        let count_user = sqlx::query_as!(
            CountUser,
            "SELECT COUNT(email) as count FROM users WHERE email LIKE $1",
            email
        )
        .fetch_one(&self.db)
        .await?;

        return Ok(count_user.count.unwrap() > 0);
    }

    async fn login(&self, login: &LoginUser) -> Result<UserSession, sqlx::Error> {
        let password = SecretString::new(login.password.clone());
        let user = sqlx::query_as!(
            User,
            "SELECT id, name, email, password FROM users WHERE email LIKE $1",
            login.email
        )
        .fetch_one(&self.db)
        .await?;

        let is_valid = verify_passwrod(&password, &user.password).unwrap();
        if is_valid == true {
            let session = self
                .create_session(CreateSession { user_id: user.id })
                .await?;
            Ok(session)
        } else {
            Err(sqlx::Error::RowNotFound)
        }
    }

    async fn delete_session(&self, logout: &Logout) -> Result<bool, sqlx::Error> {
        let del = sqlx::query!(
            "DELETE FROM user_sessions WHERE session_token = $1",
            &logout.session_id
        )
        .execute(&self.db)
        .await?
        .rows_affected();
        Ok(del > 0)
    }

    async fn create_session(&self, session: CreateSession) -> Result<UserSession, sqlx::Error> {
        let token = Uuid::new_v4();
        let refresh_token = Uuid::new_v4();
        let age = chrono::Utc::now().timestamp() + 108000;
        let session = sqlx::query_as!(
            UserSession,
            r#"INSERT INTO user_sessions(user_id, session_token, refresh_token, timeout) VALUES ($1, $2, $3, $4) 
            RETURNING id, user_id,session_token,refresh_token,timeout"#,
            session.user_id,
            token.to_string(),
            refresh_token.to_string(),
            age
        ).fetch_one(&self.db).await?;

        Ok(session)
    }

    async fn is_session_active(&self, session_id: &String) -> Result<bool, sqlx::Error> {
        let session = sqlx::query_as!(
            Session,
            "SELECT timeout FROM user_sessions WHERE session_token = $1",
            session_id
        )
        .fetch_one(&self.db)
        .await?;
        let check_active = &session.timeout - &chrono::Utc::now().timestamp();
        Ok(check_active > 0)
    }

    async fn info_user(&self, id: Uuid) -> Result<InfoUser, sqlx::Error> {
        let user = sqlx::query_as!(
            InfoUser,
            "SELECT id, name, email FROM users WHERE id = $1",
            id
        )
        .fetch_one(&self.db)
        .await?;

        Ok(user)
    }
}
