//! 预览推送通知
//!
//! 预览推送通知内容。
//!
//! docPath: <https://open.feishu.cn/document/server-docs/helpdesk-v1/notification/preview>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::common::api_endpoints::HelpdeskApiV1;

/// 预览推送通知响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreviewNotificationResponse {
    /// 响应数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<PreviewNotificationResult>,
}

impl openlark_core::api::ApiResponseTrait for PreviewNotificationResponse {}

/// 预览推送通知结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreviewNotificationResult {
    /// 预览内容
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
}

/// 预览推送通知请求
#[derive(Debug, Clone)]
pub struct PreviewNotificationRequest {
    config: Arc<Config>,
    notification_id: String,
}

impl PreviewNotificationRequest {
    /// 创建新的预览推送通知请求
    pub fn new(config: Arc<Config>, notification_id: String) -> Self {
        Self {
            config,
            notification_id,
        }
    }

    /// 执行预览推送通知请求
    pub async fn execute(self) -> SDKResult<PreviewNotificationResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 执行预览推送通知请求（支持自定义选项）
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<PreviewNotificationResponse> {
        let req: ApiRequest<PreviewNotificationResponse> = ApiRequest::post(
            HelpdeskApiV1::NotificationPreview(self.notification_id.clone()).to_url(),
        );

        Transport::request_typed(req, &self.config, Some(option), "预览推送通知").await
    }
}

/// 预览推送通知请求构建器
#[derive(Debug, Clone)]
pub struct PreviewNotificationRequestBuilder {
    config: Arc<Config>,
    notification_id: String,
}

impl PreviewNotificationRequestBuilder {
    /// 创建新的构建器
    pub fn new(config: Arc<Config>, notification_id: String) -> Self {
        Self {
            config,
            notification_id,
        }
    }

    /// 执行请求
    pub async fn execute(&self) -> SDKResult<PreviewNotificationResponse> {
        let request =
            PreviewNotificationRequest::new(self.config.clone(), self.notification_id.clone());
        request.execute().await
    }

    /// 执行请求（支持自定义选项）
    pub async fn execute_with_options(
        &self,
        option: RequestOption,
    ) -> SDKResult<PreviewNotificationResponse> {
        let request =
            PreviewNotificationRequest::new(self.config.clone(), self.notification_id.clone());
        request.execute_with_options(option).await
    }
}

/// 执行预览推送通知
pub async fn preview_notification(
    config: &Config,
    notification_id: String,
) -> SDKResult<PreviewNotificationResponse> {
    preview_notification_with_options(config, notification_id, RequestOption::default()).await
}

/// 执行预览推送通知（支持自定义选项）
pub async fn preview_notification_with_options(
    config: &Config,
    notification_id: String,
    option: RequestOption,
) -> SDKResult<PreviewNotificationResponse> {
    let req: ApiRequest<PreviewNotificationResponse> =
        ApiRequest::post(HelpdeskApiV1::NotificationPreview(notification_id).to_url());

    Transport::request_typed(req, config, Some(option), "预览推送通知").await
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_builder_creation() {
        let config = Config::builder()
            .app_id("test_app_id")
            .app_secret("test_app_secret")
            .build();
        let builder =
            PreviewNotificationRequestBuilder::new(Arc::new(config), "notif_123".to_string());

        assert_eq!(builder.notification_id, "notif_123");
    }

    /// 端到端：POST .../notifications/{id}/preview → 强类型响应解析（双层 data 信封）。
    #[tokio::test]
    async fn test_preview_returns_data_on_success() {
        use serde_json::json;
        use wiremock::MockServer;
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/helpdesk/v1/notifications/ntf_001/preview"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": { "data": { "content": "预览推送内容" } }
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

        let resp = PreviewNotificationRequest::new(config, "ntf_001".to_string())
            .execute()
            .await
            .expect("预览推送通知应成功");
        assert!(resp.data.is_some());

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(
            received[0].url.path(),
            "/open-apis/helpdesk/v1/notifications/ntf_001/preview"
        );
    }
}

#[cfg(test)]
mod offline_twenty_sixth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn config(base: String) -> Arc<Config> {
        Arc::new(
            Config::builder()
                .app_id("ci")
                .app_secret("ci")
                .base_url(base)
                .enable_token_cache(false)
                .build(),
        )
    }

    #[tokio::test]
    async fn offline_notification_preview() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/helpdesk/v1/notifications/n1/preview"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "data": { "success": true, "content": "ok" } }
            })))
            .mount(&server)
            .await;
        let cfg = config(server.uri());
        PreviewNotificationRequest::new(cfg.clone(), "n1".to_string())
            .execute_with_options(RequestOption::default())
            .await
            .expect("request options");
        PreviewNotificationRequestBuilder::new(cfg.clone(), "n1".to_string())
            .execute()
            .await
            .expect("builder");
        PreviewNotificationRequestBuilder::new(cfg.clone(), "n1".to_string())
            .execute_with_options(RequestOption::default())
            .await
            .expect("builder options");
        preview_notification(cfg.as_ref(), "n1".to_string())
            .await
            .expect("helper");
        preview_notification_with_options(cfg.as_ref(), "n1".to_string(), RequestOption::default())
            .await
            .expect("helper options");
    }
}
