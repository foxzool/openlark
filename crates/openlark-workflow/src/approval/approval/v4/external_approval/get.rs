//! 获取外部审批定义详情（v4）
//!
//! docPath: <https://open.feishu.cn/document/server-docs/approval-v4/external_approval/get>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    validate_required,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// 获取外部审批定义详情响应（v4）
#[derive(Debug, Clone, Deserialize)]
pub struct GetExternalApprovalResponseV4 {
    /// 审批定义 Code
    pub approval_code: String,
    /// 审批名称
    pub name: String,
    /// 审批描述
    #[serde(default)]
    pub description: String,
    /// 表单字段列表
    pub form: Vec<FormField>,
    /// 创建时间（Unix 时间戳）
    pub create_time: i64,
    /// 更新时间（Unix 时间戳）
    #[serde(default)]
    pub update_time: i64,
}

/// 表单字段
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormField {
    /// 字段 ID
    pub id: String,
    /// 字段类型
    #[serde(rename = "type")]
    pub field_type: String,
    /// 字段名称
    pub name: String,
    /// 是否必填
    #[serde(default)]
    pub required: bool,
}

/// 获取外部审批定义详情请求（v4）
#[derive(Debug, Clone)]
pub struct GetExternalApprovalRequestV4 {
    config: Arc<Config>,
    approval_code: String,
}

impl GetExternalApprovalRequestV4 {
    /// 创建请求实例。
    pub fn new(config: Arc<Config>, approval_code: impl Into<String>) -> Self {
        Self {
            config,
            approval_code: approval_code.into(),
        }
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<GetExternalApprovalResponseV4> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<GetExternalApprovalResponseV4> {
        validate_required!(self.approval_code.trim(), "审批定义 Code 不能为空");

        let api_endpoint =
            crate::common::api_endpoints::ApprovalApiV4::ExternalApprovalGet(self.approval_code);
        let request = ApiRequest::<GetExternalApprovalResponseV4>::get(api_endpoint.to_url());

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "响应数据为空",
        )
        .await
    }
}

impl ApiResponseTrait for GetExternalApprovalResponseV4 {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {

    #[test]
    fn test_external_approval_get_v4_url() {
        let endpoint = crate::common::api_endpoints::ApprovalApiV4::ExternalApprovalGet(
            "test_approval_code".to_string(),
        );
        assert_eq!(
            endpoint.to_url(),
            "/open-apis/approval/v4/external_approvals/test_approval_code"
        );
    }
}

#[cfg(test)]
mod offline_twenty_fifth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_external_approval_get() {
        let config = Arc::new(Config::builder().app_id("ci").app_secret("ci").build());
        assert!(
            GetExternalApprovalRequestV4::new(config, "  ")
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/approval/v4/external_approvals/code1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": {
                    "approval_code": "code1",
                    "name": "ext",
                    "form": [],
                    "create_time": 1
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
        GetExternalApprovalRequestV4::new(config.clone(), "code1")
            .execute()
            .await
            .expect("get");
        GetExternalApprovalRequestV4::new(config, "code1")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("get options");
        assert_eq!(
            GetExternalApprovalResponseV4::data_format(),
            ResponseFormat::Data
        );
    }
}
