use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub redis: RedisConfig,
    pub biz: BizConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ServerConfig {
    pub http: HttpConfig,
    pub grpc: GrpcConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct HttpConfig {
    pub network: String,
    pub addr: String,
    pub timeout: u64, // in seconds
}

#[derive(Debug, Deserialize, Clone)]
pub struct GrpcConfig {
    pub network: String,
    pub addr: String,
    pub timeout: u64, // in seconds
}

#[derive(Debug, Deserialize, Clone)]
pub struct DatabaseConfig {
    pub driver: String,
    pub source: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct RedisConfig {
    pub network: String,
    pub addr: String,
    pub passwd: Option<String>,
    pub db_idx: i32,
    pub read_timeout: u64, // in seconds
    pub write_timeout: u64, // in seconds
}

#[derive(Debug, Deserialize, Clone)]
pub struct BizConfig {
    pub mock_human_models: Vec<String>,
    pub mock_clip_frames: Vec<String>,
    pub mock_clip_videos: Vec<String>,
    pub mock_homepage_videos: Vec<String>,
    pub homepage_videos: Vec<HomepageVideoInfo>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct HomepageVideoInfo {
    pub video_url: String,
    pub cover_image_url: String,
}

// 配置加载函数
pub async fn load_config() -> Result<Arc<Config>, anyhow::Error> {
    // 这里简单实现，实际项目中可以从环境变量或配置文件加载
    let config = Config {
        server: ServerConfig {
            http: HttpConfig {
                network: "tcp".to_string(),
                addr: "0.0.0.0:8080".to_string(),
                timeout: 30,
            },
            grpc: GrpcConfig {
                network: "tcp".to_string(),
                addr: "0.0.0.0:9000".to_string(),
                timeout: 30,
            },
        },
        database: DatabaseConfig {
            driver: "mysql".to_string(),
            source: "mysql://user:password@localhost:3306/ai_mkt_be".to_string(),
        },
        redis: RedisConfig {
            network: "tcp".to_string(),
            addr: "localhost:6379".to_string(),
            passwd: None,
            db_idx: 0,
            read_timeout: 5,
            write_timeout: 5,
        },
        biz: BizConfig {
            mock_human_models: vec![],
            mock_clip_frames: vec![],
            mock_clip_videos: vec![],
            mock_homepage_videos: vec![],
            homepage_videos: vec![],
        },
    };
    
    Ok(Arc::new(config))
}