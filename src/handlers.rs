use crate::AppState;
use crate::error::Result;
use crate::middelware::AdminAuthLayer;
use crate::model::{add_candidate, new_vote, remove_candidate, search_candidate};
use axum::Json;
use axum::extract::State;
use axum::{Router, routing::post};
use axum::{response::IntoResponse, routing::delete};
use redis::AsyncCommands;


pub fn handler_router() -> Router<AppState> {
    Router::new()
        .route("/add_vote", post(add_vote))
}
pub fn admin_router() -> Router<AppState> {
    Router::new()
        .route("/add_candidate", post(new_candidate))
        .route("/del_candidate", delete(del_candidate))
        .layer(AdminAuthLayer)
}
async fn new_candidate(
    State(pool): State<AppState>,
    Json(candidates): Json<Vec<String>>,
) -> Result<impl IntoResponse> {
    add_candidate(&pool.pg_pool, candidates).await?;
    Ok(Json("all candidate has been added"))
}

async fn del_candidate(
    State(pool): State<AppState>,
    Json(candidate): Json<String>,
) -> Result<impl IntoResponse> {
    let mut conn = pool.redis_pool.get().await?;
    let _: () = conn.del(&candidate).await?;
    remove_candidate(&pool.pg_pool, &candidate).await?;
    Ok(Json("the candidate has been deleted"))
}
async fn add_vote(
    State(pool): State<AppState>,
    Json(candidate): Json<String>,
) -> Result<impl IntoResponse> {
    
    // 1. Grab ONE connection for the entire duration of this request
    let mut conn = pool.redis_pool.get().await?;

    // 2. Reborrow the connection (&mut *conn) so it isn't consumed or moved!
    let exists: bool = (&mut *conn).exists(&candidate).await?;

    if !exists {
        let val = search_candidate(&pool.pg_pool, &candidate).await?;
        
        // Re-use the exact same connection token
        let _: () = (&mut *conn).set(&candidate, val).await?;
    } 

    // Background persistent Postgres write (Postgres handles its own tokens)
    let can = candidate.clone();
    let pool_clone = pool.pg_pool.clone();
    tokio::spawn(async move {
        if let Err(e) = new_vote(&pool_clone, &can).await {
            eprintln!("Background DB update failed for {}: {:?}", &can, e);
        }
    });

    // 3. Run the atomic increment pipeline on the SAME connection
    let (new_val, _): (i64, ()) = redis::pipe()
        .incr(&candidate, 1)
        .expire(&candidate, 5 * 60)
        .query_async(&mut *conn) 
        .await?;
    let _: () = (&mut *conn).zadd(&pool.the_winner, &candidate, new_val).await?;
    let items: Vec<(String, isize)> = (&mut *conn).zrevrange_withscores(&pool.the_winner, 0, 4).await?;

    let json = serde_json::to_string_pretty(&items)?;
    Ok(json)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use sqlx::PgPool;
    use tower::ServiceExt;
    async fn test_app() -> axum::Router {
        let pg_pool = PgPool::connect("postgres://postgres:6;;356gd@localhost:5432/VOTE_DB")
            .await
            .expect("failed to connect to DB");
        let manager = bb8_redis::RedisConnectionManager::new("redis://127.0.0.1:6379")
            .expect("Invalid Redis URL");
        let redis_pool = bb8::Pool::builder()
            .build(manager)
            .await
            .expect("Failed to create Redis pool");
        let state = AppState {
            pg_pool,
            redis_pool,
            the_winner: format!("the_winners_of_the_vote"),
        };
        handler_router().with_state(state)
    }

    fn json_request(method: &str, uri: &str, body: impl Into<String>) -> Request<Body> {
        Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .body(Body::from(body.into()))
            .unwrap()
    }

    #[tokio::test]
    async fn test_add_candidate_post() {
        let app = test_app().await;
        let body = serde_json::to_string(&vec!["Alice", "amine"]).unwrap();
        let request = json_request("POST", "/add_candidate", body);

        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_delete_candidate_delete() {
        let app = test_app().await;
        let body = serde_json::to_string(&"Alice").unwrap();
        let request = json_request("DELETE", "/del_candidate", body);

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_add_vote_post() {
        let app = test_app().await;
        let body = serde_json::to_string(&"sarah").unwrap();
        let request = json_request("POST", "/add_vote", body);

        let response = app.oneshot(request).await.unwrap();
        if response.status() != StatusCode::OK {
            let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
                .await
                .unwrap();
            let error_message = String::from_utf8(bytes.to_vec()).unwrap();

            // This will panic and show your custom text in the console output
            panic!("Handler failed with error message: {}", error_message);
        }
        assert_eq!(response.status(), StatusCode::OK);
    }
}
