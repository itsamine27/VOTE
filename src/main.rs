use std::env;
use std::net::SocketAddr;

use axum::{Router, serve};
use dotenvy::dotenv;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;

use crate::handlers::{admin_router, handler_router};
mod error;
mod handlers;
pub mod model;
mod middelware;
use crate::error::Result;
type RedisPool = bb8::Pool<bb8_redis::RedisConnectionManager>;
#[derive(Clone)]
struct AppState {
    pg_pool: PgPool,
    redis_pool: RedisPool,
    the_winner: String,
}
#[tokio::main]
async fn main() -> Result<()> {
    dotenv().ok();
    let pg_pool: PgPool = PgPoolOptions::new()
        .max_connections(40)
        .connect(&env::var("DATABASE_URL")?)
        .await?;
    let manager = bb8_redis::RedisConnectionManager::new("redis://vote-redis-1:6379")?;

    let redis_pool = bb8::Pool::builder()
        .max_size(100)
        .min_idle(Some(10)) // Keep 10 connections warm and ready at all times
        .connection_timeout(std::time::Duration::from_secs(3)) // Fail faster so threads don't stack up
        .build(manager)
        .await?;
    let state = AppState {
        pg_pool,
        redis_pool,
        the_winner: format!("the_winners_of_the_vote"),
    };
    let router: Router = Router::new()
        .merge(handler_router())
        .merge(admin_router())
        .with_state(state);
    let port_str = env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    
    let port: u16 = port_str
        .parse()?;

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    println!("listening on port {addr}");

    let listener = TcpListener::bind(addr).await?;
    serve(listener, router).await?;
    Ok(())
}
