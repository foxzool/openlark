//! 查看指定审批定义（v4）
//!
//! docPath: <https://open.feishu.cn/document/server-docs/approval-v4/approval/get>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
};
use serde::Deserialize;
use std::sync::Arc;

/// 审批定义详情（v4）
#[derive(Debug, Clone, Deserialize)]
pub struct GetApprovalResponseV4 {
    /// 审批定义 Code
    pub approval_code: String,
    /// 审批定义名称
    pub name: String,
}

/// 查看指定审批定义请求（v4）
#[derive(Debug, Clone)]
pub struct GetApprovalRequestV4 {
    config: Arc<Config>,
    approval_code: String,
}

impl GetApprovalRequestV4 {
    /// 创建请求实例。
    pub fn new(config: Arc<Config>, approval_code: impl Into<String>) -> Self {
        Self {
            config,
            approval_code: approval_code.into(),
        }
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<GetApprovalResponseV4> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<GetApprovalResponseV4> {
        let api_endpoint =
            crate::common::api_endpoints::ApprovalApiV4::ApprovalGet(self.approval_code.clone());
        let request = ApiRequest::<GetApprovalResponseV4>::get(api_endpoint.to_url());

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "响应数据为空",
        )
        .await
    }
}

impl ApiResponseTrait for GetApprovalResponseV4 {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {

    #[test]
    fn test_approval_get_v4_url() {
        let endpoint =
            crate::common::api_endpoints::ApprovalApiV4::ApprovalGet("approval_123".to_string());
        assert_eq!(
            endpoint.to_url(),
            "/open-apis/approval/v4/approvals/approval_123"
        );
    }
}

#[cfg(test)]
mod offline_twenty_sixth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_approval_get() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/approval/v4/approvals/ap1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "approval_code": "ap1", "name": "请假" }
            })))
            .mount(&server)
            .await;
        let config = Arc::new(
            Config::builder()
                .app_id("ci")
                .app_secret("ci")
                .base_url(server.uri())
                .enable_token_cache(false)
                .build(),
        );
        let resp = GetApprovalRequestV4::new(config.clone(), "ap1")
            .execute()
            .await
            .expect("get");
        assert_eq!(resp.approval_code, "ap1");
        GetApprovalRequestV4::new(config, "ap1")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
