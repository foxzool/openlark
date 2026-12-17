//! 更新外部面评
//!
//! docPath: <https://open.feishu.cn/document/server-docs/hire-v1/external_interview_assessment/patch>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::hire::hire::common_models::{
    ExternalInterviewAssessment, ExternalInterviewAssessmentResult,
};

/// 更新外部面评请求
#[derive(Debug, Clone)]
pub struct PatchRequest {
    /// 配置信息
    config: Config,
    external_interview_assessment_id: String,
    request_body: Option<Value>,
}

impl PatchRequest {
    /// 创建请求
    pub fn new(config: Config) -> Self {
        Self {
            config,
            external_interview_assessment_id: String::new(),
            request_body: None,
        }
    }

    /// 提供 `external_interview_assessment_id` 能力。
    pub fn external_interview_assessment_id(
        mut self,
        external_interview_assessment_id: impl Into<String>,
    ) -> Self {
        self.external_interview_assessment_id = external_interview_assessment_id.into();
        self
    }

    /// 设置 `request_body`。
    pub fn request_body(mut self, request_body: Value) -> Self {
        self.request_body = Some(request_body);
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<PatchResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<PatchResponse> {
        validate_required!(
            self.external_interview_assessment_id.trim(),
            "external_interview_assessment_id 不能为空"
        );

        let mut request = ApiRequest::<PatchResponse>::patch(format!(
            "/open-apis/hire/v1/external_interview_assessments/{}",
            self.external_interview_assessment_id
        ));
        if let Some(request_body) = self.request_body {
            request = request.body(request_body);
        }

        Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "更新外部面评响应数据为空",
        )
        .await
    }
}

/// 更新外部面评响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct PatchResponse {
    #[serde(flatten)]
    /// `assessment` 字段。
    pub assessment: ExternalInterviewAssessmentResult,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 外部面评信息（官方 `data.external_interview_assessment` 容器）。
    pub external_interview_assessment: Option<ExternalInterviewAssessment>,
}

impl ApiResponseTrait for PatchResponse {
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

    /// 端到端：PATCH /open-apis/hire/v1/external_interview_assessments/test001
    #[tokio::test]
    async fn test_patch_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("PATCH"))
            .and(path(
                "/open-apis/hire/v1/external_interview_assessments/test001",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success",
                "data": {
                    "external_interview_assessment": {
                        "id": "6989181065243969836",
                        "username": "shaojiale",
                        "conclusion": 1,
                        "assessment_dimension_list": [
                            {
                                "score": 99,
                                "option": "opt",
                                "options": ["opt1"],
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

        let resp = PatchRequest::new(config)
            .external_interview_assessment_id("test001".to_string())
            .execute()
            .await
            .expect("请求应成功");
        let assessment = resp
            .external_interview_assessment
            .as_ref()
            .expect("external_interview_assessment 应被类型化解析");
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
            .expect("assessment_dimension_list 应被类型化解析");
        assert_eq!(dimension.score, Some(99));
        assert_eq!(dimension.assessment_type, Some(1));

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
    }
}

#[cfg(test)]
mod offline_fifty_second_reachable {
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

    async fn mock_any(server: &MockServer) {
        for verb in ["GET", "POST", "PUT", "PATCH", "DELETE"] {
            Mock::given(method(verb))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "code": 0, "msg": "success", "data": {}
                })))
                .mount(server)
                .await;
        }
    }

    #[tokio::test]
    async fn unit52_external_interview_assessment_body() {
        let server = MockServer::start().await;
        mock_any(&server).await;
        let _ = PatchRequest::new(cfg(server.uri()))
            .external_interview_assessment_id("assess52")
            .request_body(json!({"score": 1}))
            .execute()
            .await;
    }

    #[tokio::test]
    async fn unit61_empty_id_is_rejected() {
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .build();
        let err = PatchRequest::new(config)
            .execute()
            .await
            .expect_err("empty id");
        assert!(
            err.to_string().contains("external_interview_assessment_id"),
            "{err}"
        );
    }
}
