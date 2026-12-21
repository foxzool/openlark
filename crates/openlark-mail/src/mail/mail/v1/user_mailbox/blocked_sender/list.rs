//! 获取拦截发件人列表。
//!
//! `GET /open-apis/mail/v1/user_mailboxes/:user_mailbox_id/blocked_senders`，只接受 user access token。
//!
//! docPath: <https://open.feishu.cn/document/uAjLw4CM/ukTMukTMukTM/reference/mail-v1/user_mailbox-blocked_sender/list>

use crate::common::api_endpoints::MailApiV1;
use crate::mail::mail::v1::user_mailbox::sender_models::UserSenderRecord;
use openlark_core::api::{ApiRequest, ApiResponseTrait, ResponseFormat};
use openlark_core::config::Config;
use openlark_core::constants::AccessTokenType;
use openlark_core::http::Transport;
use openlark_core::req_option::RequestOption;
use openlark_core::{SDKResult, validate_required};
use serde::{Deserialize, Serialize};

/// 获取拦截发件人列表请求。
#[derive(Debug, Clone)]
pub struct ListBlockedSenderRequest {
    config: Config,
    user_mailbox_id: String,
    keyword: Option<String>,
    page_size: Option<i32>,
    page_token: Option<String>,
}

/// 获取拦截发件人列表响应数据。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct ListBlockedSenderResponse {
    /// 是否还有更多项。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_more: Option<bool>,
    /// 分页标记。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
    /// 用户级名单条目列表，按创建时间倒序。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<UserSenderRecord>>,
}

impl ApiResponseTrait for ListBlockedSenderResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl ListBlockedSenderRequest {
    /// 创建请求。
    pub fn new(config: Config, user_mailbox_id: impl Into<String>) -> Self {
        Self {
            config,
            user_mailbox_id: user_mailbox_id.into(),
            keyword: None,
            page_size: None,
            page_token: None,
        }
    }

    /// 搜索关键词，按发件人地址或域名做前缀匹配。
    pub fn keyword(mut self, keyword: impl Into<String>) -> Self {
        self.keyword = Some(keyword.into());
        self
    }

    /// 每页返回的最大条数，取值范围 1-100，默认 20。
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 分页标记。
    pub fn page_token(mut self, page_token: impl Into<String>) -> Self {
        self.page_token = Some(page_token.into());
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<ListBlockedSenderResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<ListBlockedSenderResponse> {
        validate_required!(self.user_mailbox_id, "user_mailbox_id 不能为空");
        let request = ApiRequest::<ListBlockedSenderResponse>::get(
            MailApiV1::UserMailboxBlockedSenderList(self.user_mailbox_id).to_url(),
        )
        .with_supported_access_token_types(vec![AccessTokenType::User])
        .query_opt("keyword", self.keyword)
        .query_opt("page_size", self.page_size.map(|value| value.to_string()))
        .query_opt("page_token", self.page_token);
        Transport::request_typed(request, &self.config, Some(option), "获取拦截发件人列表").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{header, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn config(server: &MockServer) -> Config {
        Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build()
    }

    #[tokio::test]
    async fn list_reads_items_and_paging() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/mail/v1/user_mailboxes/me/blocked_senders"))
            .and(query_param("keyword", "foo"))
            .and(query_param("page_size", "10"))
            .and(query_param("page_token", "next"))
            .and(header("Authorization", "Bearer test-user-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "has_more": true,
                    "page_token": "next2",
                    "items": [{"sender": "foo@bar.com"}]
                }
            })))
            .expect(1)
            .mount(&server)
            .await;

        let response = ListBlockedSenderRequest::new(config(&server), "me")
            .keyword("foo")
            .page_size(10)
            .page_token("next")
            .execute_with_options(
                RequestOption::builder()
                    .user_access_token("test-user-token")
                    .build(),
            )
            .await
            .expect("请求应成功");
        assert_eq!(response.has_more, Some(true));
        assert_eq!(response.page_token.as_deref(), Some("next2"));
        assert_eq!(
            response
                .items
                .and_then(|mut items| items.pop())
                .and_then(|item| item.sender),
            Some("foo@bar.com".to_string())
        );
    }
    #[tokio::test]
    async fn list_last_page_has_no_page_token() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/mail/v1/user_mailboxes/me/blocked_senders"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "has_more": false,
                    "items": [{"sender": "foo@bar.com"}]
                }
            })))
            .expect(1)
            .mount(&server)
            .await;

        let response = ListBlockedSenderRequest::new(config(&server), "me")
            .execute_with_options(
                RequestOption::builder()
                    .user_access_token("test-user-token")
                    .build(),
            )
            .await
            .expect("请求应成功");
        assert_eq!(response.has_more, Some(false));
        assert_eq!(response.page_token, None, "末页不应返回 page_token");
    }
    #[tokio::test]
    async fn blank_user_mailbox_id_is_rejected() {
        let server = MockServer::start().await;
        let err = ListBlockedSenderRequest::new(config(&server), "   ")
            .execute_with_options(
                RequestOption::builder()
                    .user_access_token("test-user-token")
                    .build(),
            )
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
        let _result = ListBlockedSenderRequest::new(config, "me").execute().await;
        let _ = _result;
    }
}
