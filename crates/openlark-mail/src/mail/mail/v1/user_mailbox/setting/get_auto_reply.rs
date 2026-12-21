//! 获取自动回复。
//!
//! `GET /open-apis/mail/v1/user_mailboxes/:user_mailbox_id/settings/auto_reply`，只接受 user access token。
//!
//! docPath: <https://open.feishu.cn/document/uAjLw4CM/ukTMukTMukTM/reference/mail-v1/user_mailbox-setting/get_auto_reply>

use super::models::UserMailboxAutoReplyImage;
use crate::common::api_endpoints::MailApiV1;
use openlark_core::api::{ApiRequest, ApiResponseTrait, ResponseFormat};
use openlark_core::config::Config;
use openlark_core::constants::AccessTokenType;
use openlark_core::http::Transport;
use openlark_core::req_option::RequestOption;
use openlark_core::{SDKResult, validate_required};
use serde::{Deserialize, Serialize};

/// 获取自动回复请求。
#[derive(Debug, Clone)]
pub struct GetAutoReplyRequest {
    config: Config,
    user_mailbox_id: String,
}

/// 获取自动回复响应数据。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct GetAutoReplyResponse {
    /// 是否开启自动回复。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// 自动回复正文 HTML。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_html: Option<String>,
    /// 自动回复正文摘要。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_summary: Option<String>,
    /// 开始时间，Unix 毫秒级时间戳字符串。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_time: Option<String>,
    /// 结束时间，Unix 毫秒级时间戳字符串。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_time: Option<String>,
    /// 自动回复时间范围对应的 UTC 偏移秒数。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    /// 是否仅向租户内成员发送自动回复。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub only_send_to_tenant: Option<bool>,
    /// 最后更新时间，Unix 毫秒级时间戳字符串。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_updated_time: Option<String>,
    /// 自动回复正文中的内联图片。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<UserMailboxAutoReplyImage>>,
}

impl ApiResponseTrait for GetAutoReplyResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl GetAutoReplyRequest {
    /// 创建请求。
    pub fn new(config: Config, user_mailbox_id: impl Into<String>) -> Self {
        Self {
            config,
            user_mailbox_id: user_mailbox_id.into(),
        }
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<GetAutoReplyResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<GetAutoReplyResponse> {
        validate_required!(self.user_mailbox_id, "user_mailbox_id 不能为空");
        let request = ApiRequest::<GetAutoReplyResponse>::get(
            MailApiV1::UserMailboxSettingGetAutoReply(self.user_mailbox_id).to_url(),
        )
        .with_supported_access_token_types(vec![AccessTokenType::User]);
        Transport::request_typed(request, &self.config, Some(option), "获取自动回复").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{header, method, path};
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
    async fn get_auto_reply_reads_official_fields() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(
                "/open-apis/mail/v1/user_mailboxes/me/settings/auto_reply",
            ))
            .and(header("Authorization", "Bearer test-user-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "enabled": true,
                    "content_html": "<html><body>休假中</body></html>",
                    "content_summary": "休假中",
                    "start_time": "0",
                    "end_time": "0",
                    "time_zone": "28800",
                    "only_send_to_tenant": false,
                    "last_updated_time": "1754467200000",
                    "images": [{
                        "image_name": "image.png",
                        "file_key": "boxcnOj88GDkmWGm2zsTyCBqoLB",
                        "cid": "image.png",
                        "file_size": "12976"
                    }]
                }
            })))
            .expect(1)
            .mount(&server)
            .await;

        let response = GetAutoReplyRequest::new(config(&server), "me")
            .execute_with_options(
                RequestOption::builder()
                    .user_access_token("test-user-token")
                    .build(),
            )
            .await
            .expect("请求应成功");
        assert_eq!(response.enabled, Some(true));
        assert_eq!(response.content_summary.as_deref(), Some("休假中"));
        assert_eq!(
            response
                .images
                .and_then(|mut items| items.pop())
                .and_then(|item| item.file_key),
            Some("boxcnOj88GDkmWGm2zsTyCBqoLB".to_string())
        );
    }
    #[tokio::test]
    async fn blank_user_mailbox_id_is_rejected() {
        let server = MockServer::start().await;
        let err = GetAutoReplyRequest::new(config(&server), "   ")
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
        let _result = GetAutoReplyRequest::new(config, "me").execute().await;
        let _ = _result;
    }
}
