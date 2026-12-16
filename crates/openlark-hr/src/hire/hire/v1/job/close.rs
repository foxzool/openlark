//! 关闭职位
//!
//! docPath: <https://open.feishu.cn/document/server-docs/hire-v1/job/close>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

/// 关闭职位请求
#[derive(Debug, Clone)]
pub struct CloseRequest {
    job_id: String,
    /// 配置信息
    config: Config,
}

impl CloseRequest {
    /// 创建请求
    pub fn new(config: Config, job_id: String) -> Self {
        Self { job_id, config }
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<CloseResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<CloseResponse> {
        use crate::common::api_endpoints::HireApiV1;

        validate_required!(self.job_id.trim(), "职位 ID 不能为空");

        let api_endpoint = HireApiV1::JobClose(self.job_id);
        let request = ApiRequest::<CloseResponse>::post(api_endpoint.to_url());
        Transport::request_typed(request, &self.config, Some(option), "关闭职位响应数据为空").await
    }
}

/// 关闭职位响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct CloseResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// `job_id` 字段。
    pub job_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// `result` 字段。
    pub result: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// `success` 字段。
    pub success: Option<bool>,
    #[serde(default, flatten)]
    /// 扩展字段。
    pub extra: HashMap<String, Value>,
}

impl ApiResponseTrait for CloseResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;
    use openlark_core::testing::prelude::TestConfigBuilder;

    #[test]
    fn test_close_request_builder_new() {
        let request = CloseRequest::new(TestConfigBuilder::new().build(), "test".to_string());
        let _ = request;
    }
}

#[cfg(test)]
mod offline_thirty_eighth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_job_close() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(
            CloseRequest::new(config, " ".to_string())
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/hire/v1/jobs/job1/close"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "job_id": "job1", "success": true }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        CloseRequest::new(config.clone(), "job1".to_string())
            .execute()
            .await
            .expect("close");
        CloseRequest::new(config, "job1".to_string())
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
        assert_eq!(CloseResponse::data_format(), ResponseFormat::Data);
    }
}
