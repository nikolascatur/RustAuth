use sqlx::PgPool;

#[derive(Debug, Clone)]
pub struct DbClient {
    pub db: PgPool,
}

impl DbClient {
    pub fn new(pool: PgPool) -> Self {
        Self { db: pool }
    }
}
