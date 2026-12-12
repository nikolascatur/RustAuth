mod config;
use dotenv::dotenv;
pub mod data;
mod handler;
mod router;

#[tokio::main]
async fn main() {
    dotenv().ok();
    println!("Hello, world!");
}
