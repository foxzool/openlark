//! 批量创建信任发件人。
//!
//! `POST /open-apis/mail/v1/user_mailboxes/:user_mailbox_id/allow_senders/batch_create`，只接受 user access token。
//!
//! docPath: <https://open.feishu.cn/document/uAjLw4CM/ukTMukTMukTM/reference/mail-v1/user_mailbox-allow_sender/batch_create>

use crate::common::api_endpoints::MailApiV1;
use crate::mail::mail::v1::user_mailbox::sender_models::{UserSenderFailedItem, UserSenderItem};
use openlark_core::api::{ApiRequest, ApiResponseTrait, ResponseFormat};
use openlark_core::config::Config;
use openlark_core::constants::AccessTokenType;
use openlark_core::http::Transport;
use openlark_core::req_option::RequestOption;
use openlark_core::{SDKResult, validate_required, validate_required_list};
use serde::{Deserialize, Serialize};

/// 批量创建信任发件人请求。
#[derive(Debug, Clone)]
pub struct BatchCreateAllowSenderRequest {
    config: Config,
    user_mailbox_id: String,
    items: Vec<UserSenderItem>,
}

/// 批量创建信任发件人请求体。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BatchCreateAllowSenderRequestBody {
    /// 待加入名单的发件人列表，单次最多 100 项。
    pub items: Vec<UserSenderItem>,
}

/// 批量创建信任发件人响应数据。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct BatchCreateAllowSenderResponse {
    /// 部分失败的发件人列表；空列表表示全部成功。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed_items: Option<Vec<UserSenderFailedItem>>,
}

impl ApiResponseTrait for BatchCreateAllowSenderResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl BatchCreateAllowSenderRequest {
    /// 创建请求。
    pub fn new(config: Config, user_mailbox_id: impl Into<String>) -> Self {
        Self {
            config,
            user_mailbox_id: user_mailbox_id.into(),
            items: Vec::new(),
        }
    }

    /// 设置发件人列表。
    pub fn items(mut self, items: Vec<UserSenderItem>) -> Self {
        self.items = items;
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<BatchCreateAllowSenderResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<BatchCreateAllowSenderResponse> {
        validate_required!(self.user_mailbox_id, "user_mailbox_id 不能为空");
        validate_required_list!(self.items, 100, "items 不能为空且不能超过 100 项");
        let body = BatchCreateAllowSenderRequestBody { items: self.items };
        let request = ApiRequest::<BatchCreateAllowSenderResponse>::post(
            MailApiV1::UserMailboxAllowSenderBatchCreate(self.user_mailbox_id).to_url(),
        )
        .with_supported_access_token_types(vec![AccessTokenType::User])
        .body(serde_json::to_value(&body)?);
        Transport::request_typed(request, &self.config, Some(option), "批量创建信任发件人").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::api_endpoints::MailApiV1;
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

    #[test]
    fn endpoint_matches_catalog() {
        assert_eq!(
            MailApiV1::UserMailboxAllowSenderBatchCreate("me".to_string()).to_url(),
            "/open-apis/mail/v1/user_mailboxes/me/allow_senders/batch_create"
        );
    }

    #[tokio::test]
    async fn batch_create_posts_items() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/mail/v1/user_mailboxes/me/allow_senders/batch_create",
            ))
            .and(header("Authorization", "Bearer test-user-token"))
            .and(body_json(json!({
                "items": [{"sender": "foo@bar.com", "sender_type": 1}]
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {"failed_items": [{"sender": "foo@bar.com", "reason_code": "1707031"}]}
            })))
            .expect(1)
            .mount(&server)
            .await;

        let response = BatchCreateAllowSenderRequest::new(config(&server), "me")
            .items(vec![UserSenderItem {
                sender: Some("foo@bar.com".to_string()),
                sender_type: Some(1),
            }])
            .execute_with_options(
                RequestOption::builder()
                    .user_access_token("test-user-token")
                    .build(),
            )
            .await
            .expect("请求应成功");
        assert_eq!(
            response
                .failed_items
                .and_then(|mut items| items.pop())
                .and_then(|item| item.reason_code),
            Some("1707031".to_string())
        );
    }
    #[tokio::test]
    async fn blank_user_mailbox_id_is_rejected() {
        let server = MockServer::start().await;
        let err = BatchCreateAllowSenderRequest::new(config(&server), "   ")
            .execute_with_options(
                RequestOption::builder()
                    .user_access_token("test-user-token")
                    .build(),
            )
            .await
            .expect_err("空白 user_mailbox_id 应在本地拒绝");
        assert!(err.to_string().contains("user_mailbox_id"), "{err}");
    }

    #[tokio::test]
    async fn empty_items_is_rejected() {
        let server = MockServer::start().await;
        let err = BatchCreateAllowSenderRequest::new(config(&server), "me")
            .execute_with_options(
                RequestOption::builder()
                    .user_access_token("test-user-token")
                    .build(),
            )
            .await
            .expect_err("空 items 应在本地拒绝");
        assert!(err.to_string().contains("items"), "{err}");
    }

    #[tokio::test]
    async fn over_100_items_is_rejected() {
        let server = MockServer::start().await;
        let items = (0..101)
            .map(|index| UserSenderItem {
                sender: Some(format!("user{index}@example.com")),
                sender_type: Some(1),
            })
            .collect();
        let err = BatchCreateAllowSenderRequest::new(config(&server), "me")
            .items(items)
            .execute_with_options(
                RequestOption::builder()
                    .user_access_token("test-user-token")
                    .build(),
            )
            .await
            .expect_err("超过 100 项应在本地拒绝");
        assert!(err.to_string().contains("items"), "{err}");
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
        let _result = BatchCreateAllowSenderRequest::new(config, "me")
            .items(vec![UserSenderItem {
                sender: Some("foo@bar.com".into()),
                sender_type: Some(1),
            }])
            .execute()
            .await;
        let _ = _result;
    }
}
