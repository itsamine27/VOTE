use crate::error::Result;
use sqlx::PgPool;
use sqlx::QueryBuilder;
use sqlx::Row;
use sqlx::query;
pub async fn add_candidate(pool: &PgPool, candidates: Vec<String>) -> Result<()> {
    let mut builder = QueryBuilder::new("INSERT INTO Ballot (candidate) ");

    builder.push_values(candidates, |mut b, candidate| {
        b.push_bind(candidate);
    });
    builder.push(" ON CONFLICT (candidate) DO NOTHING");
    builder.build().execute(pool).await?;
    Ok(())
}
pub async fn remove_candidate(pool: &PgPool, candidate: &str) -> Result<()> {
    query("DELETE FROM ballot WHERE candidate=($1)")
        .bind(candidate)
        .execute(pool)
        .await?;
    Ok(())
}
pub async fn new_vote(pool: &PgPool, candidate: &str) -> Result<()> {
    query(
        "UPDATE ballot SET num_of_votes = num_of_votes + 1 WHERE candidate = $1",
    )
    .bind(candidate)
    .execute(pool)
    .await?;
    Ok(())
}
pub async fn search_candidate(pool: &PgPool, candidate: &str) -> Result<i64> {
    let row = query(
        "SELECT num_of_votes FROM ballot WHERE candidate=$1",
    )
    .bind(candidate)
    .fetch_one(pool)
    .await?;
    let num_of_votes: i64 = row.get("num_of_votes"); 
    Ok(num_of_votes)
}
