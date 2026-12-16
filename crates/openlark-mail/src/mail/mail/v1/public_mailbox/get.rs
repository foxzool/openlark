//! 获取公共邮箱详情
//! docPath: <https://open.feishu.cn/document/server-docs/mail-v1/public-mailbox/public_mailbox/get>

use crate::common::api_endpoints::MailApiV1;
use crate::mail::mail::v1::public_mailbox::models::GetPublicMailboxResponse;
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    validate_required,
};
use std::sync::Arc;

/// 获取公共邮箱请求
#[derive(Debug, Clone)]
pub struct GetPublicMailboxRequest {
    config: Arc<Config>,
    mailbox_id: String,
}

impl GetPublicMailboxRequest {
    /// 创建新的实例。
    pub fn new(config: Arc<Config>, mailbox_id: String) -> Self {
        Self { config, mailbox_id }
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<GetPublicMailboxResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<GetPublicMailboxResponse> {
        validate_required!(self.mailbox_id.trim(), "公共邮箱ID不能为空");

        let api_endpoint = MailApiV1::PublicMailboxGet(self.mailbox_id.clone());
        let request = ApiRequest::<GetPublicMailboxResponse>::get(api_endpoint.to_url());

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "获取公共邮箱",
        )
        .await
    }
}

impl ApiResponseTrait for GetPublicMailboxResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_get_public_mailbox_request() {
        let config = Arc::new(
            openlark_core::config::Config::builder()
                .app_id("test")
                .app_secret("test")
                .build(),
        );

        let request = GetPublicMailboxRequest::new(config, "mailbox_123".to_string());
        assert_eq!(request.mailbox_id, "mailbox_123");
    }
}

#[cfg(test)]
mod offline_twenty_fourth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_public_mailbox_get() {
        let config = Arc::new(Config::builder().app_id("ci").app_secret("ci").build());
        assert!(
            GetPublicMailboxRequest::new(config, "".into())
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/mail/v1/public_mailboxes/mailbox_123"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": {
                    "public_mailbox_id": "mailbox_123",
                    "name": "box",
                    "is_deleted": false,
                    "created_time": "1"
                }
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
        GetPublicMailboxRequest::new(config.clone(), "mailbox_123".into())
            .execute()
            .await
            .expect("get");
        GetPublicMailboxRequest::new(config, "mailbox_123".into())
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("get options");
        assert_eq!(
            GetPublicMailboxResponse::data_format(),
            ResponseFormat::Data
        );
    }
}
