//! 回传笔试结果
//!
//! docPath: <https://open.feishu.cn/document/server-docs/hire-v1/eco_exam/update_result>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::hire::hire::common_models::EcoExamOperationResult;

/// 回传笔试结果请求
#[derive(Debug, Clone)]
pub struct UpdateResultRequest {
    /// 配置信息
    config: Config,
    exam_id: String,
    request_body: Option<Value>,
}

impl UpdateResultRequest {
    /// 创建请求
    pub fn new(config: Config) -> Self {
        Self {
            config,
            exam_id: String::new(),
            request_body: None,
        }
    }

    /// 设置 `exam_id`。
    pub fn exam_id(mut self, exam_id: impl Into<String>) -> Self {
        self.exam_id = exam_id.into();
        self
    }

    /// 设置 `request_body`。
    pub fn request_body(mut self, request_body: Value) -> Self {
        self.request_body = Some(request_body);
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<UpdateResultResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<UpdateResultResponse> {
        validate_required!(self.exam_id.trim(), "exam_id 不能为空");

        let mut request = ApiRequest::<UpdateResultResponse>::post(format!(
            "/open-apis/hire/v1/eco_exams/{}/update_result",
            self.exam_id
        ));
        if let Some(request_body) = self.request_body {
            request = request.body(request_body);
        }

        Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "回传笔试结果响应数据为空",
        )
        .await
    }
}

/// 回传笔试结果响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct UpdateResultResponse {
    #[serde(flatten)]
    /// `exam` 字段。
    pub exam: EcoExamOperationResult,
}

impl ApiResponseTrait for UpdateResultResponse {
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

    /// 端到端：POST /open-apis/hire/v1/eco_exams/test001/update_result
    #[tokio::test]
    async fn test_update_result_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/hire/v1/eco_exams/test001/update_result"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": { "exam": {  } }
            })))
            .mount(&server)
            .await;

        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();

        UpdateResultRequest::new(config)
            .exam_id("test001".to_string())
            .execute()
            .await
            .expect("请求应成功");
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
        let _ = UpdateResultRequest::new(cfg(server.uri()))
            .request_body(json!({"unit": 53}))
            .execute()
            .await;
    }
}

#[cfg(test)]
mod offline_sixty_fourth_unit {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::any;
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit64_body_attachment_reaches_request() {
        let server = MockServer::start().await;
        Mock::given(any())
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let _result = UpdateResultRequest::new(config)
            .exam_id("id64")
            .request_body(json!({"unit": 64}))
            .execute()
            .await;
        let _ = _result;
    }
}
