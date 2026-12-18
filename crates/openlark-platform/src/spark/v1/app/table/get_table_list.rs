//! 获取数据表列表
//!
//! docPath:

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
    validate_required,
};
use std::sync::Arc;

/// 获取数据表列表请求。
#[derive(Debug, Clone)]
pub struct AppTableGetTableListRequest {
    config: Arc<Config>,
    app_id: String,
}

impl AppTableGetTableListRequest {
    /// 创建请求。
    pub fn new(config: Arc<Config>) -> Self {
        Self {
            config,
            app_id: String::new(),
        }
    }

    /// 设置路径参数 `app_id`。
    pub fn app_id(mut self, app_id: impl Into<String>) -> Self {
        self.app_id = app_id.into();
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<serde_json::Value> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(self, option: RequestOption) -> SDKResult<serde_json::Value> {
        validate_required!(self.app_id, "app_id 不能为空");
        let path = format!("/open-apis/spark/v1/apps/{}/tables", self.app_id);
        let req: ApiRequest<serde_json::Value> = ApiRequest::get(path);
        Transport::request_typed(req, &self.config, Some(option), "获取数据表列表").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_initializes() {
        let config = Arc::new(Config::default());
        let _request = AppTableGetTableListRequest::new(config);
    }
}

#[cfg(test)]
mod offline_forty_first_unit {
    use super::*;
    use std::sync::Arc;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn offline_arc_config() -> Arc<Config> {
        Arc::new(Config::builder().app_id("ci").app_secret("ci").build())
    }

    fn offline_arc_mock(base: String) -> Arc<Config> {
        Arc::new(
            Config::builder()
                .app_id("ci")
                .app_secret("ci")
                .base_url(base)
                .enable_token_cache(false)
                .build(),
        )
    }

    #[tokio::test]
    async fn offline_spark_get() {
        assert!(
            AppTableGetTableListRequest::new(offline_arc_config())
                .execute()
                .await
                .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/spark/v1/apps/app1/tables"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "ok": true }
            })))
            .mount(&server)
            .await;

        AppTableGetTableListRequest::new(offline_arc_mock(server.uri()))
            .app_id("app1")
            .execute()
            .await
            .expect("get");
        AppTableGetTableListRequest::new(offline_arc_mock(server.uri()))
            .app_id("app1")
            .execute_with_options(RequestOption::default())
            .await
            .expect("options");
    }
}
