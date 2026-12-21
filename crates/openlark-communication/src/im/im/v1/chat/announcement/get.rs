//! 获取群公告信息
//!
//! docPath: <https://open.feishu.cn/document/server-docs/group/chat-announcement/get>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, validate_required,
};

use crate::{
    endpoints::IM_V1_CHATS,
    im::v1::{
        chat::announcement::models::GetChatAnnouncementResponse, message::models::UserIdType,
    },
};

/// 获取群公告信息请求
///
/// 用于获取指定群聊的公告信息。
///
/// # 字段说明
///
/// - `config`: 配置信息
/// - `chat_id`: 群 ID，必填
/// - `user_id_type`: 用户 ID 类型（可选，默认 open_id）
///
/// # 示例
///
/// ```rust,ignore
/// let request = GetChatAnnouncementRequest::new(config)
///     .chat_id("oc_xxx")
///     .user_id_type(UserIdType::OpenId);
/// ```
pub struct GetChatAnnouncementRequest {
    config: Config,
    chat_id: String,
    user_id_type: Option<UserIdType>,
}

impl GetChatAnnouncementRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            chat_id: String::new(),
            user_id_type: None,
        }
    }

    /// 群 ID（路径参数）。
    pub fn chat_id(mut self, chat_id: impl Into<String>) -> Self {
        self.chat_id = chat_id.into();
        self
    }

    /// 用户 ID 类型（查询参数）。
    pub fn user_id_type(mut self, user_id_type: UserIdType) -> Self {
        self.user_id_type = Some(user_id_type);
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<GetChatAnnouncementResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<GetChatAnnouncementResponse> {
        // === 必填字段验证 ===
        validate_required!(self.chat_id, "chat_id 不能为空");

        let mut req: ApiRequest<GetChatAnnouncementResponse> =
            ApiRequest::get(format!("{}/{}/announcement", IM_V1_CHATS, self.chat_id));

        if let Some(user_id_type) = self.user_id_type {
            req = req.query("user_id_type", user_id_type.as_str());
        }
        Transport::request_typed(req, &self.config, Some(option), "获取群公告信息").await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_get_chat_announcement_request_builder() {
        let config = Config::default();
        let request = GetChatAnnouncementRequest::new(config).chat_id("oc_xxx");
        assert_eq!(request.chat_id, "oc_xxx");
    }

    #[test]
    fn test_get_chat_announcement_request_with_user_id_type() {
        let config = Config::default();
        let request = GetChatAnnouncementRequest::new(config)
            .chat_id("oc_xxx")
            .user_id_type(UserIdType::OpenId);
        assert_eq!(request.user_id_type, Some(UserIdType::OpenId));
    }

    #[test]
    fn test_get_chat_announcement_request_default_values() {
        let config = Config::default();
        let request = GetChatAnnouncementRequest::new(config);
        assert_eq!(request.chat_id, "");
        assert_eq!(request.user_id_type, None);
    }

    #[test]
    fn test_get_chat_announcement_request_with_all_options() {
        let config = Config::default();
        let request = GetChatAnnouncementRequest::new(config)
            .chat_id("oc_xxx")
            .user_id_type(UserIdType::UnionId);
        assert_eq!(request.chat_id, "oc_xxx");
        assert_eq!(request.user_id_type, Some(UserIdType::UnionId));
    }
}

#[cfg(test)]
mod offline_thirty_ninth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_announcement_get() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(
            GetChatAnnouncementRequest::new(config)
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/im/v1/chats/oc_1/announcement"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": {
                    "content": "hi",
                    "revision": "1",
                    "create_time": "1",
                    "update_time": "1",
                    "owner_id_type": "open_id",
                    "owner_id": "ou_1",
                    "modifier_id_type": "open_id",
                    "modifier_id": "ou_1"
                }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        GetChatAnnouncementRequest::new(config.clone())
            .chat_id("oc_1")
            .user_id_type(UserIdType::OpenId)
            .execute()
            .await
            .expect("get");
        GetChatAnnouncementRequest::new(config)
            .chat_id("oc_1")
            .user_id_type(UserIdType::UserId)
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}

#[cfg(test)]
mod unit85_announcement_get_without_user_id_type {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit85_announcement_get_without_user_id_type() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/im/v1/chats/oc085/announcement"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "content": "公告",
                    "revision": "2",
                    "create_time": "1",
                    "update_time": "2",
                    "owner_id_type": "open_id",
                    "owner_id": "ou_085",
                    "modifier_id_type": "open_id",
                    "modifier_id": "ou_085"
                }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let resp = GetChatAnnouncementRequest::new(config)
            .chat_id("oc085")
            .execute()
            .await
            .expect("announcement without user_id_type");
        assert_eq!(resp.content, "公告");
        assert_eq!(resp.revision, "2");
        let received = server.received_requests().await.unwrap_or_default();
        let query = received[0].url.query().unwrap_or("");
        assert!(!query.contains("user_id_type="), "{query}");
    }
}
