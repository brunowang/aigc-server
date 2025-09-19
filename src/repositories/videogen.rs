use sqlx::{MySqlPool, Error as SqlxError};
use std::sync::Arc;
use chrono::{DateTime, Utc};
use anyhow::Result;

use crate::models::VideoGen;
use crate::utils::decode_time::decode_time;

#[derive(Clone)]
pub struct VideoGenRepository {
    db: Arc<MySqlPool>,
}

impl VideoGenRepository {
    pub fn new(db: Arc<MySqlPool>) -> Self {
        Self {
            db,
        }
    }
    
    // 保存VideoGen数据
    pub async fn save(&self, video_gen: &mut VideoGen) -> Result<()> {
        let now = Utc::now();
        
        // 设置创建时间和更新时间
        if video_gen.create_time == DateTime::<Utc>::from(std::time::SystemTime::UNIX_EPOCH) {
            video_gen.create_time = now;
        }
        if video_gen.update_time.is_none() {
            video_gen.update_time = Some(now);
        }
        
        // 获取表名
        let table_name = video_gen.table_name();
        
        // 构建插入语句
        let result = sqlx::query(
            &format!(r#"
                INSERT INTO `{}` (
                    task_id, third_id, api_type, plan_id, user_id, status, 
                    reason, prompt, seed, image, video, duration, 
                    queue_duration, create_duration, infer_duration, resave_duration, 
                    create_time, update_time
                )
                VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#, table_name)
        )
        .bind(&video_gen.task_id)
        .bind(&video_gen.third_id)
        .bind(&video_gen.api_type)
        .bind(&video_gen.plan_id)
        .bind(&video_gen.user_id)
        .bind(video_gen.status)
        .bind(&video_gen.reason)
        .bind(&video_gen.prompt)
        .bind(video_gen.seed)
        .bind(&video_gen.image)
        .bind(&video_gen.video)
        .bind(video_gen.duration)
        .bind(video_gen.queue_duration)
        .bind(video_gen.create_duration)
        .bind(video_gen.infer_duration)
        .bind(video_gen.resave_duration)
        .bind(video_gen.create_time)
        .bind(video_gen.update_time)
        .execute(&*self.db)
        .await;
        
        match result {
            Ok(_) => {
                log::info!("VideoGen saved successfully, task_id: {}", video_gen.task_id);
                Ok(())
            },
            Err(err) => {
                log::error!("Failed to save VideoGen: {:?}", err);
                Err(anyhow::anyhow!("Failed to save VideoGen: {:?}", err))
            }
        }
    }
    
    // 更新VideoGen数据
    pub async fn update(&self, task_id: &str, video_gen: &mut VideoGen) -> Result<()> {
        // 设置更新时间
        video_gen.update_time = Some(Utc::now());
        
        // 获取表名
        let table_name = VideoGen::table_name(&VideoGen::default());
        
        // 构建更新语句
        let result = sqlx::query(
            &format!(r#"
                UPDATE `{}` SET
                    third_id = ?, api_type = ?, plan_id = ?, user_id = ?, status = ?, 
                    reason = ?, prompt = ?, seed = ?, image = ?, video = ?, duration = ?, 
                    queue_duration = ?, create_duration = ?, infer_duration = ?, resave_duration = ?, 
                    update_time = ?
                WHERE task_id = ?
            "#, table_name)
        )
        .bind(&video_gen.third_id)
        .bind(&video_gen.api_type)
        .bind(&video_gen.plan_id)
        .bind(&video_gen.user_id)
        .bind(video_gen.status)
        .bind(&video_gen.reason)
        .bind(&video_gen.prompt)
        .bind(video_gen.seed)
        .bind(&video_gen.image)
        .bind(&video_gen.video)
        .bind(video_gen.duration)
        .bind(video_gen.queue_duration)
        .bind(video_gen.create_duration)
        .bind(video_gen.infer_duration)
        .bind(video_gen.resave_duration)
        .bind(video_gen.update_time)
        .bind(task_id)
        .execute(&*self.db)
        .await;
        
        match result {
            Ok(_) => Ok(()),
            Err(err) => {
                log::error!("Failed to update VideoGen: {:?}", err);
                Err(anyhow::anyhow!("Failed to update VideoGen: {:?}", err))
            }
        }
    }
    
    // 通过ID查找VideoGen
    pub async fn find_by_id(&self, task_id: &str) -> Result<Option<VideoGen>> {
        // 获取表名
        let table_name = VideoGen::table_name(&VideoGen::default());
        
        // 查询数据
        let result = sqlx::query_as::<_, VideoGen>(
            &format!(r#"SELECT * FROM `{}` WHERE task_id = ?"#, table_name)
        )
        .bind(task_id)
        .fetch_optional(&*self.db)
        .await;
        
        match result {
            Ok(video_gen) => Ok(video_gen),
            Err(err) => {
                log::error!("Failed to find VideoGen by id: {:?}", err);
                Err(anyhow::anyhow!("Failed to find VideoGen by id: {:?}", err))
            }
        }
    }
    
    // 列出用户的所有VideoGen
    pub async fn list_by_user(&self, user_id: &str) -> Result<Vec<VideoGen>> {
        // 获取表名
        let table_name = VideoGen::table_name(&VideoGen::default());
        
        let result = sqlx::query_as::<_, VideoGen>(
            &format!(r#"SELECT * FROM `{}` WHERE user_id = ?"#, table_name)
        )
        .bind(user_id)
        .fetch_all(&*self.db)
        .await;
        
        match result {
            Ok(video_gens) => Ok(video_gens),
            Err(err) => {
                log::error!("Failed to list VideoGens by user: {:?}", err);
                Err(anyhow::anyhow!("Failed to list VideoGens by user: {:?}", err))
            }
        }
    }
}