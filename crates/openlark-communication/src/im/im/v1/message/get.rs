//! 获取指定消息的内容
//!
//! docPath: <https://open.feishu.cn/document/server-docs/im-v1/message/get>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, validate_required,
};

use crate::{endpoints::IM_V1_MESSAGES, im::v1::message::models::UserIdType};

/// 获取指定消息的内容请求
///
/// 用于获取指定消息的详细内容。
///
/// # 字段说明
///
/// - `config`: 配置信息
/// - `message_id`: 消息 ID，必填
/// - `user_id_type`: 用户 ID 类型（可选，默认 open_id）
///
/// # 示例
///
/// ```rust,ignore
/// use openlark_core::config::Config;
/// use openlark_communication::im::v1::message::GetMessageRequest;
///
/// let config = Config::builder().app_id("app_id").app_secret("app_secret").build();
/// let request = GetMessageRequest::new(config)
///     .message_id("om_xxx");
/// let response = request.execute().await?;
/// ```
pub struct GetMessageRequest {
    config: Config,
    message_id: String,
    user_id_type: Option<UserIdType>,
}

impl GetMessageRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            message_id: String::new(),
            user_id_type: None,
        }
    }

    /// 消息 ID（路径参数）
    pub fn message_id(mut self, message_id: impl Into<String>) -> Self {
        self.message_id = message_id.into();
        self
    }

    /// 用户 ID 类型（查询参数，可选，默认 open_id）
    pub fn user_id_type(mut self, user_id_type: UserIdType) -> Self {
        self.user_id_type = Some(user_id_type);
        self
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/server-docs/im-v1/message/get>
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
        validate_required!(self.message_id, "message_id 不能为空");

        // url: GET:/open-apis/im/v1/messages/:message_id
        let mut req: ApiRequest<serde_json::Value> =
            ApiRequest::get(format!("{}/{}", IM_V1_MESSAGES, self.message_id));
        if let Some(user_id_type) = self.user_id_type {
            req = req.query("user_id_type", user_id_type.as_str());
        }
        Transport::request_typed(req, &self.config, Some(option), "获取指定消息的内容").await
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
            .message_id("om_xxx")
            .user_id_type(UserIdType::OpenId);
        assert_eq!(request.message_id, "om_xxx");
        assert_eq!(request.user_id_type, Some(UserIdType::OpenId));
    }

    #[test]
    fn test_get_message_request_without_user_id_type() {
        let config = Config::default();
        let request = GetMessageRequest::new(config).message_id("om_xxx");
        assert_eq!(request.message_id, "om_xxx");
        assert_eq!(request.user_id_type, None);
    }

    #[test]
    fn test_empty_message_id() {
        let config = Config::default();
        let request = GetMessageRequest::new(config).message_id("");
        assert_eq!(request.message_id, "");
    }

    #[test]
    fn test_get_message_request_with_user_id() {
        let config = Config::default();
        let request = GetMessageRequest::new(config)
            .message_id("om_xxx")
            .user_id_type(UserIdType::UserId);
        assert_eq!(request.user_id_type, Some(UserIdType::UserId));
    }

    #[test]
    fn test_get_message_request_with_union_id() {
        let config = Config::default();
        let request = GetMessageRequest::new(config)
            .message_id("om_xxx")
            .user_id_type(UserIdType::UnionId);
        assert_eq!(request.user_id_type, Some(UserIdType::UnionId));
    }

    #[test]
    fn test_get_message_request_builder_chaining() {
        let config = Config::default();
        let request = GetMessageRequest::new(config)
            .message_id("om_test_123")
            .user_id_type(UserIdType::OpenId);
        assert_eq!(request.message_id, "om_test_123");
        assert_eq!(request.user_id_type, Some(UserIdType::OpenId));
    }
}

#[cfg(test)]
mod offline_thirty_ninth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_message_get() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(GetMessageRequest::new(config).execute().await.is_err());
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/im/v1/messages/om_1"))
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
            .message_id("om_1")
            .user_id_type(UserIdType::OpenId)
            .execute()
            .await
            .expect("get");
        GetMessageRequest::new(config)
            .message_id("om_1")
            .user_id_type(UserIdType::UserId)
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}

#[cfg(test)]
mod unit84_message_get_without_user_id_type {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit84_message_get_without_user_id_type() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/im/v1/messages/om084"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": { "message_id": "om084", "msg_type": "text" }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let data = GetMessageRequest::new(config)
            .message_id("om084")
            .execute()
            .await
            .expect("message get without user_id_type");
        assert_eq!(data["message_id"], "om084");
        assert_eq!(data["msg_type"], "text");
        let received = server.received_requests().await.unwrap_or_default();
        let query = received[0].url.query().unwrap_or("");
        assert!(!query.contains("user_id_type="), "{query}");
    }
}
