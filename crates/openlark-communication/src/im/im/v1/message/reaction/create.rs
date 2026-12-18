//! 添加消息表情回复
//!
//! docPath: <https://open.feishu.cn/document/server-docs/im-v1/message-reaction/create>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, validate_required,
};

use crate::{common::api_utils::serialize_params, endpoints::IM_V1_MESSAGES};
// 单独平铺 import：Body/Response 定义在同目录 models.rs，供字段契约核对工具识别
use crate::im::v1::message::reaction::models::{CreateMessageReactionBody, MessageReaction};

/// 添加消息表情回复请求
///
/// 用于为指定消息添加表情回复（emoji reaction）。
///
/// # 字段说明
///
/// - `config`: 配置信息
/// - `message_id`: 消息 ID，必填
///
/// # 示例
///
/// ```rust,ignore
/// let body = CreateMessageReactionBody::new(...);
/// let request = CreateMessageReactionRequest::new(config)
///     .message_id("msg_xxx")
///     .execute(body).await?;
/// ```
pub struct CreateMessageReactionRequest {
    config: Config,
    message_id: String,
}

impl CreateMessageReactionRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            message_id: String::new(),
        }
    }

    /// 消息 ID（路径参数）
    pub fn message_id(mut self, message_id: impl Into<String>) -> Self {
        self.message_id = message_id.into();
        self
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/server-docs/im-v1/message-reaction/create>
    pub async fn execute(self, body: CreateMessageReactionBody) -> SDKResult<MessageReaction> {
        self.execute_with_options(body, openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        body: CreateMessageReactionBody,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<MessageReaction> {
        // === 必填字段验证 ===
        validate_required!(self.message_id, "message_id 不能为空");
        validate_required!(
            body.reaction_type.emoji_type,
            "reaction_type.emoji_type 不能为空"
        );

        // url: POST:/open-apis/im/v1/messages/:message_id/reactions
        let req: ApiRequest<MessageReaction> =
            ApiRequest::post(format!("{}/{}/reactions", IM_V1_MESSAGES, self.message_id))
                .body(serialize_params(&body, "添加消息表情回复")?);

        Transport::request_typed(req, &self.config, Some(option), "添加消息表情回复").await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_create_message_reaction_request_builder() {
        let config = Config::default();
        let request = CreateMessageReactionRequest::new(config).message_id("msg_xxx");
        assert_eq!(request.message_id, "msg_xxx");
    }

    #[test]
    fn test_create_message_reaction_request_default_values() {
        let config = Config::default();
        let request = CreateMessageReactionRequest::new(config);
        assert_eq!(request.message_id, "");
    }

    #[test]
    fn test_create_message_reaction_request_with_different_ids() {
        let config = Config::default();
        let request1 = CreateMessageReactionRequest::new(config.clone()).message_id("msg_111");
        let request2 = CreateMessageReactionRequest::new(config).message_id("msg_222");
        assert_eq!(request1.message_id, "msg_111");
        assert_eq!(request2.message_id, "msg_222");
    }
}

#[cfg(test)]
mod offline_thirty_seventh_unit {
    use super::*;
    use crate::im::v1::message::reaction::models::ReactionType;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn body(emoji: &str) -> CreateMessageReactionBody {
        CreateMessageReactionBody {
            reaction_type: ReactionType {
                emoji_type: emoji.to_string(),
            },
        }
    }

    #[tokio::test]
    async fn offline_reaction_create() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(
            CreateMessageReactionRequest::new(config.clone())
                .message_id("om_1")
                .execute(body(""))
                .await
                .is_err()
        );
        assert!(
            CreateMessageReactionRequest::new(config)
                .execute(body("SMILE"))
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/im/v1/messages/om_1/reactions"))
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
        CreateMessageReactionRequest::new(config.clone())
            .message_id("om_1")
            .execute(body("SMILE"))
            .await
            .expect("reaction");
        CreateMessageReactionRequest::new(config)
            .message_id("om_1")
            .execute_with_options(
                body("SMILE"),
                openlark_core::req_option::RequestOption::default(),
            )
            .await
            .expect("options");
    }
}
