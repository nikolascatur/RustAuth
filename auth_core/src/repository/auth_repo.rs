use axum::async_trait;
use sqlx::{Postgres, QueryBuilder, types::chrono};
use uuid::Uuid;

use crate::{
    model::{
        session::UserSession,
        users::{InfoUser, User},
    },
    repository::db::DbClient,
};

#[async_trait]
pub trait AuthRepo {
    async fn get_user(&self, email: &str) -> Result<User, sqlx::Error>;
    async fn create_session_user(&self, user_id: &Uuid) -> Result<UserSession, sqlx::Error>;
    async fn register_user(
        &self,
        name: &str,
        email: &str,
        password: &str,
    ) -> Result<InfoUser, sqlx::Error>;
    async fn update_user(
        &self,
        id: &str,
        name: Option<&str>,
        email: Option<&str>,
        password: Option<&str>,
    ) -> Result<InfoUser, sqlx::Error>;
}

#[async_trait]
impl AuthRepo for DbClient {
    async fn get_user(&self, email: &str) -> Result<User, sqlx::Error> {
        let user = sqlx::query_as!(
            User,
            r#"SELECT id, name, email, password FROM users WHERE email = $1"#,
            email
        )
        .fetch_one(&self.db)
        .await?;
        Ok(user)
    }
    async fn create_session_user(&self, user_id: &Uuid) -> Result<UserSession, sqlx::Error> {
         let token = Uuid::new_v4();
        let refresh_token = Uuid::new_v4();
        let age = chrono::Utc::now().timestamp() + 108000;
        let session  = sqlx::query_as!(
            UserSession, 
            r#"INSERT INTO user_sessions(user_id, session_token, refresh_token, timeout) VALUES ($1, $2, $3, $4) 
            RETURNING id, user_id,session_token,refresh_token,timeout"#,
            user_id, token.to_string(), refresh_token.to_string(), age).fetch_one(&self.db).await?;
        Ok(session)
    }
    async fn register_user(
        &self,
        name: &str,
        email: &str,
        password: &str,
    ) -> Result<InfoUser, sqlx::Error> {
        let users = sqlx::query_as!(
            InfoUser,
            r#"INSERT INTO users(name, email, password) VALUES ($1,$2,$3)
             RETURNING  id, name, email"#, &name, &email, &password).fetch_one(&self.db).await?;
        Ok(users)
    }
    async fn update_user(
        &self,
        id: &str,
        name: Option<&str>,
        email: Option<&str>,
        password: Option<&str>,
    ) -> Result<InfoUser, sqlx::Error> {
        let mut qb = QueryBuilder::<Postgres>::new("UPDATE users SET ");
        let mut sparated = qb.separated(", ");
        if let Some(name) = name {
            sparated.push("name = ");
            sparated.push_bind(name);
        }
        if let Some(email) = email {
            sparated.push("email = ");
            sparated.push_bind(email);
        }

        if let Some(password) = password {
            sparated.push("password = ");
            sparated.push_bind(password);
        }
        qb.push("updated_at = ");
        qb.push_bind(chrono::Utc::now().timestamp());
        qb.push("Where id = ");
        qb.push_bind(id);
        qb.push(" RETURNING id, name, email");
        let query = qb.build_query_as::<InfoUser>();
        let result = query.fetch_one(&self.db).await?;
        Ok(result)
    }
}
