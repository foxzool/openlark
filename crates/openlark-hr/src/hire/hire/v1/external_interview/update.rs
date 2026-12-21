//! 更新外部面试
//!
//! docPath: <https://open.feishu.cn/document/server-docs/hire-v1/external_interview/update>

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

use crate::hire::hire::common_models::ExternalInterview;

/// 更新外部面试请求
#[derive(Debug, Clone)]
pub struct UpdateRequest {
    /// 配置信息
    config: Config,
    external_interview_id: String,
    request_body: Option<Value>,
}

impl UpdateRequest {
    /// 创建请求
    pub fn new(config: Config) -> Self {
        Self {
            config,
            external_interview_id: String::new(),
            request_body: None,
        }
    }

    /// 设置 `external_interview_id`。
    pub fn external_interview_id(mut self, external_interview_id: impl Into<String>) -> Self {
        self.external_interview_id = external_interview_id.into();
        self
    }

    /// 设置 `request_body`。
    pub fn request_body(mut self, request_body: Value) -> Self {
        self.request_body = Some(request_body);
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<UpdateResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<UpdateResponse> {
        validate_required!(
            self.external_interview_id.trim(),
            "external_interview_id 不能为空"
        );

        let mut request = ApiRequest::<UpdateResponse>::put(format!(
            "/open-apis/hire/v1/external_interviews/{}",
            self.external_interview_id
        ));
        if let Some(request_body) = self.request_body {
            request = request.body(request_body);
        }

        Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "更新外部面试响应数据为空",
        )
        .await
    }
}

/// 更新外部面试响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct UpdateResponse {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// `external_interview` 字段（官方响应 data 下唯一容器）。
    pub external_interview: Option<ExternalInterview>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// `external_interview_id` 字段（旧版平铺字段，官方现行响应中不存在，保留以兼容既有消费者）。
    pub external_interview_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// `application_id` 字段（旧版平铺字段，官方现行响应中不存在，保留以兼容既有消费者）。
    pub application_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// `result` 字段（旧版平铺字段，官方现行响应中不存在，保留以兼容既有消费者）。
    pub result: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// `success` 字段（旧版平铺字段，官方现行响应中不存在，保留以兼容既有消费者）。
    pub success: Option<bool>,
    #[serde(default, flatten)]
    /// 扩展字段。
    pub extra: HashMap<String, Value>,
}

impl ApiResponseTrait for UpdateResponse {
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

    /// 端到端：PUT /open-apis/hire/v1/external_interviews/test001
    #[tokio::test]
    async fn test_update_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("PUT"))
            .and(path("/open-apis/hire/v1/external_interviews/test001"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "ok",
                "data": {
                    "external_interview": {
                        "external_application_id": "6960663240925956437",
                        "id": "6960663240925956436",
                        "participate_status": 1,
                        "begin_time": 1618500278638i64,
                        "end_time": 1618500278639i64,
                        "interview_assessments": [
                            {
                                "id": "6989181065243969836",
                                "username": "张三",
                                "conclusion": 1,
                                "assessment_dimension_list": [
                                    {
                                        "score": 99,
                                        "option": "选项1",
                                        "options": ["选项1"],
                                        "content": "面试内容结果补充",
                                        "assessment_type": 1,
                                        "title": "心理测试",
                                        "description": "心理测试描述"
                                    }
                                ],
                                "content": "面试内容结果补充"
                            }
                        ]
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

        let resp = UpdateRequest::new(config)
            .external_interview_id("test001".to_string())
            .execute()
            .await
            .expect("请求应成功");
        let interview = resp
            .external_interview
            .expect("应返回 external_interview 容器");
        assert_eq!(interview.id.as_deref(), Some("6960663240925956436"));
        assert_eq!(interview.participate_status, Some(1));
        assert_eq!(interview.begin_time, Some(1618500278638));
        let assessment = interview
            .interview_assessments
            .as_ref()
            .and_then(|l| l.first())
            .expect("应返回面试评价列表");
        assert_eq!(assessment.username.as_deref(), Some("张三"));
        let dimension = assessment
            .assessment_dimension_list
            .as_ref()
            .and_then(|l| l.first())
            .expect("应返回评价维度列表");
        assert_eq!(dimension.score, Some(99));
        assert_eq!(dimension.title.as_deref(), Some("心理测试"));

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
    async fn unit52_external_interview_body() {
        let server = MockServer::start().await;
        mock_any(&server).await;
        let _ = UpdateRequest::new(cfg(server.uri()))
            .external_interview_id("iv52")
            .request_body(json!({"status": 1}))
            .execute()
            .await;
    }

    #[tokio::test]
    async fn unit61_empty_id_is_rejected() {
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .build();
        let err = UpdateRequest::new(config)
            .execute()
            .await
            .expect_err("empty id");
        assert!(err.to_string().contains("external_interview_id"), "{err}");
    }
}
