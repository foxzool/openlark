//! 上传妙搭应用图标
//!
//! docPath:

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
};
use std::sync::Arc;

/// 上传妙搭应用图标请求。
#[derive(Debug, Clone)]
pub struct UploadSparkAppIconRequest {
    config: Arc<Config>,
}

impl UploadSparkAppIconRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>) -> Self {
        Self { config }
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
        let req = ApiRequest::<serde_json::Value>::post("/open-apis/spark/v1/icon").body(body);
        Transport::request_typed(req, &self.config, Some(option), "上传妙搭应用图标").await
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
    async fn offline_spark_icon() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/spark/v1/icon"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "icon_url": "https://example.com/icon.png" }
            })))
            .mount(&server)
            .await;

        UploadSparkAppIconRequest::new(offline_arc_mock(server.uri()))
            .execute(serde_json::json!({ "file": "icon" }))
            .await
            .expect("icon");
        UploadSparkAppIconRequest::new(offline_arc_mock(server.uri()))
            .execute_with_options(
                serde_json::json!({ "file": "icon" }),
                RequestOption::default(),
            )
            .await
            .expect("options");
    }
}
