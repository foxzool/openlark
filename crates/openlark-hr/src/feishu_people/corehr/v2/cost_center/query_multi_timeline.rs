//! 批量查询成本中心版本信息
//!
//! docPath:

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
};
use std::sync::Arc;

/// 批量查询成本中心版本信息请求。
#[derive(Debug, Clone)]
pub struct CostCenterQueryMultiTimelineRequest {
    config: Arc<Config>,
}

impl CostCenterQueryMultiTimelineRequest {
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
        let path = "/open-apis/corehr/v2/cost_centers/query_multi_timeline".to_string();
        let req: ApiRequest<serde_json::Value> = ApiRequest::post(path).body(body);
        Transport::request_typed(req, &self.config, Some(option), "批量查询成本中心版本信息").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_initializes() {
        let config = Arc::new(Config::default());
        let _request = CostCenterQueryMultiTimelineRequest::new(config);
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
    async fn offline_cost_center_multi_timeline() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/corehr/v2/cost_centers/query_multi_timeline",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "ok": true }
            })))
            .mount(&server)
            .await;

        CostCenterQueryMultiTimelineRequest::new(offline_arc_mock(server.uri()))
            .execute(serde_json::json!({ "cost_center_ids": ["c1"] }))
            .await
            .expect("query");
        CostCenterQueryMultiTimelineRequest::new(offline_arc_mock(server.uri()))
            .execute_with_options(
                serde_json::json!({ "cost_center_ids": ["c1"] }),
                RequestOption::default(),
            )
            .await
            .expect("options");
    }
}
