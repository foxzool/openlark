//! 订阅用户云文档事件
//!
//! docPath:

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
};
use std::sync::Arc;

use crate::common::api_endpoints::DriveApi;

/// 订阅用户云文档事件请求。
#[derive(Debug, Clone)]
pub struct UserSubscriptionRequest {
    config: Arc<Config>,
}

impl UserSubscriptionRequest {
    /// 创建请求。
    pub fn new(config: Arc<Config>) -> Self {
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
        let req: ApiRequest<serde_json::Value> = DriveApi::UserSubscription.to_request().body(body);
        Transport::request_typed(req, &self.config, Some(option), "订阅用户云文档事件").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_initializes() {
        let config = Arc::new(Config::default());
        let _request = UserSubscriptionRequest::new(config);
    }
}

#[cfg(test)]
mod offline_forty_second_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn offline_mock_config(base: String) -> Config {
        Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(base)
            .enable_token_cache(false)
            .build()
    }

    fn offline_arc_mock(base: String) -> std::sync::Arc<Config> {
        std::sync::Arc::new(offline_mock_config(base))
    }

    #[tokio::test]
    async fn offline_drive_user_subscription() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/drive/v1/user/subscription"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "ok": true }
            })))
            .mount(&server)
            .await;

        UserSubscriptionRequest::new(offline_arc_mock(server.uri()))
            .execute(serde_json::json!({ "event_type": "drive.notice.comment_add_v1" }))
            .await
            .expect("subscribe");
        UserSubscriptionRequest::new(offline_arc_mock(server.uri()))
            .execute_with_options(
                serde_json::json!({ "event_type": "drive.notice.comment_add_v1" }),
                RequestOption::default(),
            )
            .await
            .expect("options");
    }
}
