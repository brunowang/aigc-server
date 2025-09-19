use std::sync::Arc;
use anyhow::Result;

use crate::models::Plan;
use crate::repositories::PlanRepository;

#[derive(Clone)]
pub struct PlanService {
    plan_repo: Arc<PlanRepository>,
}

impl PlanService {
    pub fn new(plan_repo: Arc<PlanRepository>) -> Self {
        Self {
            plan_repo,
        }
    }
    
    // 创建计划
    pub async fn create_plan(&self, mut plan: Plan) -> Result<Plan> {
        // 这里可以添加业务逻辑验证
        self.plan_repo.save(&mut plan).await?;
        Ok(plan)
    }
    
    // 更新计划
    pub async fn update_plan(&self, plan_id: &str, mut plan: Plan) -> Result<()> {
        // 这里可以添加业务逻辑验证
        self.plan_repo.update(plan_id, &mut plan).await?;
        Ok(())
    }
    
    // 获取计划详情
    pub async fn get_plan(&self, plan_id: &str) -> Result<Option<Plan>> {
        self.plan_repo.find_by_id(plan_id).await
    }
    
    // 获取用户的计划列表
    pub async fn get_user_plans(&self, user_id: &str, page_num: i32, page_size: i32) -> Result<Vec<Plan>> {
        self.plan_repo.list_by_user(user_id, page_num, page_size).await
    }
}