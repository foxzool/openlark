//! 获取日程列表
//!
//! docPath: <https://open.feishu.cn/document/server-docs/calendar-v4/calendar-event/list>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
    validate_required,
};

use crate::endpoints::CALENDAR_V4_CALENDARS;

/// 获取日程列表请求
pub struct ListCalendarEventRequest {
    config: Config,
    calendar_id: String,
    query_params: Vec<(String, String)>,
}

impl ListCalendarEventRequest {
    /// 创建请求实例。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            calendar_id: String::new(),
            query_params: Vec::new(),
        }
    }

    /// 日历 ID（路径参数）
    pub fn calendar_id(mut self, calendar_id: impl Into<String>) -> Self {
        self.calendar_id = calendar_id.into();
        self
    }

    /// 追加查询参数
    pub fn query_param(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.query_params.push((key.into(), value.into()));
        self
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/server-docs/calendar-v4/calendar-event/list>
    pub async fn execute(self) -> SDKResult<serde_json::Value> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(self, option: RequestOption) -> SDKResult<serde_json::Value> {
        validate_required!(self.calendar_id, "calendar_id 不能为空");

        // url: GET:/open-apis/calendar/v4/calendars/:calendar_id/events
        let mut req: ApiRequest<serde_json::Value> = ApiRequest::get(format!(
            "{}/{}/events",
            CALENDAR_V4_CALENDARS, self.calendar_id
        ));
        for (k, v) in self.query_params {
            req = req.query(k, v);
        }

        Transport::request_typed(req, &self.config, Some(option), "获取日程列表").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builder_basic() {
        let config = openlark_core::config::Config::builder()
            .app_id("test_app")
            .app_secret("test_secret")
            .build();
        let request = ListCalendarEventRequest::new(config.clone())
            .calendar_id("test".to_string())
            .query_param("key1".to_string(), "value1".to_string());
        let _ = request;
    }
}

#[cfg(test)]
mod offline_forty_first_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn offline_plain_config() -> Config {
        Config::builder().app_id("ci").app_secret("ci").build()
    }

    fn offline_mock_config(base: String) -> Config {
        Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(base)
            .enable_token_cache(false)
            .build()
    }

    #[tokio::test]
    async fn offline_calendar_event_list() {
        assert!(
            ListCalendarEventRequest::new(offline_plain_config())
                .execute()
                .await
                .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/calendar/v4/calendars/cal1/events"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "ok": true }
            })))
            .mount(&server)
            .await;

        ListCalendarEventRequest::new(offline_mock_config(server.uri()))
            .calendar_id("cal1")
            .query_param("page_size", "10")
            .execute()
            .await
            .expect("list");
        ListCalendarEventRequest::new(offline_mock_config(server.uri()))
            .calendar_id("cal1")
            .query_param("page_token", "tok")
            .execute_with_options(RequestOption::default())
            .await
            .expect("options");
    }
}
