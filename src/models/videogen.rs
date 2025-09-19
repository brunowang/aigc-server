use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use chrono::{DateTime, Utc, Datelike};
use utoipa::ToSchema;

#[derive(Debug, FromRow, Serialize, Deserialize, Clone, ToSchema)]
pub struct VideoGen {
    pub id: i64,
    pub task_id: String,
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
    pub create_time: DateTime<Utc>,
    pub update_time: Option<DateTime<Utc>>,
}

impl VideoGen {
    pub fn table_name(&self) -> String {
        self.table_name_split(&Utc::now())
    }
    
    // 根据时间分片表名
    pub fn table_name_split(&self, time: &DateTime<Utc>) -> String {
        format!("video_gen_{}_{}", time.year(), time.month())
    }
}

impl Default for VideoGen {
    fn default() -> Self {
        Self {
            id: 0,
            task_id: "".to_string(),
            third_id: "".to_string(),
            api_type: "".to_string(),
            plan_id: "".to_string(),
            user_id: "".to_string(),
            status: 0,
            reason: None,
            prompt: None,
            seed: None,
            image: "".to_string(),
            video: "".to_string(),
            duration: 0.0,
            queue_duration: 0.0,
            create_duration: 0.0,
            infer_duration: 0.0,
            resave_duration: 0.0,
            create_time: Utc::now(),
            update_time: None,
        }
    }
}