use std::sync::Arc;

use axum::{
    routing::get,
    Router,
    middleware::from_fn_with_state,
};
use laravel_passport_introspection::{
    app::AppState as IntrospectionState,
    middlewares::{GatewayMiddlewareState, gateway_middleware, auth_middleware},
};

use crate::config::Config;
use crate::database::Database;
use crate::redis_cache::RedisCache;

use crate::routes::slots_availability_handler;

pub struct AppState {
    pub config: Arc<Config>,
    pub db: Arc<Database>,
    pub cache: Arc<RedisCache>,
}

pub async fn create_app(config: Config, db: Database) -> Router {
    let redis = RedisCache::new(&config.redis_url.clone(), &config.redis_prefix.clone()).await;

    let gateway_secret = config.gateway_secret.clone();

    let state = Arc::new(AppState {
        config: Arc::new(config),
        db: Arc::new(db),
        cache: Arc::new(redis),
    });

    let app = Router::new()
        .route("/slots/hello", get(|| async { "Hello, world!" }))
        .route("/slots/availability", get(slots_availability_handler));

    let app = if std::env::var("INTERNAL_INTROSPECTOR").is_ok() {
        let auth_state = Arc::new(IntrospectionState::new().await.expect("Failed to initialize default auth state"));
        app.layer(from_fn_with_state(auth_state, auth_middleware))
    } else {
        let gateway_state = Arc::new(GatewayMiddlewareState {
            gateway_secret: Arc::new(gateway_secret),
        });
        app.layer(from_fn_with_state(gateway_state, gateway_middleware))
    };

    app.with_state(state)
}
