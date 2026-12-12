use axum::Router;
use sqlx::PgPool;

struct AuthRouter {
    db: PgPool,
}

impl AuthRouter {
    pub fn new(pg: PgPool) -> Self {
        Self { db: pg }
    }

    pub fn auth_rooutes() -> Router {
        return Router::new().nest("/validate", );
    }


}
