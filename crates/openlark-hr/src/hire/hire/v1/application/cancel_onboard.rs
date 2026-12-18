//! 取消候选人入职
//!
//! docPath: <https://open.feishu.cn/document/server-docs/hire-v1/application/cancel_onboard>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::hire::hire::common_models::ApplicationOperationResult;

/// 取消候选人入职请求
#[derive(Debug, Clone)]
pub struct CancelOnboardRequest {
    /// 配置信息
    config: Config,
    application_id: String,
    request_body: Value,
}

impl CancelOnboardRequest {
    /// 创建请求
    pub fn new(config: Config) -> Self {
        Self {
            config,
            application_id: String::new(),
            request_body: Value::Null,
        }
    }

    /// 设置 `application_id`。
    pub fn application_id(mut self, application_id: String) -> Self {
        self.application_id = application_id;
        self
    }

    /// 设置 `request_body`。
    pub fn request_body(mut self, request_body: Value) -> Self {
        self.request_body = request_body;
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<CancelOnboardResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<CancelOnboardResponse> {
        use crate::common::api_endpoints::HireApiV1;

        validate_required!(self.application_id.trim(), "投递 ID 不能为空");
        if self.request_body.is_null() {
            return Err(openlark_core::error::validation_error(
                "请求体不能为空",
                "取消候选人入职时 request_body 为必填参数",
            ));
        }

        let api_endpoint = HireApiV1::ApplicationCancelOnboard(self.application_id.clone());
        let request = ApiRequest::<CancelOnboardResponse>::post(api_endpoint.to_url())
            .body(self.request_body);
        Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "取消候选人入职响应数据为空",
        )
        .await
    }
}

/// 取消候选人入职响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct CancelOnboardResponse {
    #[serde(flatten)]
    /// `operation` 字段。
    pub operation: ApplicationOperationResult,
}

impl ApiResponseTrait for CancelOnboardResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::MockServer;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, ResponseTemplate};

    /// 端到端：POST /open-apis/hire/v1/applications/test001/cancel_onboard
    #[tokio::test]
    async fn test_cancel_onboard_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/hire/v1/applications/test001/cancel_onboard",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": { "operation": {  } }
            })))
            .mount(&server)
            .await;

        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();

        CancelOnboardRequest::new(config)
            .application_id("test001".to_string())
            .request_body(json!({"k": "v"}))
            .execute()
            .await
            .expect("请求应成功");

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
    }

    #[tokio::test]
    async fn unit60_missing_request_body_is_rejected() {
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .build();
        let err = CancelOnboardRequest::new(config)
            .application_id("test001".to_string())
            .execute()
            .await
            .expect_err("missing request_body");
        assert!(err.to_string().contains("request_body"), "{err}");
    }
}
