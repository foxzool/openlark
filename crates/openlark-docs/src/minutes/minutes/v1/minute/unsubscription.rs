//! 取消订阅妙记变更事件
//!
//! docPath:

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
};

use crate::common::{api_endpoints::MinutesApiV1, api_utils::serialize_params};

/// 取消订阅妙记变更事件请求。
pub struct UnsubscribeMinuteRequest {
    config: Config,
}

impl UnsubscribeMinuteRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    /// 执行请求。
    pub async fn execute(self, body: serde_json::Value) -> SDKResult<serde_json::Value> {
        self.execute_with_options(body, RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        body: serde_json::Value,
        option: RequestOption,
    ) -> SDKResult<serde_json::Value> {
        if body.is_null() {
            return Err(openlark_core::error::validation_error(
                "body",
                "请求体不能为空",
            ));
        }

        let req: ApiRequest<serde_json::Value> = MinutesApiV1::Unsubscription
            .to_request()
            .body(serialize_params(&body, "取消订阅妙记变更事件")?);
        Transport::request_typed(req, &self.config, Some(option), "取消订阅妙记变更事件").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn minute_unsubscription_issue_194_rejects_null_body() {
        let err = UnsubscribeMinuteRequest::new(Config::default())
            .execute(serde_json::Value::Null)
            .await
            .expect_err("空请求体必须失败");

        assert!(err.to_string().contains("请求体不能为空"));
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
        let _ = UnsubscribeMinuteRequest::new(cfg(server.uri()))
            .execute(json!({"unit": 53}))
            .await;
    }
}
