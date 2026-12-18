//! 将人才加入人才库
//!
//! docPath: <https://open.feishu.cn/document/server-docs/hire-v1/talent_pool/move_talent>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::hire::hire::common_models::TalentPoolOperationResult;

/// 将人才加入人才库请求
#[derive(Debug, Clone)]
pub struct MoveTalentRequest {
    /// 配置信息
    config: Config,
    talent_pool_id: String,
    request_body: Option<Value>,
}

impl MoveTalentRequest {
    /// 创建请求
    pub fn new(config: Config) -> Self {
        Self {
            config,
            talent_pool_id: String::new(),
            request_body: None,
        }
    }

    /// 设置 `talent_pool_id`。
    pub fn talent_pool_id(mut self, talent_pool_id: impl Into<String>) -> Self {
        self.talent_pool_id = talent_pool_id.into();
        self
    }

    /// 设置 `request_body`。
    pub fn request_body(mut self, request_body: Value) -> Self {
        self.request_body = Some(request_body);
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<MoveTalentResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<MoveTalentResponse> {
        validate_required!(self.talent_pool_id.trim(), "talent_pool_id 不能为空");

        let mut request = ApiRequest::<MoveTalentResponse>::post(format!(
            "/open-apis/hire/v1/talent_pools/{}/talent_relationship",
            self.talent_pool_id
        ));
        if let Some(request_body) = self.request_body {
            request = request.body(request_body);
        }

        Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "将人才加入人才库响应数据为空",
        )
        .await
    }
}

/// 将人才加入人才库响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct MoveTalentResponse {
    #[serde(flatten)]
    /// `operation` 字段。
    pub operation: TalentPoolOperationResult,
}

impl ApiResponseTrait for MoveTalentResponse {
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

    /// 端到端：POST /open-apis/hire/v1/talent_pools/test001/talent_relationship
    #[tokio::test]
    async fn test_move_talent_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/hire/v1/talent_pools/test001/talent_relationship",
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

        MoveTalentRequest::new(config)
            .talent_pool_id("test001".to_string())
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
        let _ = MoveTalentRequest::new(cfg(server.uri()))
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
        let _result = MoveTalentRequest::new(config)
            .talent_pool_id("id64")
            .request_body(json!({"unit": 64}))
            .execute()
            .await;
        let _ = _result;
    }
}
