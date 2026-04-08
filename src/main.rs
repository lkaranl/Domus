mod config;
mod db;
mod docs;
mod error;
mod modules;

use axum::{Router};
use std::sync::Arc;
use tokio::net::TcpListener;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::config::Config;
use crate::docs::ApiDoc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Inicializa logs
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info,tower_http=debug".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let cfg = Config::from_env();

    // Configura DB
    let pool = db::create_pool(&cfg.database_url).await?;
    
    // Valida conexão com o banco
    sqlx::query("SELECT 1").execute(&pool).await?;
    println!("✅ Conexão com o banco de dados estabelecida!");
    
    let pool_arc = Arc::new(pool);

    // Constrói rotas
    let app = Router::new()
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .nest("/api/calendar", modules::calendar::routes(pool_arc.clone()))
        .nest("/api/devices", modules::devices::routes(pool_arc.clone()))
        .nest("/api/inventory", modules::inventory::routes(pool_arc.clone()))
        .nest("/api/monitoring", modules::monitoring::routes(pool_arc.clone()));

    let addr = format!("0.0.0.0:{}", cfg.server_port);
    let listener = TcpListener::bind(&addr).await?;
    
    println!("\n🚀 Domus API iniciada com sucesso!");
    println!("📖 Swagger UI: http://localhost:{}/swagger-ui\n", cfg.server_port);

    tracing::info!("Servidor rodando em {}", addr);


    axum::serve(listener, app).await?;

    Ok(())
}
