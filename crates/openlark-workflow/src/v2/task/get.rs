//! 获取任务详情
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/task-v2/task/get>

use crate::common::api_endpoints::TaskApiV2;
use crate::v2::task::models::GetTaskResponse;
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    validate_required,
};
use std::sync::Arc;

/// 获取任务请求
#[derive(Debug, Clone)]
pub struct GetTaskRequest {
    /// 配置信息
    config: Arc<Config>,
    /// 任务 GUID
    task_guid: String,
}

impl GetTaskRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>, task_guid: String) -> Self {
        Self { config, task_guid }
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<GetTaskResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<GetTaskResponse> {
        // 验证必填字段
        validate_required!(self.task_guid.trim(), "任务GUID不能为空");

        let api_endpoint = TaskApiV2::TaskGet(self.task_guid.clone());
        let request = ApiRequest::<GetTaskResponse>::get(api_endpoint.to_url());

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "获取任务",
        )
        .await
    }
}

impl ApiResponseTrait for GetTaskResponse {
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
    fn test_get_task_request() {
        let config = openlark_core::config::Config::builder()
            .app_id("test")
            .app_secret("test")
            .build();

        let request = GetTaskRequest::new(Arc::new(config), "task_123".to_string());

        assert_eq!(request.task_guid, "task_123");
    }
}

#[cfg(test)]
mod offline_thirty_first_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_task_get() {
        let local = Arc::new(Config::builder().app_id("ci").app_secret("ci").build());
        assert!(
            GetTaskRequest::new(local, " ".to_string())
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/task/v2/tasks/t1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "task_guid": "t1", "summary": "任务", "status": "todo", "created_at": "1", "updated_at": "1" }
            })))
            .mount(&server)
            .await;
        let config = Arc::new(
            Config::builder()
                .app_id("ci")
                .app_secret("ci")
                .base_url(server.uri())
                .enable_token_cache(false)
                .build(),
        );
        GetTaskRequest::new(config.clone(), "t1".to_string())
            .execute()
            .await
            .expect("ok");
        GetTaskRequest::new(config, "t1".to_string())
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
