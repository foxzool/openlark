//! 查询日历信息
//!
//! docPath: <https://open.feishu.cn/document/server-docs/calendar-v4/calendar/get>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    req_option::RequestOption,
};

use crate::common::api_utils::validate_required_field;
use serde::{Deserialize, Serialize};

use crate::endpoints::CALENDAR_V4_CALENDARS;

/// 查询日历信息请求
pub struct GetCalendarRequest {
    config: Config,
    calendar_id: String,
    query_params: Vec<(String, String)>,
}

/// 查询日历信息响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GetCalendarResponse {
    /// 日历。
    pub calendar: CalendarData,
}

/// 日历数据
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CalendarData {
    /// 日历 ID
    pub calendar_id: String,
    /// 日历摘要
    pub summary: String,
    /// 日历描述
    pub description: Option<String>,
    /// 日历颜色
    pub color: Option<String>,
    /// 权限
    pub permissions: Option<CalendarPermissions>,
    /// 是否为主日历
    pub primary: Option<bool>,
    /// 日历类型
    pub calendar_type: Option<String>,
}

/// 日历权限
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CalendarPermissions {
    /// 是否可读
    pub is_readable: Option<bool>,
    /// 是否可写
    pub is_writable: Option<bool>,
}

impl ApiResponseTrait for GetCalendarResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl GetCalendarRequest {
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
    /// docPath: <https://open.feishu.cn/document/server-docs/calendar-v4/calendar/get>
    pub async fn execute(self) -> SDKResult<GetCalendarResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<GetCalendarResponse> {
        validate_required_field("calendar_id", Some(&self.calendar_id), "日历 ID 不能为空")?;

        let url = format!("{}/{}", CALENDAR_V4_CALENDARS, self.calendar_id);
        let mut api_request: ApiRequest<GetCalendarResponse> = ApiRequest::get(&url);

        for (key, value) in self.query_params {
            api_request = api_request.query(key, value);
        }

        Transport::request_typed(api_request, &self.config, Some(option), "查询日历信息").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_calendar_request_builder() {
        let config = Config::default();
        let request = GetCalendarRequest::new(config)
            .calendar_id("cal_123")
            .query_param("user_id_type", "open_id");

        assert_eq!(request.calendar_id, "cal_123");
        assert_eq!(request.query_params.len(), 1);
        assert_eq!(
            request.query_params[0],
            ("user_id_type".to_string(), "open_id".to_string())
        );
    }

    #[test]
    fn test_get_calendar_request_minimal() {
        let config = Config::default();
        let request = GetCalendarRequest::new(config);

        assert!(request.calendar_id.is_empty());
        assert!(request.query_params.is_empty());
    }

    #[test]
    fn test_get_calendar_request_only_id() {
        let config = Config::default();
        let request = GetCalendarRequest::new(config).calendar_id("cal_abc");

        assert_eq!(request.calendar_id, "cal_abc");
        assert!(request.query_params.is_empty());
    }

    #[test]
    fn test_get_calendar_request_multiple_params() {
        let config = Config::default();
        let request = GetCalendarRequest::new(config)
            .calendar_id("cal_xyz")
            .query_param("key1", "value1")
            .query_param("key2", "value2");

        assert_eq!(request.calendar_id, "cal_xyz");
        assert_eq!(request.query_params.len(), 2);
    }
}

#[cfg(test)]
mod offline_thirty_seventh_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_calendar_get() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(GetCalendarRequest::new(config).execute().await.is_err());
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/calendar/v4/calendars/cal1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": { "calendar": { "calendar_id": "cal1", "summary": "团队" } }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        GetCalendarRequest::new(config.clone())
            .calendar_id("cal1")
            .query_param("user_id_type", "open_id")
            .execute()
            .await
            .expect("get");
        GetCalendarRequest::new(config)
            .calendar_id("cal1")
            .query_param("user_id_type", "open_id")
            .execute_with_options(RequestOption::default())
            .await
            .expect("options");
        assert_eq!(GetCalendarResponse::data_format(), ResponseFormat::Data);
    }
}
