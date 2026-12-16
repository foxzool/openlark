//! 删除消息表情回复
//!
//! docPath: <https://open.feishu.cn/document/server-docs/im-v1/message-reaction/delete>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, validate_required,
};

use crate::{endpoints::IM_V1_MESSAGES, im::v1::message::reaction::models::MessageReaction};

/// 删除消息表情回复请求
///
/// 用于删除指定消息的表情回复。
///
/// # 字段说明
///
/// - `config`: 配置信息
/// - `message_id`: 消息 ID，必填
/// - `reaction_id`: 表情回复 ID，必填
///
/// # 示例
///
/// ```rust,ignore
/// let request = DeleteMessageReactionRequest::new(config)
///     .message_id("msg_xxx")
///     .reaction_id("reaction_xxx")
///     .execute().await?;
/// ```
pub struct DeleteMessageReactionRequest {
    config: Config,
    message_id: String,
    reaction_id: String,
}

impl DeleteMessageReactionRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            message_id: String::new(),
            reaction_id: String::new(),
        }
    }

    /// 消息 ID（路径参数）
    pub fn message_id(mut self, message_id: impl Into<String>) -> Self {
        self.message_id = message_id.into();
        self
    }

    /// 表情回复 ID（路径参数）
    pub fn reaction_id(mut self, reaction_id: impl Into<String>) -> Self {
        self.reaction_id = reaction_id.into();
        self
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/server-docs/im-v1/message-reaction/delete>
    pub async fn execute(self) -> SDKResult<MessageReaction> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<MessageReaction> {
        // === 必填字段验证 ===
        validate_required!(self.message_id, "message_id 不能为空");
        validate_required!(self.reaction_id, "reaction_id 不能为空");

        // url: DELETE:/open-apis/im/v1/messages/:message_id/reactions/:reaction_id
        let req: ApiRequest<MessageReaction> = ApiRequest::delete(format!(
            "{}/{}/reactions/{}",
            IM_V1_MESSAGES, self.message_id, self.reaction_id
        ));

        Transport::request_typed(req, &self.config, Some(option), "删除消息表情回复").await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_delete_message_reaction_request_builder() {
        let config = Config::default();
        let request = DeleteMessageReactionRequest::new(config)
            .message_id("msg_xxx")
            .reaction_id("reaction_xxx");
        assert_eq!(request.message_id, "msg_xxx");
        assert_eq!(request.reaction_id, "reaction_xxx");
    }

    #[test]
    fn test_delete_message_reaction_request_default_values() {
        let config = Config::default();
        let request = DeleteMessageReactionRequest::new(config);
        assert_eq!(request.message_id, "");
        assert_eq!(request.reaction_id, "");
    }

    #[test]
    fn test_delete_message_reaction_request_chaining() {
        let config = Config::default();
        let request = DeleteMessageReactionRequest::new(config)
            .message_id("msg_xxx")
            .reaction_id("reaction_xxx");
        assert_eq!(request.message_id, "msg_xxx");
        assert_eq!(request.reaction_id, "reaction_xxx");
    }
}

#[cfg(test)]
mod offline_thirty_eighth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_reaction_delete() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(
            DeleteMessageReactionRequest::new(config)
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path("/open-apis/im/v1/messages/om_1/reactions/r1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "reaction_id": "r1",
                    "operator": { "operator_id": "ou_1", "operator_type": "user" },
                    "action_time": "1",
                    "reaction_type": { "emoji_type": "SMILE" }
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
        DeleteMessageReactionRequest::new(config.clone())
            .message_id("om_1")
            .reaction_id("r1")
            .execute()
            .await
            .expect("delete");
        DeleteMessageReactionRequest::new(config)
            .message_id("om_1")
            .reaction_id("r1")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
