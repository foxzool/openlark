//! 获取妙搭应用可用范围
//!
//! docPath:

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
    validate_required,
};
use std::sync::Arc;

/// 获取妙搭应用可用范围请求。
#[derive(Debug, Clone)]
pub struct GetSparkAppVisibilityRequest {
    config: Arc<Config>,
    app_id: String,
}

impl GetSparkAppVisibilityRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>, app_id: impl Into<String>) -> Self {
        Self {
            config,
            app_id: app_id.into(),
        }
    }

    /// 使用默认请求选项执行请求。
    pub async fn execute(self) -> SDKResult<serde_json::Value> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(self, option: RequestOption) -> SDKResult<serde_json::Value> {
        validate_required!(self.app_id.trim(), "app_id 不能为空");
        let path = format!("/open-apis/spark/v1/apps/{}/access-scope", self.app_id);
        let req = ApiRequest::<serde_json::Value>::get(path);
        Transport::request_typed(req, &self.config, Some(option), "获取妙搭应用可用范围").await
    }
}

#[cfg(test)]
mod offline_forty_fifth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn offline_mock_config(base: String) -> std::sync::Arc<Config> {
        std::sync::Arc::new(
            Config::builder()
                .app_id("ci")
                .app_secret("ci")
                .base_url(base)
                .enable_token_cache(false)
                .build(),
        )
    }

    #[tokio::test]
    async fn offline_spark_visibility_remaining() {
        let blank = std::sync::Arc::new(Config::builder().app_id("ci").app_secret("ci").build());
        assert!(
            GetSparkAppVisibilityRequest::new(blank, " ")
                .execute()
                .await
                .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/spark/v1/apps/app45/access-scope"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "visible": true }
            })))
            .mount(&server)
            .await;
        GetSparkAppVisibilityRequest::new(offline_mock_config(server.uri()), "app45")
            .execute()
            .await
            .expect("visibility");
        GetSparkAppVisibilityRequest::new(offline_mock_config(server.uri()), "app45")
            .execute_with_options(RequestOption::default())
            .await
            .expect("options");
    }
}
