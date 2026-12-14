use sqlx::SqlitePool;
use anyhow::Result;

pub type DbPool = SqlitePool;

pub async fn create_pool(database_url: &str) -> Result<DbPool> {
    let pool = SqlitePool::connect(database_url).await?;
    
    // TODO: Add migrations when ready
    // sqlx::migrate!("./migrations").run(&pool).await?;
    
    Ok(pool)
}
