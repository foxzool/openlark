//! 创建公共邮箱别名
//! docPath: <https://open.feishu.cn/document/server-docs/mail-v1/public-mailbox/public_mailbox/create>

use crate::common::{api_endpoints::MailApiV1, api_utils::*};
use crate::mail::mail::v1::public_mailbox::alias::models::{
    CreatePublicMailboxAliasBody, CreatePublicMailboxAliasResponse,
};
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    validate_required,
};
use std::sync::Arc;

/// 创建公共邮箱别名请求
#[derive(Debug, Clone)]
pub struct CreatePublicMailboxAliasRequest {
    config: Arc<Config>,
    mailbox_id: String,
    body: CreatePublicMailboxAliasBody,
}

impl CreatePublicMailboxAliasRequest {
    /// 创建新的实例。
    pub fn new(config: Arc<Config>, mailbox_id: impl Into<String>) -> Self {
        Self {
            config,
            mailbox_id: mailbox_id.into(),
            body: CreatePublicMailboxAliasBody::default(),
        }
    }

    /// 设置别名邮箱地址
    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.body.email = email.into();
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<CreatePublicMailboxAliasResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<CreatePublicMailboxAliasResponse> {
        validate_required!(self.body.email.trim(), "别名邮箱地址不能为空");

        let api_endpoint = MailApiV1::PublicMailboxAliasCreate(self.mailbox_id.clone());
        let mut request =
            ApiRequest::<CreatePublicMailboxAliasResponse>::post(api_endpoint.to_url());

        let request_body = &self.body;
        request = request.body(serialize_params(request_body, "创建公共邮箱别名")?);

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "创建公共邮箱别名",
        )
        .await
    }
}

impl ApiResponseTrait for CreatePublicMailboxAliasResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_create_public_mailbox_alias_request() {
        let config = Arc::new(
            openlark_core::config::Config::builder()
                .app_id("test")
                .app_secret("test")
                .build(),
        );

        let request = CreatePublicMailboxAliasRequest::new(config, "mailbox_123".to_string())
            .email("alias@example.com");

        assert_eq!(request.mailbox_id, "mailbox_123");
        assert_eq!(request.body.email, "alias@example.com");
    }
}

#[cfg(test)]
mod offline_twenty_second_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_public_mailbox_alias_create() {
        let config = Arc::new(
            openlark_core::config::Config::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .build(),
        );
        assert!(
            CreatePublicMailboxAliasRequest::new(config, "mailbox_123")
                .email("  ")
                .execute()
                .await
                .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/mail/v1/public_mailboxes/mailbox_123/aliases",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": {
                    "alias_id": "a_1",
                    "email": "alias@example.com",
                    "create_time": "1"
                }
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
        CreatePublicMailboxAliasRequest::new(config.clone(), "mailbox_123")
            .email("alias@example.com")
            .execute()
            .await
            .expect("create");
        CreatePublicMailboxAliasRequest::new(config, "mailbox_123")
            .email("alias@example.com")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("create options");
        assert_eq!(
            CreatePublicMailboxAliasResponse::data_format(),
            ResponseFormat::Data
        );
    }
}
