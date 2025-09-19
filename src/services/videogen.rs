use std::sync::Arc;
use anyhow::Result;

use crate::models::VideoGen;
use crate::repositories::VideoGenRepository;

#[derive(Clone)]
pub struct VideoGenService {
    video_gen_repo: Arc<VideoGenRepository>,
}

impl VideoGenService {
    pub fn new(video_gen_repo: Arc<VideoGenRepository>) -> Self {
        Self {
            video_gen_repo,
        }
    }
    
    // 创建视频生成任务
    pub async fn create_video_gen(&self, mut video_gen: VideoGen) -> Result<VideoGen> {
        // 这里可以添加业务逻辑验证
        self.video_gen_repo.save(&mut video_gen).await?;
        Ok(video_gen)
    }
    
    // 更新视频生成任务
    pub async fn update_video_gen(&self, task_id: &str, mut video_gen: VideoGen) -> Result<()> {
        // 这里可以添加业务逻辑验证
        self.video_gen_repo.update(task_id, &mut video_gen).await?;
        Ok(())
    }
    
    // 获取视频生成任务详情
    pub async fn get_video_gen(&self, task_id: &str) -> Result<Option<VideoGen>> {
        self.video_gen_repo.find_by_id(task_id).await
    }
    
    // 获取用户的视频生成任务列表
    pub async fn get_user_video_gens(&self, user_id: &str) -> Result<Vec<VideoGen>> {
        self.video_gen_repo.list_by_user(user_id).await
    }
}