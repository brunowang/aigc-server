use axum::{Router, serve, Json};
use std::sync::Arc;
use utoipa::OpenApi;

mod config;
mod models;
mod repositories;
mod services;
mod handlers;
mod utils;

// 定义API文档
#[derive(OpenApi)]
#[openapi(
    info(title = "AI Marketing Backend API", description = "AI Marketing Backend Service API Documentation", version = "1.0.0")
)]
struct ApiDoc;

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    // 初始化日志
    env_logger::init();
    log::info!("Starting AI Marketing Backend Service...");
    
    // 加载配置
    let config = config::load_config().await?;
    log::info!("Configuration loaded successfully");
    
    // 初始化数据库连接
    let db_pool = sqlx::mysql::MySqlPoolOptions::new()
        .max_connections(100)
        .connect(&config.database.source)
        .await?;
    log::info!("Database connection established");
    
    // 创建仓库
    let plan_repo = Arc::new(repositories::PlanRepository::new(Arc::new(db_pool.clone())));
    let video_gen_repo = Arc::new(repositories::VideoGenRepository::new(Arc::new(db_pool)));
    log::info!("Repositories created");
    
    // 创建服务
    let plan_service = Arc::new(services::PlanService::new(plan_repo));
    let video_gen_service = Arc::new(services::VideoGenService::new(video_gen_repo));
    log::info!("Services created");
    
    // 创建处理器
    let plan_handler = Arc::new(handlers::PlanHandler::new(plan_service));
    let video_gen_handler = Arc::new(handlers::VideoGenHandler::new(video_gen_service));
    log::info!("Handlers created");
    
    // 构建路由
    let app = Router::new()
        // 添加API路由
        .nest("/api", plan_handler.router())
        .nest("/api", video_gen_handler.router())
        // 添加API文档路由
        .route("/api-docs/openapi.json", axum::routing::get(|| async { 
            Json(ApiDoc::openapi()) 
        }));
    
    // 启动服务器
    let addr = config.server.http.addr.parse::<std::net::SocketAddr>()?;
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    log::info!("Starting server on {}", addr);
    
    serve(listener, app.into_make_service())
        .await?;
    
    Ok(())
}
