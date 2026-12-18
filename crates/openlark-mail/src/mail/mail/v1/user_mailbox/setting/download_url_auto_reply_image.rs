//! 获取自动回复图片下载链接。
//!
//! `GET /open-apis/mail/v1/user_mailboxes/:user_mailbox_id/settings/auto_reply/images/download_url`，只接受 user access token。
//!
//! docPath: <https://open.feishu.cn/document/uAjLw4CM/ukTMukTMukTM/reference/mail-v1/user_mailbox-setting/download_url_auto_reply_image>

use crate::common::api_endpoints::MailApiV1;
use openlark_core::api::{ApiRequest, ApiResponseTrait, ResponseFormat};
use openlark_core::config::Config;
use openlark_core::constants::AccessTokenType;
use openlark_core::http::Transport;
use openlark_core::req_option::RequestOption;
use openlark_core::{SDKResult, validate_required, validate_required_list};
use serde::{Deserialize, Serialize};

/// 获取自动回复图片下载链接请求。
#[derive(Debug, Clone)]
pub struct DownloadUrlAutoReplyImageRequest {
    config: Config,
    user_mailbox_id: String,
    file_keys: Vec<String>,
}

/// 附件下载链接项。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct AttachmentDownloadUrlItem {
    /// 附件 ID。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment_id: Option<String>,
    /// 下载链接。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub download_url: Option<String>,
}

/// 附件下载失败原因。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct AttachmentDownloadFailedReason {
    /// 附件 ID。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment_id: Option<String>,
    /// 失败原因。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// 获取自动回复图片下载链接响应数据。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct DownloadUrlAutoReplyImageResponse {
    /// 下载链接列表。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub download_urls: Option<Vec<AttachmentDownloadUrlItem>>,
    /// 下载链接获取失败原因列表。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed_reasons: Option<Vec<AttachmentDownloadFailedReason>>,
}

impl ApiResponseTrait for DownloadUrlAutoReplyImageResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl DownloadUrlAutoReplyImageRequest {
    /// 创建请求。
    pub fn new(config: Config, user_mailbox_id: impl Into<String>) -> Self {
        Self {
            config,
            user_mailbox_id: user_mailbox_id.into(),
            file_keys: Vec::new(),
        }
    }

    /// 设置自动回复图片 file_key 列表，每次 1～20 个。
    pub fn file_keys(mut self, file_keys: Vec<String>) -> Self {
        self.file_keys = file_keys;
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<DownloadUrlAutoReplyImageResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<DownloadUrlAutoReplyImageResponse> {
        validate_required!(self.user_mailbox_id, "user_mailbox_id 不能为空");
        validate_required_list!(self.file_keys, 20, "file_keys 不能为空且不能超过 20 个");
        let request = ApiRequest::<DownloadUrlAutoReplyImageResponse>::get(
            MailApiV1::UserMailboxSettingDownloadUrlAutoReplyImage(self.user_mailbox_id).to_url(),
        )
        .with_supported_access_token_types(vec![AccessTokenType::User])
        .query_multi("file_keys", self.file_keys);
        Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "获取自动回复图片下载链接",
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{header, method, path, query_param};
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
    async fn download_url_reads_lists() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(
                "/open-apis/mail/v1/user_mailboxes/me/settings/auto_reply/images/download_url",
            ))
            .and(query_param("file_keys", "boxcnOj88GDkmWGm2zsTyCBqoLB"))
            .and(header("Authorization", "Bearer test-user-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "download_urls": [{
                        "attachment_id": "boxcnOj88GDkmWGm2zsTyCBqoLB",
                        "download_url": "https://example.com/download"
                    }],
                    "failed_reasons": []
                }
            })))
            .expect(1)
            .mount(&server)
            .await;

        let response = DownloadUrlAutoReplyImageRequest::new(config(&server), "me")
            .file_keys(vec!["boxcnOj88GDkmWGm2zsTyCBqoLB".to_string()])
            .execute_with_options(
                RequestOption::builder()
                    .user_access_token("test-user-token")
                    .build(),
            )
            .await
            .expect("请求应成功");
        assert_eq!(
            response
                .download_urls
                .and_then(|mut items| items.pop())
                .and_then(|item| item.attachment_id),
            Some("boxcnOj88GDkmWGm2zsTyCBqoLB".to_string())
        );
    }
    #[tokio::test]
    async fn blank_user_mailbox_id_is_rejected() {
        let server = MockServer::start().await;
        let err = DownloadUrlAutoReplyImageRequest::new(config(&server), "   ")
            .file_keys(vec!["key1".to_string()])
            .execute_with_options(
                RequestOption::builder()
                    .user_access_token("test-user-token")
                    .build(),
            )
            .await
            .expect_err("空白 user_mailbox_id 应在本地拒绝");
        assert!(err.to_string().contains("user_mailbox_id"), "{err}");
    }

    #[tokio::test]
    async fn empty_file_keys_is_rejected() {
        let server = MockServer::start().await;
        let err = DownloadUrlAutoReplyImageRequest::new(config(&server), "me")
            .execute_with_options(
                RequestOption::builder()
                    .user_access_token("test-user-token")
                    .build(),
            )
            .await
            .expect_err("空 file_keys 应在本地拒绝");
        assert!(err.to_string().contains("file_keys"), "{err}");
    }

    #[tokio::test]
    async fn over_20_file_keys_is_rejected() {
        let server = MockServer::start().await;
        let keys = (0..21).map(|index| format!("key{index}")).collect();
        let err = DownloadUrlAutoReplyImageRequest::new(config(&server), "me")
            .file_keys(keys)
            .execute_with_options(
                RequestOption::builder()
                    .user_access_token("test-user-token")
                    .build(),
            )
            .await
            .expect_err("超过 20 个 file_keys 应在本地拒绝");
        assert!(err.to_string().contains("file_keys"), "{err}");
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
        let _result = DownloadUrlAutoReplyImageRequest::new(config, "me")
            .file_keys(vec!["file_key".into()])
            .execute()
            .await;
        let _ = _result;
    }
}
