//! 更新自动回复。
//!
//! `PUT /open-apis/mail/v1/user_mailboxes/:user_mailbox_id/settings/auto_reply`，只接受 user access token。
//!
//! docPath: <https://open.feishu.cn/document/uAjLw4CM/ukTMukTMukTM/reference/mail-v1/user_mailbox-setting/update_auto_reply>

use super::models::UserMailboxAutoReplyImage;
use crate::common::api_endpoints::MailApiV1;
use openlark_core::api::{ApiRequest, ApiResponseTrait, ResponseFormat};
use openlark_core::config::Config;
use openlark_core::constants::AccessTokenType;
use openlark_core::http::Transport;
use openlark_core::req_option::RequestOption;
use openlark_core::{SDKResult, validate_required};
use serde::{Deserialize, Serialize};

/// 更新自动回复请求。
#[derive(Debug, Clone)]
pub struct UpdateAutoReplyRequest {
    config: Config,
    user_mailbox_id: String,
    body: UpdateAutoReplyRequestBody,
}

/// 更新自动回复请求体。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct UpdateAutoReplyRequestBody {
    /// 是否开启自动回复。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// 自动回复正文 HTML；`enabled=true` 时不能为空。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_html: Option<String>,
    /// 自动回复正文中的内联图片。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<UserMailboxAutoReplyImage>>,
    /// 开始时间，Unix 毫秒级时间戳字符串；0 表示立即生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<String>,
    /// 结束时间，Unix 毫秒级时间戳字符串；0 表示不设结束时间。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<String>,
    /// 自动回复时间范围对应的 UTC 偏移秒数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    /// 是否仅向租户内成员发送自动回复。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only_send_to_tenant: Option<bool>,
}

/// 更新自动回复响应数据。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct UpdateAutoReplyResponse {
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

impl ApiResponseTrait for UpdateAutoReplyResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl UpdateAutoReplyRequest {
    /// 创建请求。
    pub fn new(config: Config, user_mailbox_id: impl Into<String>) -> Self {
        Self {
            config,
            user_mailbox_id: user_mailbox_id.into(),
            body: UpdateAutoReplyRequestBody::default(),
        }
    }

