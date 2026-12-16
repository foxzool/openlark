//! 获取群内 Pin 消息
//!
//! docPath: <https://open.feishu.cn/document/server-docs/im-v1/pin/list>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, validate_required,
};

use crate::{endpoints::IM_V1_PINS, im::v1::pin::models::ListPinsResponse};

/// 获取群内 Pin 消息请求
///
/// 用于获取指定群组的 Pin 消息列表。
///
/// # 字段说明
///
/// - `config`: 配置信息
/// - `chat_id`: 群 ID，必填
/// - `start_time`: 起始时间，可选（毫秒级时间戳）
/// - `end_time`: 结束时间，可选（毫秒级时间戳）
/// - `page_size`: 分页大小，可选，默认 20，范围 1~50
/// - `page_token`: 分页标记，可选
///
/// # 示例
///
/// ```rust,ignore
/// let request = ListPinsRequest::new(config)
///     .chat_id("oc_xxx")
///     .page_size(50)
///     .execute().await?;
/// ```
pub struct ListPinsRequest {
    config: Config,
    chat_id: String,
    start_time: Option<String>,
    end_time: Option<String>,
    page_size: Option<i32>,
    page_token: Option<String>,
}

impl ListPinsRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            chat_id: String::new(),
            start_time: None,
            end_time: None,
            page_size: None,
            page_token: None,
        }
    }

    /// 群 ID（查询参数）
    pub fn chat_id(mut self, chat_id: impl Into<String>) -> Self {
        self.chat_id = chat_id.into();
        self
    }

    /// 起始时间（查询参数，可选，毫秒级时间戳）
    pub fn start_time(mut self, start_time: impl Into<String>) -> Self {
        self.start_time = Some(start_time.into());
        self
    }

    /// 结束时间（查询参数，可选，毫秒级时间戳）
    pub fn end_time(mut self, end_time: impl Into<String>) -> Self {
        self.end_time = Some(end_time.into());
        self
    }

    /// 分页大小（查询参数，可选，默认 20，范围 1~50）
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 分页标记（查询参数，可选）
    pub fn page_token(mut self, page_token: impl Into<String>) -> Self {
        self.page_token = Some(page_token.into());
        self
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/server-docs/im-v1/pin/list>
    pub async fn execute(self) -> SDKResult<ListPinsResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<ListPinsResponse> {
        // === 必填字段验证 ===
        validate_required!(self.chat_id, "chat_id 不能为空");

        // url: GET:/open-apis/im/v1/pins
        let mut req: ApiRequest<ListPinsResponse> =
            ApiRequest::get(IM_V1_PINS).query("chat_id", self.chat_id);

        if let Some(start_time) = self.start_time {
            req = req.query("start_time", start_time);
        }
        if let Some(end_time) = self.end_time {
            req = req.query("end_time", end_time);
        }
        if let Some(page_size) = self.page_size {
            req = req.query("page_size", page_size.to_string());
        }
        if let Some(page_token) = self.page_token {
            req = req.query("page_token", page_token);
        }
        Transport::request_typed(req, &self.config, Some(option), "获取群内 Pin 消息").await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_list_pins_request_builder() {
        let config = Config::default();
        let request = ListPinsRequest::new(config).chat_id("oc_xxx");
        assert_eq!(request.chat_id, "oc_xxx");
    }

    #[test]
    fn test_list_pins_request_default_values() {
        let config = Config::default();
        let request = ListPinsRequest::new(config);
        assert_eq!(request.chat_id, "");
        assert!(request.start_time.is_none());
        assert!(request.end_time.is_none());
        assert!(request.page_size.is_none());
        assert!(request.page_token.is_none());
    }

    #[test]
    fn test_list_pins_request_with_optional_params() {
        let config = Config::default();
        let request = ListPinsRequest::new(config)
            .chat_id("oc_xxx")
            .start_time("1234567890")
            .end_time("1234567899")
            .page_size(50)
            .page_token("token123");
        assert_eq!(request.chat_id, "oc_xxx");
        assert_eq!(request.start_time, Some("1234567890".to_string()));
        assert_eq!(request.page_size, Some(50));
    }

    #[test]
    fn test_list_pins_request_chaining() {
        let config = Config::default();
        let request = ListPinsRequest::new(config).chat_id("oc_xxx").page_size(30);
        assert_eq!(request.chat_id, "oc_xxx");
        assert_eq!(request.page_size, Some(30));
    }
}

#[cfg(test)]
mod offline_twenty_ninth_unit {
    use super::*;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_pin_list() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(ListPinsRequest::new(config).execute().await.is_err());
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path_regex(r"^/open-apis/im/v1/pins"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "items": [], "has_more": false }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        ListPinsRequest::new(config.clone())
            .chat_id("oc1")
            .start_time("1")
            .end_time("2")
            .page_size(10)
            .page_token("tok")
            .execute()
            .await
            .expect("list");
        ListPinsRequest::new(config)
            .chat_id("oc1")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
