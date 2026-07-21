use std::sync::Arc;

use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response, Json},
};
use serde::{Serialize, Deserialize};
use sqlx::FromRow;
use futures::future::BoxFuture;

use crate::app::AppState;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Slot {
    pub id: u64,
    pub capacity: u32,
    pub remaining: u32,
}

pub async fn availability(
    State(state): State<Arc<AppState>>,
) -> Response {
    // from Laravel route name
    let cache_key = "slots.availability";

    match state.cache.remember(cache_key, 10, || {
        let db = state.db.clone();
        Box::pin(async move {
            let slots = sqlx::query_as::<_, Slot>(
                "SELECT id, capacity, remaining FROM slots"
            )
            .fetch_all(&db.pool)
            .await
            .map_err(|e| anyhow::anyhow!("Database error: {}", e))?;

            tracing::debug!("Computed fresh slots from database");
            Ok(slots)
        }) as BoxFuture<'static, Result<Vec<Slot>, anyhow::Error>>
    }).await {
        Ok(slots) => (StatusCode::OK, Json(slots)).into_response(),
        Err(e) => {
            tracing::error!("Cache error: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "message": "Failed to get slots"
                })),
            ).into_response()
        }
    }
}
