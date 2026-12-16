//! 创建会议纪要
//!
//! docPath: <https://open.feishu.cn/document/calendar-v4/calendar-event-meeting_minute/create>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
    validate_required,
};

use crate::endpoints::CALENDAR_V4_CALENDARS;

/// 创建会议纪要请求
pub struct CreateMeetingMinuteRequest {
    config: Config,
    calendar_id: String,
    event_id: String,
}

impl CreateMeetingMinuteRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            calendar_id: String::new(),
            event_id: String::new(),
        }
    }

    /// 日历 ID（路径参数）
    pub fn calendar_id(mut self, calendar_id: impl Into<String>) -> Self {
        self.calendar_id = calendar_id.into();
        self
    }

    /// 日程 ID（路径参数）
    pub fn event_id(mut self, event_id: impl Into<String>) -> Self {
        self.event_id = event_id.into();
        self
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/calendar-v4/calendar-event-meeting_minute/create>
    pub async fn execute(self) -> SDKResult<serde_json::Value> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(self, option: RequestOption) -> SDKResult<serde_json::Value> {
        validate_required!(self.calendar_id, "calendar_id 不能为空");
        validate_required!(self.event_id, "event_id 不能为空");

        // url: POST:/open-apis/calendar/v4/calendars/:calendar_id/events/:event_id/meeting_minute
        let req: ApiRequest<serde_json::Value> = ApiRequest::post(format!(
            "{}/{}/events/{}/meeting_minute",
            CALENDAR_V4_CALENDARS, self.calendar_id, self.event_id
        ));

        Transport::request_typed(req, &self.config, Some(option), "创建会议纪要").await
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
        let request = CreateMeetingMinuteRequest::new(config.clone())
            .calendar_id("test".to_string())
            .event_id("test".to_string());
        let _ = request;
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

    fn offline_plain_config() -> Config {
        Config::builder().app_id("ci").app_secret("ci").build()
    }

    #[tokio::test]
    async fn offline_meeting_minute_create() {
        assert!(
            CreateMeetingMinuteRequest::new(offline_plain_config())
                .execute()
                .await
                .is_err()
        );
        assert!(
            CreateMeetingMinuteRequest::new(offline_plain_config())
                .calendar_id("cal_42")
                .execute()
                .await
                .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/calendar/v4/calendars/cal_42/events/evt_42/meeting_minute",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "minute_token": "min_42" }
            })))
            .mount(&server)
            .await;

        CreateMeetingMinuteRequest::new(offline_mock_config(server.uri()))
            .calendar_id("cal_42")
            .event_id("evt_42")
            .execute()
            .await
            .expect("minute");
        CreateMeetingMinuteRequest::new(offline_mock_config(server.uri()))
            .calendar_id("cal_42")
            .event_id("evt_42")
            .execute_with_options(RequestOption::default())
            .await
            .expect("options");
    }
}
