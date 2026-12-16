//! 获取妙记AI产物
//!
//! docPath:

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
    validate_required,
};
use std::sync::Arc;

use crate::common::api_endpoints::minutes::MinutesExtraApiV1;

/// 获取妙记AI产物请求。
#[derive(Debug, Clone)]
pub struct MinuteArtifactsRequest {
    config: Arc<Config>,
    minute_token: String,
}

impl MinuteArtifactsRequest {
    /// 创建请求。
    pub fn new(config: Arc<Config>) -> Self {
        Self {
            config,
            minute_token: String::new(),
        }
    }

    /// 设置路径参数 `minute_token`。
    pub fn minute_token(mut self, minute_token: impl Into<String>) -> Self {
        self.minute_token = minute_token.into();
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<serde_json::Value> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(self, option: RequestOption) -> SDKResult<serde_json::Value> {
        validate_required!(self.minute_token, "minute_token 不能为空");
        let req: ApiRequest<serde_json::Value> =
            MinutesExtraApiV1::Artifacts(self.minute_token).to_request();
        Transport::request_typed(req, &self.config, Some(option), "获取妙记AI产物").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_initializes() {
        let config = Arc::new(Config::default());
        let _request = MinuteArtifactsRequest::new(config);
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
    async fn offline_minute_artifacts() {
        assert!(
            MinuteArtifactsRequest::new(std::sync::Arc::new(
                Config::builder().app_id("ci").app_secret("ci").build()
            ))
            .execute()
            .await
            .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/minutes/v1/minutes/min_42/artifacts"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "ok": true }
            })))
            .mount(&server)
            .await;

        MinuteArtifactsRequest::new(offline_arc_mock(server.uri()))
            .minute_token("min_42")
            .execute()
            .await
            .expect("artifacts");
        MinuteArtifactsRequest::new(offline_arc_mock(server.uri()))
            .minute_token("min_42")
            .execute_with_options(RequestOption::default())
            .await
            .expect("options");
    }
}
