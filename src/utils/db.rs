use sqlx::mysql::MySqlPoolOptions;
use sqlx::{MySqlPool, Pool, MySql, Connection};
use std::sync::Arc;
use crate::config::DatabaseConfig;

pub struct Database {
    pub pool: Pool<MySql>,
}

impl Database {
    pub async fn new(config: &DatabaseConfig) -> Result<Self, anyhow::Error> {
        let pool = MySqlPoolOptions::new()
            .max_connections(100)
            .connect(&config.source)
            .await?;
            
        Ok(Self {
            pool,
        })
    }
    
    pub async fn ping(&self) -> Result<(), anyhow::Error> {
        self.pool.acquire().await?.ping().await?;
        Ok(())
    }
}

// 提供全局数据库连接池
pub async fn init_db(config: &DatabaseConfig) -> Result<Arc<Database>, anyhow::Error> {
    let db = Database::new(config).await?;
    db.ping().await?;
    Ok(Arc::new(db))
}