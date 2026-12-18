//! 获取公共邮箱成员详情
//! docPath: <https://open.feishu.cn/document/server-docs/mail-v1/public-mailbox/public_mailbox/get>

use crate::common::api_endpoints::MailApiV1;
use crate::mail::mail::v1::public_mailbox::member::models::GetPublicMailboxMemberResponse;
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    validate_required,
};
use std::sync::Arc;

/// 获取公共邮箱成员请求
#[derive(Debug, Clone)]
pub struct GetPublicMailboxMemberRequest {
    config: Arc<Config>,
    mailbox_id: String,
    member_id: String,
}

impl GetPublicMailboxMemberRequest {
    /// 创建新的实例。
    pub fn new(config: Arc<Config>, mailbox_id: String, member_id: String) -> Self {
        Self {
            config,
            mailbox_id,
            member_id,
        }
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<GetPublicMailboxMemberResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<GetPublicMailboxMemberResponse> {
        validate_required!(self.mailbox_id.trim(), "公共邮箱ID不能为空");
        validate_required!(self.member_id.trim(), "成员ID不能为空");

        let api_endpoint =
            MailApiV1::PublicMailboxMemberGet(self.mailbox_id.clone(), self.member_id.clone());
        let request = ApiRequest::<GetPublicMailboxMemberResponse>::get(api_endpoint.to_url());

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "获取公共邮箱成员",
        )
        .await
    }
}

impl ApiResponseTrait for GetPublicMailboxMemberResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_get_public_mailbox_member_request() {
        let config = Arc::new(
            openlark_core::config::Config::builder()
                .app_id("test")
                .app_secret("test")
                .build(),
        );

        let request = GetPublicMailboxMemberRequest::new(
            config,
            "mailbox_123".to_string(),
            "member_456".to_string(),
        );
        assert_eq!(request.mailbox_id, "mailbox_123");
        assert_eq!(request.member_id, "member_456");
    }
}

#[cfg(test)]
mod offline_twenty_third_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_public_mailbox_member_get() {
        let config = Arc::new(
            Config::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .build(),
        );
        assert!(
            GetPublicMailboxMemberRequest::new(config.clone(), "".into(), "m1".into())
                .execute()
                .await
                .is_err()
        );
        assert!(
            GetPublicMailboxMemberRequest::new(config, "mb".into(), "".into())
                .execute()
                .await
                .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(
                "/open-apis/mail/v1/public_mailboxes/mailbox_123/members/member_456",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": {
                    "member_id": "member_456",
                    "email": "member@example.com",
                    "member_type": 1,
                    "create_time": "1"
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
        GetPublicMailboxMemberRequest::new(
            config.clone(),
            "mailbox_123".into(),
            "member_456".into(),
        )
        .execute()
        .await
        .expect("get");
        GetPublicMailboxMemberRequest::new(config, "mailbox_123".into(), "member_456".into())
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("get options");
        assert_eq!(
            GetPublicMailboxMemberResponse::data_format(),
            ResponseFormat::Data
        );
    }
}
