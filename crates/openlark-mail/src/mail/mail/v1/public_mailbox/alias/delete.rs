//! 删除公共邮箱别名
//! docPath: <https://open.feishu.cn/document/server-docs/mail-v1/public-mailbox/public_mailbox/delete>

use crate::common::api_endpoints::MailApiV1;
use crate::mail::mail::v1::public_mailbox::alias::models::DeletePublicMailboxAliasResponse;
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    validate_required,
};
use std::sync::Arc;

/// 删除公共邮箱别名请求
#[derive(Debug, Clone)]
pub struct DeletePublicMailboxAliasRequest {
    config: Arc<Config>,
    mailbox_id: String,
    alias_id: String,
}

impl DeletePublicMailboxAliasRequest {
    /// 创建新的实例。
    pub fn new(config: Arc<Config>, mailbox_id: String, alias_id: String) -> Self {
        Self {
            config,
            mailbox_id,
            alias_id,
        }
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<DeletePublicMailboxAliasResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<DeletePublicMailboxAliasResponse> {
        validate_required!(self.mailbox_id.trim(), "公共邮箱ID不能为空");
        validate_required!(self.alias_id.trim(), "别名ID不能为空");

        let api_endpoint =
            MailApiV1::PublicMailboxAliasDelete(self.mailbox_id.clone(), self.alias_id.clone());
        let request = ApiRequest::<DeletePublicMailboxAliasResponse>::delete(api_endpoint.to_url());

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "删除公共邮箱别名",
        )
        .await
    }
}

impl ApiResponseTrait for DeletePublicMailboxAliasResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_delete_public_mailbox_alias_request() {
        let config = Arc::new(
            openlark_core::config::Config::builder()
                .app_id("test")
                .app_secret("test")
                .build(),
        );

        let request = DeletePublicMailboxAliasRequest::new(
            config,
            "mailbox_123".to_string(),
            "alias_456".to_string(),
        );
        assert_eq!(request.mailbox_id, "mailbox_123");
        assert_eq!(request.alias_id, "alias_456");
    }
}

#[cfg(test)]
mod offline_twenty_fourth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_public_mailbox_alias_delete() {
        let config = Arc::new(Config::builder().app_id("ci").app_secret("ci").build());
        assert!(
            DeletePublicMailboxAliasRequest::new(config.clone(), "".into(), "a".into())
                .execute()
                .await
                .is_err()
        );
        assert!(
            DeletePublicMailboxAliasRequest::new(config, "mb".into(), "".into())
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path(
                "/open-apis/mail/v1/public_mailboxes/mailbox_123/aliases/alias_456",
            ))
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
        DeletePublicMailboxAliasRequest::new(
            config.clone(),
            "mailbox_123".into(),
            "alias_456".into(),
        )
        .execute()
        .await
        .expect("delete");
        DeletePublicMailboxAliasRequest::new(config, "mailbox_123".into(), "alias_456".into())
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("delete options");
        assert_eq!(
            DeletePublicMailboxAliasResponse::data_format(),
            ResponseFormat::Data
        );
    }
}
