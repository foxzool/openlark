//! 获取用户活跃会议
//!
//! docPath: <https://open.feishu.cn/document/server-docs/vc-v1/bot/user_active_meeting>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
};

use crate::common::api_endpoints::VcApiV1;

/// 获取用户活跃会议请求。
#[derive(Debug, Clone)]
pub struct GetUserActiveMeetingRequest {
    config: Config,
    query_params: Vec<(String, String)>,
}

impl GetUserActiveMeetingRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            query_params: Vec::new(),
        }
    }

    /// 追加查询参数。
    pub fn query_param(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.query_params.push((key.into(), value.into()));
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<serde_json::Value> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(self, option: RequestOption) -> SDKResult<serde_json::Value> {
        let mut req: ApiRequest<serde_json::Value> =
            ApiRequest::get(VcApiV1::BotUserActiveMeeting.to_url());

        for (key, value) in self.query_params {
            req = req.query(key, value);
        }

        Transport::request_typed(req, &self.config, Some(option), "获取用户活跃会议").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_active_meeting_url() {
        assert_eq!(
            VcApiV1::BotUserActiveMeeting.to_url(),
            "/open-apis/vc/v1/bots/user_active_meeting"
        );
    }
}

#[cfg(test)]
mod offline_forty_seventh_unit {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{method, path};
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
    async fn user_active_meeting_query_param_execute() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/vc/v1/bots/user_active_meeting"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        GetUserActiveMeetingRequest::new(cfg(server.uri()))
            .query_param("user_id", "ou_47")
            .execute()
            .await
            .expect("active meeting");
    }
}
