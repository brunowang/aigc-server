use axum::{extract::Path, Extension, Json, Router, routing::{get, post, put}};
use std::sync::Arc;
use serde::{Deserialize, Serialize};
use rand::Rng;
use utoipa::ToSchema;

use crate::models::Plan;
use crate::services::PlanService;

// 请求和响应结构体
#[derive(Debug, Deserialize, ToSchema)]
pub struct CreatePlanRequest {
    pub user_id: String,
    pub plan_type: i32,
    pub plan_name: String,
    pub images: Option<String>,
    pub prompt: Option<String>,
    pub step: i32,
    pub status: i16,
    pub analyse: Option<String>,
    pub clip_script: Option<String>,
    pub clip_frames: Option<String>,
    pub clip_videos: Option<String>,
    pub reason: Option<String>,
    pub final_video: Option<String>,
    pub ext_data: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdatePlanRequest {
    pub user_id: String,
    pub plan_type: i32,
    pub plan_name: String,
    pub images: Option<String>,
    pub prompt: Option<String>,
    pub step: i32,
    pub status: i16,
    pub analyse: Option<String>,
    pub clip_script: Option<String>,
    pub clip_frames: Option<String>,
    pub clip_videos: Option<String>,
    pub reason: Option<String>,
    pub final_video: Option<String>,
    pub ext_data: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlanResponse {
    pub code: i32,
    pub message: String,
    pub data: Option<Plan>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PlanListResponse {
    pub code: i32,
    pub message: String,
    pub data: Option<Vec<Plan>>,
}

// 处理器
#[derive(Clone)]
pub struct PlanHandler {
    plan_service: Arc<PlanService>,
}

impl PlanHandler {
    pub fn new(plan_service: Arc<PlanService>) -> Self {
        Self {
            plan_service,
        }
    }
    
    // 创建路由
        pub fn router(&self) -> Router {
            let handler = Arc::new(self.clone());
            Router::new()
                .route("/plans", post(Self::create_plan))
                .route("/plans/:plan_id", put(Self::update_plan))
                .route("/plans/:plan_id", get(Self::get_plan))
                .route("/plans/user/:user_id", get(Self::get_user_plans))
                .layer(Extension(handler))
        }
    
    // 创建计划
    async fn create_plan(
        Extension(handler): Extension<Arc<Self>>,
        Json(req): Json<CreatePlanRequest>,
    ) -> Json<PlanResponse> {
        // 生成plan_id（实际项目中应该使用UUID或雪花算法）
        let plan_id = format!("{}", rand::thread_rng().gen::<u64>());
        
        let plan = Plan {
            id: 0, // 数据库自动生成
            plan_id,
            user_id: req.user_id,
            plan_type: req.plan_type,
            plan_name: req.plan_name,
            images: req.images,
            prompt: req.prompt,
            step: req.step,
            status: req.status,
            analyse: req.analyse,
            clip_script: req.clip_script,
            clip_frames: req.clip_frames,
            clip_videos: req.clip_videos,
            reason: req.reason,
            final_video: req.final_video,
            ext_data: req.ext_data,
            create_time: None,
            update_time: None,
        };
        
        match handler.plan_service.create_plan(plan).await {
            Ok(created_plan) => Json(PlanResponse {
                code: 0,
                message: "Success".to_string(),
                data: Some(created_plan),
            }),
            Err(err) => {
                log::error!("Create plan failed: {:?}", err);
                Json(PlanResponse {
                    code: 500,
                    message: format!("Failed to create plan: {:?}", err),
                    data: None,
                })
            }
        }
    }
    
    // 更新计划
    async fn update_plan(
        Extension(handler): Extension<Arc<Self>>,
        Path(plan_id): Path<String>,
        Json(req): Json<UpdatePlanRequest>,
    ) -> Json<PlanResponse> {
        let plan = Plan {
            id: 0, // 数据库自动生成
            plan_id: plan_id.clone(),
            user_id: req.user_id,
            plan_type: req.plan_type,
            plan_name: req.plan_name,
            images: req.images,
            prompt: req.prompt,
            step: req.step,
            status: req.status,
            analyse: req.analyse,
            clip_script: req.clip_script,
            clip_frames: req.clip_frames,
            clip_videos: req.clip_videos,
            reason: req.reason,
            final_video: req.final_video,
            ext_data: req.ext_data,
            create_time: None,
            update_time: None,
        };
        
        match handler.plan_service.update_plan(&plan_id, plan).await {
            Ok(_) => {
                // 更新成功后，查询最新数据
                match handler.plan_service.get_plan(&plan_id).await {
                    Ok(plan) => Json(PlanResponse {
                        code: 0,
                        message: "Success".to_string(),
                        data: plan,
                    }),
                    Err(err) => {
                        log::error!("Get plan after update failed: {:?}", err);
                        Json(PlanResponse {
                            code: 500,
                            message: format!("Failed to get plan: {:?}", err),
                            data: None,
                        })
                    }
                }
            },
            Err(err) => {
                log::error!("Update plan failed: {:?}", err);
                Json(PlanResponse {
                    code: 500,
                    message: format!("Failed to update plan: {:?}", err),
                    data: None,
                })
            }
        }
    }
    
    // 获取计划详情
    async fn get_plan(
        Extension(handler): Extension<Arc<Self>>,
        Path(plan_id): Path<String>,
    ) -> Json<PlanResponse> {
        match handler.plan_service.get_plan(&plan_id).await {
            Ok(plan) => Json(PlanResponse {
                code: 0,
                message: "Success".to_string(),
                data: plan,
            }),
            Err(err) => {
                log::error!("Get plan failed: {:?}", err);
                Json(PlanResponse {
                    code: 500,
                    message: format!("Failed to get plan: {:?}", err),
                    data: None,
                })
            }
        }
    }
    
    // 获取用户的计划列表
    async fn get_user_plans(
        Extension(handler): Extension<Arc<Self>>,
        Path(user_id): Path<String>,
        axum::extract::Query(params): axum::extract::Query<Vec<(String, String)>>,
    ) -> Json<PlanListResponse> {
        // 解析分页参数
        let mut page_num = 1;
        let mut page_size = 10;
        
        for (key, value) in params {
            if key == "page_num" {
                if let Ok(num) = value.parse::<i32>() {
                    page_num = num;
                }
            } else if key == "page_size" {
                if let Ok(num) = value.parse::<i32>() {
                    page_size = num;
                }
            }
        }
        
        match handler.plan_service.get_user_plans(&user_id, page_num, page_size).await {
            Ok(plans) => Json(PlanListResponse {
                code: 0,
                message: "Success".to_string(),
                data: Some(plans),
            }),
            Err(err) => {
                log::error!("Get user plans failed: {:?}", err);
                Json(PlanListResponse {
                    code: 500,
                    message: format!("Failed to get user plans: {:?}", err),
                    data: None,
                })
            }
        }
    }
}