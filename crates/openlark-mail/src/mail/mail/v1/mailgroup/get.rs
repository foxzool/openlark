//! 获取邮件组详情
//! docPath: <https://open.feishu.cn/document/server-docs/mail-v1/mail-group/mailgroup/get>

use crate::common::api_endpoints::MailApiV1;
use crate::mail::mail::v1::mailgroup::models::GetMailGroupResponse;
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    validate_required,
};
use std::sync::Arc;

/// 获取邮件组请求
#[derive(Debug, Clone)]
pub struct GetMailGroupRequest {
    config: Arc<Config>,
    mail_group_id: String,
}

impl GetMailGroupRequest {
    /// 创建新的实例。
    pub fn new(config: Arc<Config>, mail_group_id: String) -> Self {
        Self {
            config,
            mail_group_id,
        }
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<GetMailGroupResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<GetMailGroupResponse> {
        validate_required!(self.mail_group_id.trim(), "邮件组ID不能为空");

        let api_endpoint = MailApiV1::MailGroupGet(self.mail_group_id.clone());
        let request = ApiRequest::<GetMailGroupResponse>::get(api_endpoint.to_url());

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "获取邮件组",
        )
        .await
    }
}

impl ApiResponseTrait for GetMailGroupResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_get_mail_group_request() {
        let config = Arc::new(
            openlark_core::config::Config::builder()
                .app_id("test")
                .app_secret("test")
                .build(),
        );

        let request = GetMailGroupRequest::new(config, "group_123".to_string());
        assert_eq!(request.mail_group_id, "group_123");
    }
}

#[cfg(test)]
mod offline_twenty_fourth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_mailgroup_get() {
        let config = Arc::new(Config::builder().app_id("ci").app_secret("ci").build());
        assert!(
            GetMailGroupRequest::new(config, "".into())
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/mail/v1/mailgroups/group_123"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "mail_group_id": "group_123", "created_at": "1" }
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
        GetMailGroupRequest::new(config.clone(), "group_123".into())
            .execute()
            .await
            .expect("get");
        GetMailGroupRequest::new(config, "group_123".into())
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("get options");
        assert_eq!(GetMailGroupResponse::data_format(), ResponseFormat::Data);
    }
}
