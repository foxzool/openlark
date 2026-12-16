//! 获取指定任务（v1）
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/task-v1/task/get>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
};
use serde::Deserialize;
use std::sync::Arc;

/// 任务信息（v1）
#[derive(Debug, Clone, Deserialize)]
/// 任务详情。
pub struct TaskV1 {
    /// 任务 ID
    pub id: String,
    /// 任务标题
    pub summary: String,
    /// 任务描述
    #[serde(default)]
    /// 任务描述。
    pub description: Option<String>,
    /// 任务开始时间
    #[serde(default)]
    /// 任务开始时间。
    pub start: Option<String>,
    /// 任务截止时间
    #[serde(default)]
    /// 任务截止时间。
    pub due: Option<String>,
    /// 任务优先级（1-5）
    #[serde(default)]
    /// 任务优先级。
    pub priority: Option<i32>,
    /// 任务是否完成
    pub is_completed: bool,
    /// 创建时间
    pub created_at: String,
    /// 更新时间
    pub updated_at: String,
}

/// 获取任务响应（v1）
#[derive(Debug, Clone, Deserialize)]
/// 获取任务响应。
pub struct GetTaskResponseV1 {
    /// 任务信息
    pub task: TaskV1,
}

/// 获取任务请求（v1）
#[derive(Debug, Clone)]
/// 获取任务请求构建器。
pub struct GetTaskRequestV1 {
    config: Arc<Config>,
    task_id: String,
}

impl GetTaskRequestV1 {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>, task_id: impl Into<String>) -> Self {
        Self {
            config,
            task_id: task_id.into(),
        }
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<GetTaskResponseV1> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<GetTaskResponseV1> {
        let api_endpoint = crate::common::api_endpoints::TaskApiV1::TaskGet(self.task_id);
        let request = ApiRequest::<GetTaskResponseV1>::get(api_endpoint.to_url());

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "响应数据为空",
        )
        .await
    }
}

impl ApiResponseTrait for GetTaskResponseV1 {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use std::sync::Arc;

    use super::*;

    #[test]
    fn test_get_task_v1_builder() {
        let config = Arc::new(
            openlark_core::config::Config::builder()
                .app_id("test")
                .app_secret("test")
                .build(),
        );

        let request = GetTaskRequestV1::new(config, "test_task_id");
        assert_eq!(request.task_id, "test_task_id");
    }

    #[test]
    fn test_task_api_v1_get_url() {
        let endpoint = crate::common::api_endpoints::TaskApiV1::TaskGet("task_123".to_string());
        assert_eq!(endpoint.to_url(), "/open-apis/task/v1/tasks/task_123");
    }
}

#[cfg(test)]
mod offline_thirty_second_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_task_get_v1() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/task/v1/tasks/t1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "task": { "id": "t1", "summary": "任务", "is_completed": false, "created_at": "1", "updated_at": "1" } }
            })))
            .mount(&server).await;
        let config = Arc::new(
            Config::builder()
                .app_id("ci")
                .app_secret("ci")
                .base_url(server.uri())
                .enable_token_cache(false)
                .build(),
        );
        GetTaskRequestV1::new(config.clone(), "t1")
            .execute()
            .await
            .expect("ok");
        GetTaskRequestV1::new(config, "t1")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
