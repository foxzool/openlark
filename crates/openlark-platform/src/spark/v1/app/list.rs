//! 批量获取妙搭应用
//!
//! docPath:

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
};
use std::{collections::HashMap, sync::Arc};

/// 批量获取妙搭应用请求。
#[derive(Debug, Clone)]
pub struct ListSparkAppsRequest {
    config: Arc<Config>,
    query: HashMap<String, String>,
}

impl ListSparkAppsRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>) -> Self {
        Self {
            config,
            query: HashMap::new(),
        }
    }

    /// 设置查询参数。
    pub fn query_param(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.query.insert(key.into(), value.into());
        self
    }

    /// 使用默认请求选项执行请求。
    pub async fn execute(self) -> SDKResult<serde_json::Value> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(self, option: RequestOption) -> SDKResult<serde_json::Value> {
        let mut req = ApiRequest::<serde_json::Value>::get("/open-apis/spark/v1/apps");
        for (key, value) in self.query {
            req = req.query(key, value);
        }
        Transport::request_typed(req, &self.config, Some(option), "批量获取妙搭应用").await
    }
}

#[cfg(test)]
mod offline_forty_first_unit {
    use super::*;
    use std::sync::Arc;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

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
    async fn offline_spark_list() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/spark/v1/apps"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "ok": true }
            })))
            .mount(&server)
            .await;

        ListSparkAppsRequest::new(offline_arc_mock(server.uri()))
            .query_param("page_size", "10")
            .execute()
            .await
            .expect("list");
        ListSparkAppsRequest::new(offline_arc_mock(server.uri()))
            .query_param("page_token", "tok")
            .execute_with_options(RequestOption::default())
            .await
            .expect("options");
    }
}
