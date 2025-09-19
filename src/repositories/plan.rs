use sqlx::{MySqlPool, QueryBuilder, Error as SqlxError};
use std::sync::Arc;
use chrono::{DateTime, Utc};
use anyhow::Result;

use crate::models::Plan;
use crate::utils::decode_time::decode_time;

#[derive(Clone)]
pub struct PlanRepository {
    db: Arc<MySqlPool>,
}

impl PlanRepository {
    pub fn new(db: Arc<MySqlPool>) -> Self {
        Self {
            db,
        }
    }
    
    // 保存Plan数据
    pub async fn save(&self, plan: &mut Plan) -> Result<()> {
        let now = Utc::now();
        
        // 设置创建时间和更新时间
        if plan.create_time.is_none() {
            plan.create_time = Some(now);
        }
        if plan.update_time.is_none() {
            plan.update_time = Some(now);
        }
        
        // 获取表名
        let table_name = if let Some(create_time) = &plan.create_time {
            Plan::table_name_split(&Plan::default(), create_time)
        } else {
            Plan::table_name(&Plan::default())
        };
        
        // 构建插入语句
        let result = sqlx::query(
            &format!(r#"
                INSERT INTO `{}` (
                    plan_id, user_id, plan_type, plan_name, images, prompt, 
                    step, status, analyse, clip_script, clip_frames, clip_videos, 
                    reason, final_video, ext_data, create_time, update_time
                )
                VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#, table_name)
        )
        .bind(&plan.plan_id)
        .bind(&plan.user_id)
        .bind(plan.plan_type)
        .bind(&plan.plan_name)
        .bind(&plan.images)
        .bind(&plan.prompt)
        .bind(plan.step)
        .bind(plan.status)
        .bind(&plan.analyse)
        .bind(&plan.clip_script)
        .bind(&plan.clip_frames)
        .bind(&plan.clip_videos)
        .bind(&plan.reason)
        .bind(&plan.final_video)
        .bind(&plan.ext_data)
        .bind(plan.create_time)
        .bind(plan.update_time)
        .execute(&*self.db)
        .await;
        
        match result {
            Ok(_) => Ok(()),
            Err(err) => {
                log::error!("Failed to save plan: {:?}", err);
                Err(anyhow::anyhow!("Failed to save plan: {:?}", err))
            }
        }
    }
    
    // 更新Plan数据
    pub async fn update(&self, plan_id: &str, plan: &mut Plan) -> Result<()> {
        // 设置更新时间
        plan.update_time = Some(Utc::now());
        
        // 获取表名
        let table_name = Plan::table_name(&Plan::default());
        
        // 构建更新语句
        let result = sqlx::query(
            &format!(r#"
                UPDATE `{}` SET
                    user_id = ?, plan_type = ?, plan_name = ?, images = ?, prompt = ?, 
                    step = ?, status = ?, analyse = ?, clip_script = ?, clip_frames = ?, 
                    clip_videos = ?, reason = ?, final_video = ?, ext_data = ?, update_time = ?
                WHERE plan_id = ?
            "#, table_name)
        )
        .bind(&plan.user_id)
        .bind(plan.plan_type)
        .bind(&plan.plan_name)
        .bind(&plan.images)
        .bind(&plan.prompt)
        .bind(plan.step)
        .bind(plan.status)
        .bind(&plan.analyse)
        .bind(&plan.clip_script)
        .bind(&plan.clip_frames)
        .bind(&plan.clip_videos)
        .bind(&plan.reason)
        .bind(&plan.final_video)
        .bind(&plan.ext_data)
        .bind(plan.update_time)
        .bind(plan_id)
        .execute(&*self.db)
        .await;
        
        match result {
            Ok(_) => Ok(()),
            Err(err) => {
                log::error!("Failed to update plan: {:?}", err);
                Err(anyhow::anyhow!("Failed to update plan: {:?}", err))
            }
        }
    }
    
    // 通过ID查找Plan
    pub async fn find_by_id(&self, plan_id: &str) -> Result<Option<Plan>> {
        // 获取表名
        let table_name = Plan::table_name(&Plan::default());
        
        // 查询数据
        let result = sqlx::query_as::<_, Plan>(
            &format!(r#"SELECT * FROM `{}` WHERE plan_id = ?"#, table_name)
        )
        .bind(plan_id)
        .fetch_optional(&*self.db)
        .await;
        
        match result {
            Ok(plan) => Ok(plan),
            Err(err) => {
                log::error!("Failed to find plan by id: {:?}", err);
                Err(anyhow::anyhow!("Failed to find plan by id: {:?}", err))
            }
        }
    }
    
    // 列出用户的所有Plan（带分页）
    pub async fn list_by_user(&self, user_id: &str, page_num: i32, page_size: i32) -> Result<Vec<Plan>> {
        // 获取表名
        let table_name = Plan::table_name(&Plan::default());
        
        let offset = (page_num - 1) * page_size;
        
        let result = sqlx::query_as::<_, Plan>(
            &format!(r#"SELECT * FROM `{}` WHERE user_id = ? ORDER BY create_time DESC LIMIT ? OFFSET ?"#, table_name)
        )
        .bind(user_id)
        .bind(page_size as u64)
        .bind(offset as u64)
        .fetch_all(&*self.db)
        .await;
        
        match result {
            Ok(plans) => Ok(plans),
            Err(err) => {
                log::error!("Failed to list plans by user: {:?}", err);
                Err(anyhow::anyhow!("Failed to list plans by user: {:?}", err))
            }
        }
    }
}