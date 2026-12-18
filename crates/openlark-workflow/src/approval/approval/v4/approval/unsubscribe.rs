//! 取消订阅审批事件（v4）
//!
//! docPath: <https://open.feishu.cn/document/server-docs/approval-v4/event/event-interface/unsubscribe>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
};
use serde::Deserialize;
use std::sync::Arc;

/// 取消订阅审批事件响应（v4）
#[derive(Debug, Clone, Deserialize)]
pub struct UnsubscribeApprovalResponseV4 {
    /// 是否成功
    pub success: bool,
}

/// 取消订阅审批事件请求（v4）
#[derive(Debug, Clone)]
pub struct UnsubscribeApprovalRequestV4 {
    config: Arc<Config>,
    approval_code: String,
}

impl UnsubscribeApprovalRequestV4 {
    /// 创建请求实例。
    pub fn new(config: Arc<Config>, approval_code: impl Into<String>) -> Self {
        Self {
            config,
            approval_code: approval_code.into(),
        }
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<UnsubscribeApprovalResponseV4> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<UnsubscribeApprovalResponseV4> {
        let api_endpoint = crate::common::api_endpoints::ApprovalApiV4::ApprovalUnsubscribe(
            self.approval_code.clone(),
        );
        let request = ApiRequest::<UnsubscribeApprovalResponseV4>::post(api_endpoint.to_url());

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "响应数据为空",
        )
        .await
    }
}

impl ApiResponseTrait for UnsubscribeApprovalResponseV4 {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {

    #[test]
    fn test_approval_unsubscribe_v4_url() {
        let endpoint = crate::common::api_endpoints::ApprovalApiV4::ApprovalUnsubscribe(
            "approval_123".to_string(),
        );
        assert_eq!(
            endpoint.to_url(),
            "/open-apis/approval/v4/approvals/approval_123/unsubscribe"
        );
    }
}

#[cfg(test)]
mod offline_twenty_fourth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_approval_unsubscribe_execute() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/approval/v4/approvals/approval_123/unsubscribe",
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
        UnsubscribeApprovalRequestV4::new(config.clone(), "approval_123")
            .execute()
            .await
            .expect("unsubscribe");
        UnsubscribeApprovalRequestV4::new(config, "approval_123")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("unsubscribe options");
        assert_eq!(
            UnsubscribeApprovalResponseV4::data_format(),
            ResponseFormat::Data
        );
    }
}
