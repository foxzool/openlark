//! 创建外部面评
//!
//! docPath: <https://open.feishu.cn/document/server-docs/hire-v1/external_interview_assessment/create>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

use crate::hire::hire::common_models::ExternalInterviewAssessment;

/// 创建外部面评请求
#[derive(Debug, Clone)]
pub struct CreateRequest {
    /// 配置信息
    config: Config,
    request_body: Option<Value>,
}

impl CreateRequest {
    /// 创建请求
    pub fn new(config: Config) -> Self {
        Self {
            config,
            request_body: None,
        }
    }

    /// 设置 `request_body`。
    pub fn request_body(mut self, request_body: Value) -> Self {
        self.request_body = Some(request_body);
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<CreateResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<CreateResponse> {
        let mut request =
            ApiRequest::<CreateResponse>::post("/open-apis/hire/v1/external_interview_assessments");
        if let Some(request_body) = self.request_body {
            request = request.body(request_body);
        }

        Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "创建外部面评响应数据为空",
        )
        .await
    }
}

/// 创建外部面评响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct CreateResponse {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 外部面评信息。
    pub external_interview_assessment: Option<ExternalInterviewAssessment>,
    #[serde(default, flatten)]
    /// 扩展字段。
    pub extra: HashMap<String, Value>,
}

impl ApiResponseTrait for CreateResponse {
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

    /// 端到端：POST /open-apis/hire/v1/external_interview_assessments，响应按官方 `data.external_interview_assessment` 形状解析。
    #[tokio::test]
    async fn test_create_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/hire/v1/external_interview_assessments"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "external_interview_assessment": {
                        "id": "6989181065243969836",
                        "username": "shaojiale",
                        "conclusion": 1,
                        "assessment_dimension_list": [
                            {
                                "score": 99,
                                "option": "opt",
                                "options": ["opt"],
                                "content": "content",
                                "assessment_type": 1,
                                "title": "title",
                                "description": "desc"
                            }
                        ],
                        "content": "hello world",
                        "external_interview_id": "6986199832494934316"
                    }
                }
            })))
            .mount(&server)
            .await;

        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();

        let resp = CreateRequest::new(config)
            .execute()
            .await
            .expect("请求应成功");

        let assessment = resp
            .external_interview_assessment
            .expect("应解析出 external_interview_assessment");
        assert_eq!(assessment.id.as_deref(), Some("6989181065243969836"));
        assert_eq!(assessment.username.as_deref(), Some("shaojiale"));
        assert_eq!(assessment.conclusion, Some(1));
        assert_eq!(assessment.content.as_deref(), Some("hello world"));
        assert_eq!(
            assessment.external_interview_id.as_deref(),
            Some("6986199832494934316")
        );
        let dimension = assessment
            .assessment_dimension_list
            .as_ref()
            .and_then(|l| l.first())
            .expect("应解析出 assessment_dimension_list");
        assert_eq!(dimension.score, Some(99));
        assert_eq!(dimension.title.as_deref(), Some("title"));

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
    }
}

#[cfg(test)]
mod offline_fifty_third_reachable {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::method;
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn cfg(base: impl Into<String>) -> Config {
        Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(base)
            .enable_token_cache(false)
            .build()
    }

    #[tokio::test]
    async fn unit53_reachable_setters_and_execute() {
        let server = MockServer::start().await;
        for verb in ["GET", "POST", "PUT", "PATCH", "DELETE"] {
            Mock::given(method(verb))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "code": 0, "msg": "success", "data": {}
                })))
                .mount(&server)
                .await;
        }
        let _ = CreateRequest::new(cfg(server.uri()))
            .request_body(json!({"unit": 53}))
            .execute()
            .await;
    }
}
