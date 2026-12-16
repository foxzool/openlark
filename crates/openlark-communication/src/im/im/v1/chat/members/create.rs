//! 将用户或机器人拉入群聊
//!
//! docPath: <https://open.feishu.cn/document/server-docs/group/chat-member/create>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, validate_required,
};

use crate::{
    common::api_utils::serialize_params,
    endpoints::IM_V1_CHATS,
    im::v1::chat::members::models::{
        CreateChatMembersBody, CreateChatMembersResponse, MemberIdType, SucceedType,
    },
};

/// 将用户或机器人拉入群聊请求
///
/// 用于批量把用户或机器人加入群聊。
pub struct CreateChatMembersRequest {
    config: Config,
    chat_id: String,
    member_id_type: Option<MemberIdType>,
    succeed_type: Option<SucceedType>,
}

impl CreateChatMembersRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            chat_id: String::new(),
            member_id_type: None,
            succeed_type: None,
        }
    }

    /// 群 ID（路径参数）
    pub fn chat_id(mut self, chat_id: impl Into<String>) -> Self {
        self.chat_id = chat_id.into();
        self
    }

    /// 群成员 ID 类型（查询参数，可选，默认 open_id）
    pub fn member_id_type(mut self, member_id_type: MemberIdType) -> Self {
        self.member_id_type = Some(member_id_type);
        self
    }

    /// 出现不可用 ID 后的处理方式（查询参数，可选，默认 0）
    pub fn succeed_type(mut self, succeed_type: SucceedType) -> Self {
        self.succeed_type = Some(succeed_type);
        self
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/server-docs/group/chat-member/create>
    pub async fn execute(
        self,
        body: CreateChatMembersBody,
    ) -> SDKResult<CreateChatMembersResponse> {
        self.execute_with_options(body, openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        body: CreateChatMembersBody,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<CreateChatMembersResponse> {
        validate_required!(self.chat_id, "chat_id 不能为空");
        if body.id_list.is_empty() {
            return Err(openlark_core::error::validation_error(
                "id_list 不能为空".to_string(),
                "成员列表不可为空".to_string(),
            ));
        }

        // url: POST:/open-apis/im/v1/chats/:chat_id/members
        let mut req: ApiRequest<CreateChatMembersResponse> =
            ApiRequest::post(format!("{}/{}/members", IM_V1_CHATS, self.chat_id))
                .body(serialize_params(&body, "将用户或机器人拉入群聊")?);

        if let Some(member_id_type) = self.member_id_type {
            req = req.query("member_id_type", member_id_type.as_str());
        }
        if let Some(succeed_type) = self.succeed_type {
            req = req.query("succeed_type", succeed_type.as_str());
        }

        Transport::request_typed(req, &self.config, Some(option), "将用户或机器人拉入群聊").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::MockServer;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, ResponseTemplate};

    /// 端到端：POST /open-apis/im/v1/chats/test001/members
    #[tokio::test]
    async fn test_create_chat_members_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/im/v1/chats/test001/members"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;

        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();

        let body: CreateChatMembersBody =
            serde_json::from_value(json!({ "id_list": ["test001"] })).expect("body 构造");
        CreateChatMembersRequest::new(config)
            .chat_id("test001".to_string())
            .execute(body)
            .await
            .expect("请求应成功");

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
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
    async fn offline_chat_members_remaining() {
        let body: CreateChatMembersBody =
            serde_json::from_value(serde_json::json!({ "id_list": ["ou_42"] })).expect("body");
        assert!(
            CreateChatMembersRequest::new(offline_plain_config())
                .execute(body.clone())
                .await
                .is_err()
        );
        let empty: CreateChatMembersBody =
            serde_json::from_value(serde_json::json!({ "id_list": [] })).expect("empty");
        assert!(
            CreateChatMembersRequest::new(offline_plain_config())
                .chat_id("oc_42")
                .execute(empty)
                .await
                .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/im/v1/chats/oc_42/members"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { }
            })))
            .mount(&server)
            .await;

        CreateChatMembersRequest::new(offline_mock_config(server.uri()))
            .chat_id("oc_42")
            .member_id_type(MemberIdType::OpenId)
            .succeed_type(SucceedType::Type1)
            .execute_with_options(body, openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
