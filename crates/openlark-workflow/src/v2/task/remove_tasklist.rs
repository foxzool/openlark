//! 任务移出清单
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/task-v2/task-remove_tasklist/create>

use crate::common::{api_endpoints::TaskApiV2, api_utils::*};
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    validate_required,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// 任务移出清单请求体
#[derive(Debug, Clone, Serialize, Default)]
pub struct RemoveTasklistBody {
    /// 任务清单 GUID
    pub tasklist_guid: String,
}

/// 任务移出清单响应
#[derive(Debug, Clone, Deserialize)]
pub struct RemoveTasklistResponse {
    /// 任务 GUID
    pub task_guid: String,
    /// 任务清单 GUID
    pub tasklist_guid: String,
}

/// 任务移出清单请求
#[derive(Debug, Clone)]
pub struct RemoveTasklistRequest {
    /// 配置信息
    config: Arc<Config>,
    /// 任务 GUID
    task_guid: String,
    /// 请求体
    body: RemoveTasklistBody,
}

impl RemoveTasklistRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>, task_guid: impl Into<String>) -> Self {
        Self {
            config,
            task_guid: task_guid.into(),
            body: RemoveTasklistBody::default(),
        }
    }

    /// 设置任务清单 GUID
    pub fn tasklist_guid(mut self, tasklist_guid: impl Into<String>) -> Self {
        self.body.tasklist_guid = tasklist_guid.into();
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<RemoveTasklistResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<RemoveTasklistResponse> {
        // 验证必填字段
        validate_required!(self.task_guid.trim(), "任务GUID不能为空");
        validate_required!(self.body.tasklist_guid.trim(), "任务清单GUID不能为空");

        let api_endpoint = TaskApiV2::TaskRemoveTasklist(self.task_guid.clone());
        let mut request = ApiRequest::<RemoveTasklistResponse>::post(api_endpoint.to_url());

        let request_body = &self.body;
        request = request.body(serialize_params(request_body, "任务移出清单")?);

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "任务移出清单",
        )
        .await
    }
}

impl ApiResponseTrait for RemoveTasklistResponse {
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
    fn test_remove_tasklist_builder() {
        let config = Arc::new(
            openlark_core::config::Config::builder()
                .app_id("test")
                .app_secret("test")
                .build(),
        );

        let request = RemoveTasklistRequest::new(config, "task_123").tasklist_guid("tasklist_456");

        assert_eq!(request.task_guid, "task_123");
        assert_eq!(request.body.tasklist_guid, "tasklist_456");
    }

    #[test]
    fn test_task_remove_tasklist_api_v2_url() {
        let endpoint = TaskApiV2::TaskRemoveTasklist("task_123".to_string());
        assert_eq!(
            endpoint.to_url(),
            "/open-apis/task/v2/tasks/task_123/remove_tasklist"
        );
    }
}

#[cfg(test)]
mod offline_twenty_eighth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_task_remove_tasklist() {
        let config = Arc::new(Config::builder().app_id("ci").app_secret("ci").build());
        assert!(
            RemoveTasklistRequest::new(config.clone(), " ")
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/task/v2/tasks/t1/remove_tasklist"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "task_guid": "t1", "tasklist_guid": "tl1" }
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
        RemoveTasklistRequest::new(config.clone(), "t1")
            .tasklist_guid("tl1")
            .execute()
            .await
            .expect("execute");
        RemoveTasklistRequest::new(config.clone(), "t1")
            .tasklist_guid("tl1")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
