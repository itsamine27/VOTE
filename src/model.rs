use crate::error::Result;
use sqlx::PgPool;
use sqlx::QueryBuilder;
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
    query!("DELETE FROM Ballot WHERE candidate=($1)", candidate)
        .execute(pool)
        .await?;
    Ok(())
}
pub async fn new_vote(pool: &PgPool, candidate: &str) -> Result<()> {
    query!(
        "UPDATE Ballot SET num_of_votes = num_of_votes + 1 WHERE candidate = $1",
        candidate
    )
    .execute(pool)
    .await?;
    Ok(())
}
pub async fn search_candidate(pool: &PgPool, candidate: &str) -> Result<i64> {
    let row = query!(
        "SELECT num_of_votes FROM Ballot WHERE candidate=$1",
        candidate
    )
    .fetch_one(pool)
    .await?;
    Ok(row.num_of_votes)
}
