//! 设置父任务。
//!
//! docPath: <https://open.feishu.cn/document/uAjLw4CM/ukTMukTMukTM/task-v2/task/set_ancestor_task>

use crate::common::{TaskV2Endpoint, api_utils::*};
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    validate_required,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// 设置父任务请求体。
#[derive(Debug, Clone, Serialize, Default)]
pub struct SetAncestorTaskBody {
    /// 父任务 GUID。不设置时表示将任务转为独立任务。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ancestor_guid: Option<String>,
}

/// 设置父任务响应。
#[derive(Debug, Clone, Deserialize)]
pub struct SetAncestorTaskResponse {}

/// 设置父任务请求。
#[derive(Debug, Clone)]
pub struct SetAncestorTaskRequest {
    config: Arc<Config>,
    task_guid: String,
    body: SetAncestorTaskBody,
}

impl SetAncestorTaskRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>, task_guid: impl Into<String>) -> Self {
        Self {
            config,
            task_guid: task_guid.into(),
            body: SetAncestorTaskBody::default(),
        }
    }

    /// 设置父任务 GUID。
    pub fn ancestor_guid(mut self, ancestor_guid: impl Into<String>) -> Self {
        self.body.ancestor_guid = Some(ancestor_guid.into());
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<SetAncestorTaskResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<SetAncestorTaskResponse> {
        validate_required!(self.task_guid.trim(), "任务 GUID 不能为空");

        let api_endpoint = TaskV2Endpoint::TaskSetAncestorTask(self.task_guid.clone());
        let mut request = ApiRequest::<SetAncestorTaskResponse>::post(api_endpoint.to_url());
        request = request.body(serialize_params(&self.body, "设置父任务")?);

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "设置父任务",
        )
        .await
    }
}

impl ApiResponseTrait for SetAncestorTaskResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn issue_194_set_ancestor_task_builder() {
        let request = SetAncestorTaskRequest::new(Arc::new(Config::default()), "task_123")
            .ancestor_guid("parent_123");

        assert_eq!(request.task_guid, "task_123");
        assert_eq!(request.body.ancestor_guid.as_deref(), Some("parent_123"));
    }
}

#[cfg(test)]
mod offline_thirtieth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_set_ancestor_task() {
        let local = Arc::new(Config::builder().app_id("ci").app_secret("ci").build());
        assert!(
            SetAncestorTaskRequest::new(local, " ")
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/task/v2/tasks/t1/set_ancestor_task"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": {}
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
        SetAncestorTaskRequest::new(config.clone(), "t1")
            .ancestor_guid("p1")
            .execute()
            .await
            .expect("set");
        SetAncestorTaskRequest::new(config, "t1")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
