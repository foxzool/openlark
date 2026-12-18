//! 搜索会议记录
//!
//! docPath:

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
};
use std::sync::Arc;

/// 搜索会议记录请求。
#[derive(Debug, Clone)]
pub struct MeetingSearchRequest {
    config: Arc<Config>,
}

impl MeetingSearchRequest {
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
        let path = "/open-apis/vc/v1/meetings/search".to_string();
        let req: ApiRequest<serde_json::Value> = ApiRequest::post(path).body(body);
        Transport::request_typed(req, &self.config, Some(option), "搜索会议记录").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_initializes() {
        let config = Arc::new(Config::default());
        let _request = MeetingSearchRequest::new(config);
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
    async fn offline_meeting_search() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/vc/v1/meetings/search"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "ok": true }
            })))
            .mount(&server)
            .await;

        MeetingSearchRequest::new(offline_arc_mock(server.uri()))
            .execute(serde_json::json!({ "query": "周会" }))
            .await
            .expect("search");
        MeetingSearchRequest::new(offline_arc_mock(server.uri()))
            .execute_with_options(
                serde_json::json!({ "query": "周会" }),
                RequestOption::default(),
            )
            .await
            .expect("options");
    }
}
