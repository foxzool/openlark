//! 更新公共邮箱全部信息
//! docPath: <https://open.feishu.cn/document/server-docs/mail-v1/public-mailbox/public_mailbox/update>

use crate::common::{api_endpoints::MailApiV1, api_utils::*};
use crate::mail::mail::v1::public_mailbox::models::{
    UpdatePublicMailboxBody, UpdatePublicMailboxResponse,
};
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
};
use std::sync::Arc;

/// 更新公共邮箱请求
#[derive(Debug, Clone)]
pub struct UpdatePublicMailboxRequest {
    config: Arc<Config>,
    mailbox_id: String,
    body: UpdatePublicMailboxBody,
}

impl UpdatePublicMailboxRequest {
    /// 创建新的实例。
    pub fn new(config: Arc<Config>, mailbox_id: impl Into<String>) -> Self {
        Self {
            config,
            mailbox_id: mailbox_id.into(),
            body: UpdatePublicMailboxBody::default(),
        }
    }

    /// 设置公共邮箱名称
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.body.name = Some(name.into());
        self
    }

    /// 设置公共邮箱描述
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.body.description = Some(description.into());
        self
    }

    /// 设置公共邮箱所有者的用户 ID
    pub fn owner_user_id(mut self, owner_user_id: impl Into<String>) -> Self {
        self.body.owner_user_id = Some(owner_user_id.into());
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<UpdatePublicMailboxResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<UpdatePublicMailboxResponse> {
        let api_endpoint = MailApiV1::PublicMailboxUpdate(self.mailbox_id.clone());
        let mut request = ApiRequest::<UpdatePublicMailboxResponse>::put(api_endpoint.to_url());

        let request_body = &self.body;
        request = request.body(serialize_params(request_body, "更新公共邮箱")?);

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "更新公共邮箱",
        )
        .await
    }
}

impl ApiResponseTrait for UpdatePublicMailboxResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_update_public_mailbox_request() {
        let config = Arc::new(
            openlark_core::config::Config::builder()
                .app_id("test")
                .app_secret("test")
                .build(),
        );

        let request = UpdatePublicMailboxRequest::new(config, "mailbox_123".to_string())
            .name("new_name@example.com");

        assert_eq!(request.mailbox_id, "mailbox_123");
        assert_eq!(request.body.name, Some("new_name@example.com".to_string()));
    }
}

#[cfg(test)]
mod offline_nineteenth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_public_mailbox_update_execute() {
        let server = MockServer::start().await;
        Mock::given(method("PUT"))
            .and(path("/open-apis/mail/v1/public_mailboxes/mailbox_123"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "public_mailbox_id": "mailbox_123", "update_time": "1" }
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
        UpdatePublicMailboxRequest::new(config.clone(), "mailbox_123")
            .name("new_name@example.com")
            .description("d")
            .owner_user_id("ou_1")
            .execute()
            .await
            .expect("update");
        UpdatePublicMailboxRequest::new(config, "mailbox_123")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("update options");
        assert_eq!(
            UpdatePublicMailboxResponse::data_format(),
            ResponseFormat::Data
        );
    }
}
