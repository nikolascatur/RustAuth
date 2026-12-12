use sqlx::{
    postgres::{any, PgPoolOptions},
    PgPool,
};

use crate::repository::db::DbClient;
#[derive(Debug, Clone)]
pub struct AppState {
    pub env: Config,
    pub db_client: DbClient,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
    pub jwt_maxage: i64,
    pub port: u16,
}

impl Config {
    pub fn init() -> Config {
        let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
        let jwt_secret = std::env::var("JWT_SECRET_KEY").expect("JWT_SECRET_KEY must be set");
        let jwt_maxage = std::env::var("JWT_MAXAGE").expect("JWT_MAXAGE must be set");

        Config {
            database_url,
            jwt_secret,
            jwt_maxage: jwt_maxage.parse::<i64>().unwrap(),
            port: 8000,
        }
    }
}

// pub async fn init_db_pool(database_url: &str) -> anyhow::Result<PgPool> {
//     let pool = PgPoolOptions::new()
//         .max_connections(5)
//         .connect(database_url)
//         .await?;

//     return Ok(pool);
// }

// pub async fn postgress_setup() -> anyhow::Result<PgPool> {
//     let load_database_url =
//         std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:./db.sqlite".to_string());
//     println!("nikoo {}", load_database_url);
//     return init_db_pool(&load_database_url).await;
// }

// pub async fn setup_db() -> anyhow::Result<()> {
//     let load_database_url =
//         std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:./db.sqlite".to_string());
//     let db = init_db_pool(&load_database_url).await?;
//     let shared_pool = Arc::new(db);
//     // let ret = Ok(db);
//     Ok(())
// }
