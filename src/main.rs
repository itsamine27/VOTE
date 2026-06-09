use std::env;
use std::net::SocketAddr;

use axum::{Router, serve};
use dotenvy::dotenv;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;

use crate::handlers::handler_router;
mod error;
mod handlers;
pub mod model;
use crate::error::Result;
type RedisPool = bb8::Pool<bb8_redis::RedisConnectionManager>;
#[derive(Clone)]
struct AppState {
    pg_pool: PgPool,
    redis_pool: RedisPool,
    the_winner:String,
}
#[tokio::main]
async fn main() -> Result<()> {
    dotenv().ok();
    let pg_pool: PgPool = PgPoolOptions::new()
        .max_connections(90)
        .connect(&env::var("DATABASE_URL")?)
        .await?;
    let manager = bb8_redis::RedisConnectionManager::new("redis://localhost:6379")?;

    let redis_pool = bb8::Pool::builder().max_size(100).build(manager).await?;
    let state = AppState {
        pg_pool,
        redis_pool,
        the_winner: format!("the_winners_of_the_vote"),
    };
    let router: Router = Router::new().merge(handler_router()).with_state(state);
    let addr = SocketAddr::from(([127, 0, 0, 1], 8080));
    println!("listening on port {addr}");

    let listener = TcpListener::bind(addr).await?;
    serve(listener, router).await?;
    Ok(())
}
