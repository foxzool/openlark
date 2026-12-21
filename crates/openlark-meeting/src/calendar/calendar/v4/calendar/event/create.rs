//! 创建日程
//!
//! docPath: <https://open.feishu.cn/document/server-docs/calendar-v4/calendar-event/create>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    req_option::RequestOption,
    validate_required,
};
use serde::{Deserialize, Serialize};

use crate::common::api_utils::serialize_params;
use crate::endpoints::CALENDAR_V4_EVENT_CREATE;

/// 创建日程请求
#[derive(Debug, Clone)]
pub struct CreateCalendarEventRequest {
    config: Config,
    calendar_id: String,
}

/// 创建日程响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreateCalendarEventResponse {
    /// 日程数据
    pub data: serde_json::Value,
}

impl ApiResponseTrait for CreateCalendarEventResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl CreateCalendarEventRequest {
    /// 创建请求实例。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            calendar_id: String::new(),
        }
    }

    /// 日历 ID（路径参数）
    pub fn calendar_id(mut self, calendar_id: impl Into<String>) -> Self {
        self.calendar_id = calendar_id.into();
        self
    }

    /// 执行请求
    ///
    /// 说明：该接口请求体字段较多，建议直接按文档构造 JSON 传入。
    ///
    /// docPath: <https://open.feishu.cn/document/server-docs/calendar-v4/calendar-event/create>
    pub async fn execute(self, body: serde_json::Value) -> SDKResult<CreateCalendarEventResponse> {
        self.execute_with_options(body, RequestOption::default())
            .await
    }

    /// 带自定义请求选项执行。
    pub async fn execute_with_options(
        self,
        body: serde_json::Value,
        option: RequestOption,
    ) -> SDKResult<CreateCalendarEventResponse> {
        validate_required!(self.calendar_id, "calendar_id 不能为空");

        let url = CALENDAR_V4_EVENT_CREATE.replace("{calendar_id}", &self.calendar_id);
        let req: ApiRequest<CreateCalendarEventResponse> =
            ApiRequest::post(&url).body(serialize_params(&body, "创建日程")?);

        Transport::request_typed(req, &self.config, Some(option), "创建日程").await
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
        let request =
            CreateCalendarEventRequest::new(config.clone()).calendar_id("test".to_string());
        let _ = request;
    }
}

#[cfg(test)]
mod offline_thirty_seventh_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_calendar_event_create() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(
            CreateCalendarEventRequest::new(config)
                .execute(serde_json::json!({ "summary": "会" }))
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/calendar/v4/calendars/cal1/events"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "data": { "event_id": "ev1" } }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let body = serde_json::json!({ "summary": "会" });
        CreateCalendarEventRequest::new(config.clone())
            .calendar_id("cal1")
            .execute(body.clone())
            .await
            .expect("create");
        CreateCalendarEventRequest::new(config)
            .calendar_id("cal1")
            .execute_with_options(body, RequestOption::default())
            .await
            .expect("options");
        assert_eq!(
            CreateCalendarEventResponse::data_format(),
            ResponseFormat::Data
        );
    }
}