    /// 设置是否开启自动回复。
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.body.enabled = Some(enabled);
        self
    }

    /// 设置自动回复正文 HTML。
    pub fn content_html(mut self, content_html: impl Into<String>) -> Self {
        self.body.content_html = Some(content_html.into());
        self
    }

    /// 设置自动回复正文中的内联图片。
    pub fn images(mut self, images: Vec<UserMailboxAutoReplyImage>) -> Self {
        self.body.images = Some(images);
        self
    }

    /// 设置开始时间（Unix 毫秒级时间戳字符串）。
    pub fn start_time(mut self, start_time: impl Into<String>) -> Self {
        self.body.start_time = Some(start_time.into());
        self
    }

    /// 设置结束时间（Unix 毫秒级时间戳字符串）。
    pub fn end_time(mut self, end_time: impl Into<String>) -> Self {
        self.body.end_time = Some(end_time.into());
        self
    }

    /// 设置 UTC 偏移秒数。
    pub fn time_zone(mut self, time_zone: impl Into<String>) -> Self {
        self.body.time_zone = Some(time_zone.into());
        self
    }

    /// 设置是否仅向租户内成员发送。
    pub fn only_send_to_tenant(mut self, only_send_to_tenant: bool) -> Self {
        self.body.only_send_to_tenant = Some(only_send_to_tenant);
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<UpdateAutoReplyResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<UpdateAutoReplyResponse> {
        validate_required!(self.user_mailbox_id, "user_mailbox_id 不能为空");
        if self.body.enabled == Some(true) {
            let content_html = self.body.content_html.as_deref().unwrap_or_default();
            validate_required!(content_html, "enabled=true 时 content_html 不能为空");
        }
        let request = ApiRequest::<UpdateAutoReplyResponse>::put(
            MailApiV1::UserMailboxSettingUpdateAutoReply(self.user_mailbox_id).to_url(),
        )
        .with_supported_access_token_types(vec![AccessTokenType::User])
        .body(serde_json::to_value(&self.body)?);
        Transport::request_typed(request, &self.config, Some(option), "更新自动回复").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{body_json, header, method, path};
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
    async fn update_auto_reply_puts_body() {
        let server = MockServer::start().await;
        Mock::given(method("PUT"))
            .and(path(
                "/open-apis/mail/v1/user_mailboxes/me/settings/auto_reply",
            ))
            .and(header("Authorization", "Bearer test-user-token"))
            .and(body_json(json!({
                "enabled": true,
                "content_html": "<html><body>休假中</body></html>",
                "start_time": "0",
                "end_time": "0",
                "time_zone": "28800",
                "only_send_to_tenant": false
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "enabled": true,
                    "content_summary": "休假中",
                    "last_updated_time": "1754467200000"
                }
            })))
            .expect(1)
            .mount(&server)
            .await;

        let response = UpdateAutoReplyRequest::new(config(&server), "me")
            .enabled(true)
            .content_html("<html><body>休假中</body></html>")
            .start_time("0")
            .end_time("0")
            .time_zone("28800")
            .only_send_to_tenant(false)
            .execute_with_options(
                RequestOption::builder()
                    .user_access_token("test-user-token")
                    .build(),
            )
            .await
            .expect("请求应成功");
        assert_eq!(response.enabled, Some(true));
        assert_eq!(response.content_summary.as_deref(), Some("休假中"));
    }
    #[tokio::test]
    async fn enabled_true_rejects_missing_content_html() {
        let server = MockServer::start().await;
        let err = UpdateAutoReplyRequest::new(config(&server), "me")
            .enabled(true)
            .execute_with_options(
                RequestOption::builder()
                    .user_access_token("test-user-token")
                    .build(),
            )
            .await
            .expect_err("enabled=true 且缺少 content_html 应在本地拒绝");
        assert!(err.to_string().contains("content_html"), "{err}");
    }

    #[tokio::test]
    async fn enabled_true_rejects_whitespace_content_html() {
        let server = MockServer::start().await;
        let err = UpdateAutoReplyRequest::new(config(&server), "me")
            .enabled(true)
            .content_html("   ")
            .execute_with_options(
                RequestOption::builder()
                    .user_access_token("test-user-token")
                    .build(),
            )
            .await
            .expect_err("enabled=true 时纯空白 content_html 应在本地拒绝");
        assert!(err.to_string().contains("content_html"), "{err}");
    }

    #[tokio::test]
    async fn enabled_false_allows_missing_content_html() {
        let server = MockServer::start().await;
        Mock::given(method("PUT"))
            .and(path(
                "/open-apis/mail/v1/user_mailboxes/me/settings/auto_reply",
            ))
            .and(header("Authorization", "Bearer test-user-token"))
            .and(body_json(json!({"enabled": false})))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {"enabled": false}
            })))
            .expect(1)
            .mount(&server)
            .await;

        let response = UpdateAutoReplyRequest::new(config(&server), "me")
            .enabled(false)
            .execute_with_options(
                RequestOption::builder()
                    .user_access_token("test-user-token")
                    .build(),
            )
            .await
            .expect("enabled=false 时缺少 content_html 应允许");
        assert_eq!(response.enabled, Some(false));
    }
}

#[cfg(test)]
mod offline_forty_eighth_unit {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn cfg(base: impl Into<String>) -> Config {
        Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(base)
            .enable_token_cache(false)
            .build()
    }

    #[tokio::test]
    async fn auto_reply_images_and_execute() {
        let server = MockServer::start().await;
        Mock::given(method("PUT"))
            .and(path(
                "/open-apis/mail/v1/user_mailboxes/me/settings/auto_reply",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let _ = UpdateAutoReplyRequest::new(cfg(server.uri()), "me")
            .enabled(false)
            .images(vec![UserMailboxAutoReplyImage::default()])
            .execute_with_options(
                RequestOption::builder()
                    .user_access_token("user-token")
                    .build(),
            )
            .await;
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
        let _result = UpdateAutoReplyRequest::new(config, "me")
            .enabled(false)
            .execute()
            .await;
        let _ = _result;
    }
}
