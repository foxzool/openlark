//! 查询主日历日程忙闲信息
//!
//! docPath: <https://open.feishu.cn/document/server-docs/calendar-v4/freebusy/list>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
    validate_required,
};

use super::models::{ListFreebusyRequestBody, ListFreebusyResponse};
use crate::common::api_utils::serialize_params;
/// 查询主日历日程忙闲信息请求
pub struct ListFreebusyRequest {
    config: Config,
}

impl ListFreebusyRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/server-docs/calendar-v4/freebusy/list>
    pub async fn execute(self, body: ListFreebusyRequestBody) -> SDKResult<ListFreebusyResponse> {
        self.execute_with_options(RequestOption::default(), body)
            .await
    }

    /// 使用自定义请求选项和请求体执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
        body: ListFreebusyRequestBody,
    ) -> SDKResult<ListFreebusyResponse> {
        validate_required!(body.time_min, "time_min 不能为空");
        validate_required!(body.time_max, "time_max 不能为空");
        let url = "/open-apis/calendar/v4/freebusy/list";
        let req: ApiRequest<ListFreebusyResponse> =
            ApiRequest::post(url).body(serialize_params(&body, "查询主日历日程忙闲信息")?);
        Transport::request_typed(req, &self.config, Some(option), "查询主日历日程忙闲信息").await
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
        let request = ListFreebusyRequest::new(config.clone());
        let _ = request;
    }
}

#[cfg(test)]
mod offline_thirty_ninth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn body() -> ListFreebusyRequestBody {
        ListFreebusyRequestBody {
            time_min: "2024-01-01T00:00:00+08:00".to_string(),
            time_max: "2024-01-02T00:00:00+08:00".to_string(),
            user_id: Some("ou_1".to_string()),
            room_id: None,
            include_external_calendar: None,
            only_busy: None,
            need_rsvp_status: None,
        }
    }

    #[tokio::test]
    async fn offline_freebusy_list() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(
            ListFreebusyRequest::new(config)
                .execute(ListFreebusyRequestBody {
                    time_min: String::new(),
                    time_max: String::new(),
                    user_id: None,
                    room_id: None,
                    include_external_calendar: None,
                    only_busy: None,
                    need_rsvp_status: None,
                })
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/calendar/v4/freebusy/list"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "freebusy_list": [] }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        ListFreebusyRequest::new(config.clone())
            .execute(body())
            .await
            .expect("list");
        ListFreebusyRequest::new(config)
            .execute_with_options(RequestOption::default(), body())
            .await
            .expect("options");
    }
}
