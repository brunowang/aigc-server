use axum::{extract::Path, Extension, Json, Router, routing::{get, post, put}};
use std::sync::Arc;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use rand::Rng;
use utoipa::ToSchema;

use crate::models::VideoGen;
use crate::services::VideoGenService;

// 请求和响应结构体
#[derive(Debug, Deserialize)]
pub struct CreateVideoGenRequest {
    pub third_id: String,
    pub api_type: String,
    pub plan_id: String,
    pub user_id: String,
    pub status: i16,
    pub reason: Option<String>,
    pub prompt: Option<String>,
    pub seed: Option<i32>,
    pub image: String,
    pub video: String,
    pub duration: f64,
    pub queue_duration: f64,
    pub create_duration: f64,
    pub infer_duration: f64,
    pub resave_duration: f64,
}

#[derive(Debug, Deserialize)]
pub struct UpdateVideoGenRequest {
    pub third_id: String,
    pub api_type: String,
    pub plan_id: String,
    pub user_id: String,
    pub status: i16,
    pub reason: Option<String>,
    pub prompt: Option<String>,
    pub seed: Option<i32>,
    pub image: String,
    pub video: String,
    pub duration: f64,
    pub queue_duration: f64,
    pub create_duration: f64,
    pub infer_duration: f64,
    pub resave_duration: f64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct VideoGenResponse {
    pub code: i32,
    pub message: String,
    pub data: Option<VideoGen>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct VideoGenListResponse {
    pub code: i32,
    pub message: String,
    pub data: Option<Vec<VideoGen>>,
}

// 处理器
#[derive(Clone)]
pub struct VideoGenHandler {
    video_gen_service: Arc<VideoGenService>,
}

impl VideoGenHandler {
    pub fn new(video_gen_service: Arc<VideoGenService>) -> Self {
        Self {
            video_gen_service,
        }
    }
    
    // 创建路由
        pub fn router(&self) -> Router {
            let handler = Arc::new(self.clone());
            Router::new()
                .route("/video-gens", post(Self::create_video_gen))
                .route("/video-gens/:task_id", put(Self::update_video_gen))
                .route("/video-gens/:task_id", get(Self::get_video_gen))
                .route("/video-gens/user/:user_id", get(Self::get_user_video_gens))
                .layer(Extension(handler))
        }
    
    // 创建视频生成任务
    async fn create_video_gen(
        Extension(handler): Extension<Arc<Self>>,
        Json(req): Json<CreateVideoGenRequest>,
    ) -> Json<VideoGenResponse> {
        // 生成task_id（实际项目中应该使用UUID或雪花算法）
        let task_id = format!("{}", rand::thread_rng().gen::<u64>());
        
        let video_gen = VideoGen {
            id: 0, // 数据库自动生成
            task_id,
            third_id: req.third_id,
            api_type: req.api_type,
            plan_id: req.plan_id,
            user_id: req.user_id,
            status: req.status,
            reason: req.reason,
            prompt: req.prompt,
            seed: req.seed,
            image: req.image,
            video: req.video,
            duration: req.duration,
            queue_duration: req.queue_duration,
            create_duration: req.create_duration,
            infer_duration: req.infer_duration,
            resave_duration: req.resave_duration,
            create_time: Utc::now(),
            update_time: None,
        };
        
        match handler.video_gen_service.create_video_gen(video_gen).await {
            Ok(created_video_gen) => Json(VideoGenResponse {
                code: 0,
                message: "Success".to_string(),
                data: Some(created_video_gen),
            }),
            Err(err) => {
                log::error!("Create video gen failed: {:?}", err);
                Json(VideoGenResponse {
                    code: 500,
                    message: format!("Failed to create video gen: {:?}", err),
                    data: None,
                })
            }
        }
    }
    
    // 更新视频生成任务
    async fn update_video_gen(
        Extension(handler): Extension<Arc<Self>>,
        Path(task_id): Path<String>,
        Json(req): Json<UpdateVideoGenRequest>,
    ) -> Json<VideoGenResponse> {
        let video_gen = VideoGen {
            id: 0, // 数据库自动生成
            task_id: task_id.clone(),
            third_id: req.third_id,
            api_type: req.api_type,
            plan_id: req.plan_id,
            user_id: req.user_id,
            status: req.status,
            reason: req.reason,
            prompt: req.prompt,
            seed: req.seed,
            image: req.image,
            video: req.video,
            duration: req.duration,
            queue_duration: req.queue_duration,
            create_duration: req.create_duration,
            infer_duration: req.infer_duration,
            resave_duration: req.resave_duration,
            create_time: Utc::now(), // 实际应该保留原来的创建时间
            update_time: None,
        };
        
        match handler.video_gen_service.update_video_gen(&task_id, video_gen).await {
            Ok(_) => {
                // 更新成功后，查询最新数据
                match handler.video_gen_service.get_video_gen(&task_id).await {
                    Ok(video_gen) => Json(VideoGenResponse {
                        code: 0,
                        message: "Success".to_string(),
                        data: video_gen,
                    }),
                    Err(err) => {
                        log::error!("Get video gen after update failed: {:?}", err);
                        Json(VideoGenResponse {
                            code: 500,
                            message: format!("Failed to get video gen: {:?}", err),
                            data: None,
                        })
                    }
                }
            },
            Err(err) => {
                log::error!("Update video gen failed: {:?}", err);
                Json(VideoGenResponse {
                    code: 500,
                    message: format!("Failed to update video gen: {:?}", err),
                    data: None,
                })
            }
        }
    }
    
    // 获取视频生成任务详情
    async fn get_video_gen(
        Extension(handler): Extension<Arc<Self>>,
        Path(task_id): Path<String>,
    ) -> Json<VideoGenResponse> {
        match handler.video_gen_service.get_video_gen(&task_id).await {
            Ok(video_gen) => Json(VideoGenResponse {
                code: 0,
                message: "Success".to_string(),
                data: video_gen,
            }),
            Err(err) => {
                log::error!("Get video gen failed: {:?}", err);
                Json(VideoGenResponse {
                    code: 500,
                    message: format!("Failed to get video gen: {:?}", err),
                    data: None,
                })
            }
        }
    }
    
    // 获取用户的视频生成任务列表
    async fn get_user_video_gens(
        Extension(handler): Extension<Arc<Self>>,
        Path(user_id): Path<String>,
    ) -> Json<VideoGenListResponse> {
        match handler.video_gen_service.get_user_video_gens(&user_id).await {
            Ok(video_gens) => Json(VideoGenListResponse {
                code: 0,
                message: "Success".to_string(),
                data: Some(video_gens),
            }),
            Err(err) => {
                log::error!("Get user video gens failed: {:?}", err);
                Json(VideoGenListResponse {
                    code: 500,
                    message: format!("Failed to get user video gens: {:?}", err),
                    data: None,
                })
            }
        }
    }
}