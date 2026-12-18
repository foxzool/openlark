//! 删除公共邮箱
//! docPath: <https://open.feishu.cn/document/server-docs/mail-v1/public-mailbox/public_mailbox/delete>

use crate::common::api_endpoints::MailApiV1;
use crate::mail::mail::v1::public_mailbox::models::DeletePublicMailboxResponse;
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    validate_required,
};
use std::sync::Arc;

/// 删除公共邮箱请求
#[derive(Debug, Clone)]
pub struct DeletePublicMailboxRequest {
    config: Arc<Config>,
    mailbox_id: String,
}

impl DeletePublicMailboxRequest {
    /// 创建新的实例。
    pub fn new(config: Arc<Config>, mailbox_id: String) -> Self {
        Self { config, mailbox_id }
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<DeletePublicMailboxResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<DeletePublicMailboxResponse> {
        validate_required!(self.mailbox_id.trim(), "公共邮箱ID不能为空");

        let api_endpoint = MailApiV1::PublicMailboxDelete(self.mailbox_id.clone());
        let request = ApiRequest::<DeletePublicMailboxResponse>::delete(api_endpoint.to_url());

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "删除公共邮箱",
        )
        .await
    }
}

impl ApiResponseTrait for DeletePublicMailboxResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_delete_public_mailbox_request() {
        let config = Arc::new(
            openlark_core::config::Config::builder()
                .app_id("test")
                .app_secret("test")
                .build(),
        );

        let request = DeletePublicMailboxRequest::new(config, "mailbox_123".to_string());
        assert_eq!(request.mailbox_id, "mailbox_123");
    }
}

#[cfg(test)]
mod offline_twenty_fourth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_public_mailbox_delete() {
        let config = Arc::new(Config::builder().app_id("ci").app_secret("ci").build());
        assert!(
            DeletePublicMailboxRequest::new(config, "".into())
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path("/open-apis/mail/v1/public_mailboxes/mailbox_123"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "success": true }
            })))
            .mount(&server)
            .await;
        let config = Arc::new(
            Config::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .base_url(server.uri())
                .enable_token_cache(false)
                .build(),
        );
        DeletePublicMailboxRequest::new(config.clone(), "mailbox_123".into())
            .execute()
            .await
            .expect("delete");
        DeletePublicMailboxRequest::new(config, "mailbox_123".into())
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("delete options");
        assert_eq!(
            DeletePublicMailboxResponse::data_format(),
            ResponseFormat::Data
        );
    }
}
