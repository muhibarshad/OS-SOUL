use sqlx::{Pool, Sqlite, SqlitePool};
use anyhow::Result;

pub type DbPool = SqlitePool;

pub async fn create_pool(database_url: &str) -> Result<DbPool> {
    let pool = SqlitePool::connect(database_url).await?;
    
    // Run migrations
    sqlx::migrate!("./migrations").run(&pool).await?;
    
    Ok(pool)
}
