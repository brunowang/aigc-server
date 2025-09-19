use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use chrono::{DateTime, Utc, Datelike};
use std::collections::HashMap;
use utoipa::ToSchema;

#[derive(Debug, FromRow, Serialize, Deserialize, Clone, ToSchema, Default)]
pub struct Plan {
    pub id: i64,
    pub plan_id: String,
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
    pub create_time: Option<DateTime<Utc>>,
    pub update_time: Option<DateTime<Utc>>,
}

impl Plan {
    pub fn table_name(&self) -> String {
        "plans".to_string()
    }
    
    // 这里模拟TableNameSplit函数，实际项目中可能需要根据时间分片表名
    pub fn table_name_split(&self, time: &DateTime<Utc>) -> String {
        format!("plans_{}_{}", time.year(), time.month())
    }
}