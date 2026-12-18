//! 获取公共邮箱成员列表
//! docPath: <https://open.feishu.cn/document/server-docs/mail-v1/public-mailbox/public_mailbox/list>

use crate::common::api_endpoints::MailApiV1;
use crate::mail::mail::v1::public_mailbox::member::models::PublicMailboxMemberListResponse;
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
};
use std::sync::Arc;

/// 公共邮箱成员列表请求
#[derive(Debug, Clone)]
pub struct PublicMailboxMemberListRequest {
    config: Arc<Config>,
    mailbox_id: String,
    /// 分页标记
    page_token: Option<String>,
    /// 每页数量
    page_size: Option<i32>,
}

impl PublicMailboxMemberListRequest {
    /// 创建新的实例。
    pub fn new(config: Arc<Config>, mailbox_id: impl Into<String>) -> Self {
        Self {
            config,
            mailbox_id: mailbox_id.into(),
            page_token: None,
            page_size: None,
        }
    }

    /// 设置分页标记
    pub fn page_token(mut self, page_token: impl Into<String>) -> Self {
        self.page_token = Some(page_token.into());
        self
    }

    /// 设置每页数量
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<PublicMailboxMemberListResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<PublicMailboxMemberListResponse> {
        let api_endpoint = MailApiV1::PublicMailboxMemberList(self.mailbox_id.clone());
        let mut request = ApiRequest::<PublicMailboxMemberListResponse>::get(api_endpoint.to_url());

        if let Some(page_token) = &self.page_token {
            request = request.query("page_token", page_token);
        }
        if let Some(page_size) = &self.page_size {
            request = request.query("page_size", page_size.to_string());
        }

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "获取公共邮箱成员列表",
        )
        .await
    }
}

impl ApiResponseTrait for PublicMailboxMemberListResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_public_mailbox_member_list_request() {
        let config = Arc::new(
            openlark_core::config::Config::builder()
                .app_id("test")
                .app_secret("test")
                .build(),
        );

        let request = PublicMailboxMemberListRequest::new(config, "mailbox_123".to_string())
            .page_token("token_123".to_string())
            .page_size(20);

        assert_eq!(request.mailbox_id, "mailbox_123");
        assert_eq!(request.page_token, Some("token_123".to_string()));
        assert_eq!(request.page_size, Some(20));
    }
}

#[cfg(test)]
mod offline_twentieth_unit {
    use super::*;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_public_mailbox_member_list_execute() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path_regex(
                r"^/open-apis/mail/v1/public_mailboxes/mailbox_123/members",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "items": [], "has_more": false }
            })))
            .mount(&server)
            .await;
        let config = Arc::new(
            openlark_core::config::Config::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .base_url(server.uri())
                .enable_token_cache(false)
                .build(),
        );
        PublicMailboxMemberListRequest::new(config.clone(), "mailbox_123")
            .page_token("tok")
            .page_size(10)
            .execute()
            .await
            .expect("members");
        PublicMailboxMemberListRequest::new(config, "mailbox_123")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("members options");
        assert_eq!(
            PublicMailboxMemberListResponse::data_format(),
            ResponseFormat::Data
        );
    }
}
