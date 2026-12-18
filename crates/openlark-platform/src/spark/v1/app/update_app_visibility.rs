//! 更新妙搭应用可用范围
//!
//! docPath:

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
    validate_required,
};
use std::sync::Arc;

/// 更新妙搭应用可用范围请求。
#[derive(Debug, Clone)]
pub struct UpdateSparkAppVisibilityRequest {
    config: Arc<Config>,
    app_id: String,
}

impl UpdateSparkAppVisibilityRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>, app_id: impl Into<String>) -> Self {
        Self {
            config,
            app_id: app_id.into(),
        }
    }

    /// 使用默认请求选项执行请求。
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
        validate_required!(self.app_id.trim(), "app_id 不能为空");
        let path = format!("/open-apis/spark/v1/apps/{}/access-scope", self.app_id);
        let req = ApiRequest::<serde_json::Value>::put(path).body(body);
        Transport::request_typed(req, &self.config, Some(option), "更新妙搭应用可用范围").await
    }
}

#[cfg(test)]
mod offline_fortieth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_update_app_visibility() {
        let config = Arc::new(Config::builder().app_id("ci").app_secret("ci").build());
        assert!(
            UpdateSparkAppVisibilityRequest::new(config, " ")
                .execute(serde_json::json!({}))
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("PUT"))
            .and(path("/open-apis/spark/v1/apps/app1/access-scope"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "ok": true }
            })))
            .mount(&server)
            .await;
        let config = Arc::new(
            Config::builder()
                .app_id("ci")
                .app_secret("ci")
                .base_url(server.uri())
                .enable_token_cache(false)
                .build(),
        );
        UpdateSparkAppVisibilityRequest::new(config.clone(), "app1")
            .execute(serde_json::json!({ "visible": true }))
            .await
            .expect("update");
        UpdateSparkAppVisibilityRequest::new(config, "app1")
            .execute_with_options(
                serde_json::json!({ "visible": true }),
                RequestOption::default(),
            )
            .await
            .expect("options");
    }
}
