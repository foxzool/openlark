//! 批量删除拦截发件人。
//!
//! `POST /open-apis/mail/v1/user_mailboxes/:user_mailbox_id/blocked_senders/batch_remove`，只接受 user access token。
//!
//! docPath: <https://open.feishu.cn/document/uAjLw4CM/ukTMukTMukTM/reference/mail-v1/user_mailbox-blocked_sender/batch_remove>

use crate::common::api_endpoints::MailApiV1;
use crate::mail::mail::v1::user_mailbox::sender_models::UserSenderFailedItem;
use openlark_core::api::{ApiRequest, ApiResponseTrait, ResponseFormat};
use openlark_core::config::Config;
use openlark_core::constants::AccessTokenType;
use openlark_core::http::Transport;
use openlark_core::req_option::RequestOption;
use openlark_core::{SDKResult, validate_required, validate_required_list};
use serde::{Deserialize, Serialize};

/// 批量删除拦截发件人请求。
#[derive(Debug, Clone)]
pub struct BatchRemoveBlockedSenderRequest {
    config: Config,
    user_mailbox_id: String,
    senders: Vec<String>,
}

/// 批量删除拦截发件人请求体。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BatchRemoveBlockedSenderRequestBody {
    /// 待删除的发件人列表，每项为邮箱地址或域名，单次最多 100 项。
    pub senders: Vec<String>,
}

/// 批量删除拦截发件人响应数据。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct BatchRemoveBlockedSenderResponse {
    /// 部分失败的发件人列表。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed_items: Option<Vec<UserSenderFailedItem>>,
}

impl ApiResponseTrait for BatchRemoveBlockedSenderResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl BatchRemoveBlockedSenderRequest {
    /// 创建请求。
    pub fn new(config: Config, user_mailbox_id: impl Into<String>) -> Self {
        Self {
            config,
            user_mailbox_id: user_mailbox_id.into(),
            senders: Vec::new(),
        }
    }

    /// 设置待删除的发件人列表。
    pub fn senders(mut self, senders: Vec<String>) -> Self {
        self.senders = senders;
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<BatchRemoveBlockedSenderResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<BatchRemoveBlockedSenderResponse> {
        validate_required!(self.user_mailbox_id, "user_mailbox_id 不能为空");
        validate_required_list!(self.senders, 100, "senders 不能为空且不能超过 100 项");
        let body = BatchRemoveBlockedSenderRequestBody {
            senders: self.senders,
        };
        let request = ApiRequest::<BatchRemoveBlockedSenderResponse>::post(
            MailApiV1::UserMailboxBlockedSenderBatchRemove(self.user_mailbox_id).to_url(),
        )
        .with_supported_access_token_types(vec![AccessTokenType::User])
        .body(serde_json::to_value(&body)?);
        Transport::request_typed(request, &self.config, Some(option), "批量删除拦截发件人").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{body_json, header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn config(server: &MockServer) -> Config {
        Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build()
    }

    fn user_option() -> RequestOption {
        RequestOption::builder()
            .user_access_token("test-user-token")
            .build()
    }

    #[test]
    fn endpoint_matches_catalog() {
        assert_eq!(
            MailApiV1::UserMailboxBlockedSenderBatchRemove("me".to_string()).to_url(),
            "/open-apis/mail/v1/user_mailboxes/me/blocked_senders/batch_remove"
        );
    }

    #[test]
    fn request_body_serializes_senders() {
        let body = BatchRemoveBlockedSenderRequestBody {
            senders: vec!["foo@bar.com".to_string(), "example.com".to_string()],
        };
        assert_eq!(
            serde_json::to_value(body).expect("序列化应成功"),
            json!({"senders": ["foo@bar.com", "example.com"]})
        );
    }

    #[tokio::test]
    async fn batch_remove_posts_senders() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/mail/v1/user_mailboxes/me/blocked_senders/batch_remove",
            ))
            .and(header("Authorization", "Bearer test-user-token"))
            .and(body_json(json!({
                "senders": ["foo@bar.com", "example.com"]
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {"failed_items": []}
            })))
            .expect(1)
            .mount(&server)
            .await;

        let response = BatchRemoveBlockedSenderRequest::new(config(&server), "me")
            .senders(vec!["foo@bar.com".to_string(), "example.com".to_string()])
            .execute_with_options(user_option())
            .await
            .expect("请求应成功");
        assert_eq!(response.failed_items, Some(vec![]));
    }

    #[tokio::test]
    async fn empty_senders_are_rejected() {
        let server = MockServer::start().await;
        let err = BatchRemoveBlockedSenderRequest::new(config(&server), "me")
            .execute_with_options(user_option())
            .await
            .expect_err("空 senders 应在本地拒绝");
        assert!(err.to_string().contains("senders"), "{err}");
    }

    #[tokio::test]
    async fn more_than_100_senders_are_rejected() {
        let server = MockServer::start().await;
        let err = BatchRemoveBlockedSenderRequest::new(config(&server), "me")
            .senders(vec!["foo@bar.com".to_string(); 101])
            .execute_with_options(user_option())
            .await
            .expect_err("超过 100 项应在本地拒绝");
        assert!(err.to_string().contains("100"), "{err}");
    }

    #[tokio::test]
    async fn blank_user_mailbox_id_is_rejected() {
        let server = MockServer::start().await;
        let err = BatchRemoveBlockedSenderRequest::new(config(&server), "   ")
            .senders(vec!["foo@bar.com".to_string()])
            .execute_with_options(user_option())
            .await
            .expect_err("空白 user_mailbox_id 应在本地拒绝");
        assert!(err.to_string().contains("user_mailbox_id"), "{err}");
    }
}

#[cfg(test)]
mod offline_sixty_fourth_unit {
    use super::*;
    use wiremock::matchers::any;
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit64_default_execute_runs() {
        let server = MockServer::start().await;
        Mock::given(any())
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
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
        let _result = BatchRemoveBlockedSenderRequest::new(config, "me")
            .senders(vec!["foo@bar.com".into()])
            .execute()
            .await;
        let _ = _result;
    }
}
