use auth_core::{
    config::postgress_setup,
    service::user_service::{self, UserService},
};
use axum::{Router, routing::{Route, get, post}};
// use axum;

struct Server {
    user_service: UserService,
}

impl Server {
    pub async fn new() -> Self {
        let db = postgress_setup().await.unwrap();
        Self {
            user_service: UserService::new(&db),
        }
    }

    async fn run(&self) {
        // let app = Rout::new().
        // Router::new().ro
        let route = Router::new();
        let app = Router::new().route("/auth/validate",).route("/auth/login", post(self.user_service.login(login)))
    }
}

#[tokio::main]
async fn run_server() {
    let mut server = Server::new().await;
}
