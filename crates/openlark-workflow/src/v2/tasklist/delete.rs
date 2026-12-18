//! 删除任务清单
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/task-v2/tasklist/delete>

use crate::common::api_endpoints::TaskApiV2;
use crate::v2::tasklist::models::DeleteTasklistResponse;
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    validate_required,
};
use std::sync::Arc;

/// 删除任务清单请求
#[derive(Debug, Clone)]
pub struct DeleteTasklistRequest {
    /// 配置信息
    config: Arc<Config>,
    /// 任务清单 GUID
    tasklist_guid: String,
}

impl DeleteTasklistRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>, tasklist_guid: String) -> Self {
        Self {
            config,
            tasklist_guid,
        }
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<DeleteTasklistResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<DeleteTasklistResponse> {
        // 验证必填字段
        validate_required!(self.tasklist_guid.trim(), "任务清单GUID不能为空");

        let api_endpoint = TaskApiV2::TasklistDelete(self.tasklist_guid.clone());
        let request = ApiRequest::<DeleteTasklistResponse>::delete(api_endpoint.to_url());

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "删除任务清单",
        )
        .await
    }
}

impl ApiResponseTrait for DeleteTasklistResponse {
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
    fn test_delete_tasklist_request() {
        let config = openlark_core::config::Config::builder()
            .app_id("test")
            .app_secret("test")
            .build();

        let request = DeleteTasklistRequest::new(Arc::new(config), "tasklist_123".to_string());

        assert_eq!(request.tasklist_guid, "tasklist_123");
    }
}

#[cfg(test)]
mod offline_thirty_first_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_tasklist_delete() {
        let local = Arc::new(Config::builder().app_id("ci").app_secret("ci").build());
        assert!(
            DeleteTasklistRequest::new(local, " ".to_string())
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path("/open-apis/task/v2/tasklists/tl1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "success": true, "tasklist_guid": "tl1" }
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
        DeleteTasklistRequest::new(config.clone(), "tl1".to_string())
            .execute()
            .await
            .expect("ok");
        DeleteTasklistRequest::new(config, "tl1".to_string())
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
