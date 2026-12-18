//! 删除任务
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/task-v2/task/delete>

use crate::common::api_endpoints::TaskApiV2;
use crate::v2::task::models::DeleteTaskResponse;
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    validate_required,
};
use std::sync::Arc;

/// 删除任务请求
#[derive(Debug, Clone)]
pub struct DeleteTaskRequest {
    /// 配置信息
    config: Arc<Config>,
    /// 任务 GUID
    task_guid: String,
}

impl DeleteTaskRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>, task_guid: String) -> Self {
        Self { config, task_guid }
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<DeleteTaskResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<DeleteTaskResponse> {
        // 验证必填字段
        validate_required!(self.task_guid.trim(), "任务GUID不能为空");

        let api_endpoint = TaskApiV2::TaskDelete(self.task_guid.clone());
        let request = ApiRequest::<DeleteTaskResponse>::delete(api_endpoint.to_url());

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "删除任务",
        )
        .await
    }
}

impl ApiResponseTrait for DeleteTaskResponse {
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
    fn test_delete_task_request() {
        let config = openlark_core::config::Config::builder()
            .app_id("test")
            .app_secret("test")
            .build();

        let request = DeleteTaskRequest::new(Arc::new(config), "task_123".to_string());

        assert_eq!(request.task_guid, "task_123");
    }
}

#[cfg(test)]
mod offline_thirty_first_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_task_delete() {
        let local = Arc::new(Config::builder().app_id("ci").app_secret("ci").build());
        assert!(
            DeleteTaskRequest::new(local, " ".to_string())
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path("/open-apis/task/v2/tasks/t1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "success": true, "task_guid": "t1" }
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
        DeleteTaskRequest::new(config.clone(), "t1".to_string())
            .execute()
            .await
            .expect("ok");
        DeleteTaskRequest::new(config, "t1".to_string())
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
