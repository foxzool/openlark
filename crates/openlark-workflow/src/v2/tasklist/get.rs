//! 获取任务清单详情
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/task-v2/tasklist/get>

use crate::common::api_endpoints::TaskApiV2;
use crate::v2::tasklist::models::GetTasklistResponse;
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    validate_required,
};
use std::sync::Arc;

/// 获取任务清单请求
#[derive(Debug, Clone)]
pub struct GetTasklistRequest {
    /// 配置信息
    config: Arc<Config>,
    /// 任务清单 GUID
    tasklist_guid: String,
}

impl GetTasklistRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>, tasklist_guid: String) -> Self {
        Self {
            config,
            tasklist_guid,
        }
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<GetTasklistResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<GetTasklistResponse> {
        // 验证必填字段
        validate_required!(self.tasklist_guid.trim(), "任务清单GUID不能为空");

        let api_endpoint = TaskApiV2::TasklistGet(self.tasklist_guid.clone());
        let request = ApiRequest::<GetTasklistResponse>::get(api_endpoint.to_url());

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "获取任务清单",
        )
        .await
    }
}

impl ApiResponseTrait for GetTasklistResponse {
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
    fn test_get_tasklist_request() {
        let config = openlark_core::config::Config::builder()
            .app_id("test")
            .app_secret("test")
            .build();

        let request = GetTasklistRequest::new(Arc::new(config), "tasklist_123".to_string());

        assert_eq!(request.tasklist_guid, "tasklist_123");
    }
}

#[cfg(test)]
mod offline_thirty_first_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_tasklist_get() {
        let local = Arc::new(Config::builder().app_id("ci").app_secret("ci").build());
        assert!(
            GetTasklistRequest::new(local, " ".to_string())
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/task/v2/tasklists/tl1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "tasklist_guid": "tl1", "summary": "清单", "created_at": "1", "updated_at": "1" }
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
        GetTasklistRequest::new(config.clone(), "tl1".to_string())
            .execute()
            .await
            .expect("ok");
        GetTasklistRequest::new(config, "tl1".to_string())
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
