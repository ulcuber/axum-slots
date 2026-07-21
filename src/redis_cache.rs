use std::time::Duration;

use anyhow::Result;
use redis::aio::ConnectionManager;
use redis::{AsyncCommands, Client};
use serde::Serialize;
use serde::de::DeserializeOwned;

#[derive(Clone)]
pub struct RedisCache {
    // client: Client,
    prefix: String,
    lock_ttl_seconds: i64,
    pool: ConnectionManager,
}

impl RedisCache {
    pub async fn new(redis_url: &str, prefix: &str) -> Self {
        let client = Client::open(redis_url).expect("Invalid Redis URL");

        let pool = ConnectionManager::new(client.clone())
            .await
            .expect("Failed to create connection manager");

        Self {
            // client,
            prefix: prefix.to_string(),
            lock_ttl_seconds: 2,
            pool,
        }
    }

    pub async fn get<T: DeserializeOwned>(&self, key: &str) -> Option<T> {
        let full_key = format!("{}{}", self.prefix, key);
        // Shares a single connection for multiple requests
        // let mut conn = self.client.get_multiplexed_async_connection().await.ok()?;
        let mut conn = self.pool.clone();

        let data: Option<String> = conn.get(&full_key).await.ok()?;

        data.and_then(|json| {
            serde_json::from_str(&json).ok()
        })
    }

    pub async fn set<T: Serialize>(&self, key: &str, value: &T, ttl_seconds: u64) -> Result<()> {
        let full_key = format!("{}{}", self.prefix, key);
        // let mut conn = self.client.get_multiplexed_async_connection().await?;
        let mut conn = self.pool.clone();
        let json = serde_json::to_string(value)?;
        let _: () = conn.set_ex(&full_key, json, ttl_seconds).await?;
        tracing::debug!("Cache set: {}", full_key);
        Ok(())
    }

    pub async fn invalidate(&self, key: &str) -> Result<()> {
        let full_key = format!("{}{}", self.prefix, key);
        // let mut conn = self.client.get_multiplexed_async_connection().await?;
        let mut conn = self.pool.clone();
        let _: () = conn.del(&full_key).await?;
        tracing::debug!("Cache invalidated: {}", full_key);
        Ok(())
    }

    pub async fn remember<T, F>(
        &self,
        key: &str,
        ttl_seconds: u64,
        compute: F,
    ) -> Result<T>
    where
        T: Serialize + DeserializeOwned + Clone + Send + 'static,
        F: FnOnce() -> futures::future::BoxFuture<'static, Result<T>>,
    {
        let full_key = format!("{}{}", self.prefix, key);
        tracing::debug!("Cache key: {}", full_key);

        if let Some(value) = self.get::<T>(&key).await {
            tracing::debug!("Cache HIT: {}", full_key);
            return Ok(value);
        }

        tracing::debug!("Cache MISS: {}", full_key);

        // let mut conn = self.client.get_multiplexed_async_connection().await?;
        let mut conn = self.pool.clone();

        let lock_key = format!("{}:lock", full_key);
        tracing::debug!("Lock key: {}", lock_key);

        let lock_acquired: bool = conn
            .set_nx::<_, _, bool>(&lock_key, "locked")
            .await?;

        if lock_acquired {
            tracing::debug!("Lock acquired for: {}", full_key);

            let _: () = conn.expire(&lock_key, self.lock_ttl_seconds).await?;

            let result = compute().await;

            if let Ok(value) = &result {
                if let Err(e) = self.set(key, value, ttl_seconds).await {
                    tracing::error!("Failed to set cache: {}", e);
                }
            }

            let _: () = conn.del(&lock_key).await?;
            tracing::debug!("Lock released: {}", lock_key);

            result
        } else {
            tracing::debug!("Lock held by another instance, waiting for cache: {}", lock_key);

            for _ in 0..25 {
                tokio::time::sleep(Duration::from_millis(20)).await;
                if let Some(value) = self.get::<T>(&key).await {
                    tracing::debug!("Cache populated by other instance: {}", full_key);
                    return Ok(value);
                }
            }

            tracing::warn!("Lock timeout, computing directly: {}", lock_key);
            let result = compute().await;
            if let Ok(value) = &result {
                let _ = self.set(key, value, ttl_seconds).await;
            }
            result
        }
    }
}
