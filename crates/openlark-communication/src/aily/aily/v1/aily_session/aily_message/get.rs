//! 获取 Aily 消息
//!
//! docPath: <https://open.feishu.cn/document/aily-v1/aily_session-aily_message/get>

use crate::endpoints::AILY_V1_MESSAGES;
use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, validate_required,
};

/// 获取 Aily 消息请求
///
/// 用于获取指定 Aily 消息的详细信息。
///
/// # 字段说明
///
/// - `config`: 配置信息
/// - `aily_session_id`: 会话 ID，必填
/// - `aily_message_id`: 消息 ID，必填
///
/// # 示例
///
/// ```rust,ignore
/// let request = GetMessageRequest::new(config)
///     .aily_session_id("session_xxx")
///     .aily_message_id("message_xxx")
///     .execute().await?;
/// ```
pub struct GetMessageRequest {
    config: Config,
    aily_session_id: String,
    aily_message_id: String,
}

impl GetMessageRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            aily_session_id: String::new(),
            aily_message_id: String::new(),
        }
    }

    /// 会话 ID（路径参数）
    pub fn aily_session_id(mut self, aily_session_id: impl Into<String>) -> Self {
        self.aily_session_id = aily_session_id.into();
        self
    }

    /// 消息 ID（路径参数）
    pub fn aily_message_id(mut self, aily_message_id: impl Into<String>) -> Self {
        self.aily_message_id = aily_message_id.into();
        self
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/aily-v1/aily_session-aily_message/get>
    pub async fn execute(self) -> SDKResult<serde_json::Value> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<serde_json::Value> {
        // === 必填字段验证 ===
        validate_required!(self.aily_session_id, "aily_session_id 不能为空");
        validate_required!(self.aily_message_id, "aily_message_id 不能为空");

        let url = AILY_V1_MESSAGES.replace("{session_id}", &self.aily_session_id)
            + "/"
            + &self.aily_message_id;
        let req: ApiRequest<serde_json::Value> = ApiRequest::get(&url);

        Transport::request_typed(req, &self.config, Some(option), "获取 Aily 消息").await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_get_message_request_builder() {
        let config = Config::default();
        let request = GetMessageRequest::new(config)
            .aily_session_id("session_xxx")
            .aily_message_id("message_xxx");
        assert_eq!(request.aily_session_id, "session_xxx");
        assert_eq!(request.aily_message_id, "message_xxx");
    }

    #[test]
    fn test_get_message_request_default_values() {
        let config = Config::default();
        let request = GetMessageRequest::new(config);
        assert_eq!(request.aily_session_id, "");
        assert_eq!(request.aily_message_id, "");
    }

    #[test]
    fn test_get_message_request_with_session_id_only() {
        let config = Config::default();
        let request = GetMessageRequest::new(config).aily_session_id("session_123");
        assert_eq!(request.aily_session_id, "session_123");
        assert_eq!(request.aily_message_id, "");
    }

    #[test]
    fn test_get_message_request_url_construction() {
        use crate::endpoints::aily::AILY_V1_MESSAGES;
        let url = AILY_V1_MESSAGES.replace("{session_id}", "sess_1") + "/msg_1";
        assert_eq!(url, "/open-apis/aily/v1/sessions/sess_1/messages/msg_1");
        assert!(
            !url.contains("{"),
            "URL should not contain unreplaced placeholders"
        );
    }

    #[test]
    fn test_get_message_request_chaining() {
        let config = Config::default();
        let request = GetMessageRequest::new(config)
            .aily_session_id("session_xxx")
            .aily_message_id("message_xxx");
        assert_eq!(request.aily_session_id, "session_xxx");
        assert_eq!(request.aily_message_id, "message_xxx");
    }
}

#[cfg(test)]
mod offline_thirty_eighth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_aily_message_get() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(GetMessageRequest::new(config).execute().await.is_err());
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/aily/v1/sessions/sess1/messages/msg1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "ok": true }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        GetMessageRequest::new(config.clone())
            .aily_session_id("sess1")
            .aily_message_id("msg1")
            .execute()
            .await
            .expect("get");
        GetMessageRequest::new(config)
            .aily_session_id("sess1")
            .aily_message_id("msg1")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
