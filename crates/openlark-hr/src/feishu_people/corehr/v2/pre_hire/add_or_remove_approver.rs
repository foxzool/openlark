//! 加签/减签审批人。
//!
//! `POST /open-apis/corehr/v2/pre_hires/:pre_hire_id/add_or_remove_approver`，只接受 tenant access token。
//!
//! docPath: <https://open.feishu.cn/document/uAjLw4CM/ukTMukTMukTM/corehr-v2/pre_hire/add_or_remove_approver>

use crate::common::api_endpoints::FeishuPeopleApiV2;
use openlark_core::api::{ApiRequest, ApiResponseTrait, ResponseFormat};
use openlark_core::config::Config;
use openlark_core::constants::AccessTokenType;
use openlark_core::http::Transport;
use openlark_core::req_option::RequestOption;
use openlark_core::{SDKResult, validate_allow_empty_list, validate_required};
use serde::{Deserialize, Serialize};

/// 加签/减签审批人请求。
#[derive(Debug, Clone)]
pub struct AddOrRemoveApproverRequest {
    config: Config,
    pre_hire_id: Option<String>,
    approve_type: Option<String>,
    task_id: Option<String>,
    add_approver_reasons: Option<Vec<String>>,
    approver_employment_ids: Option<Vec<String>>,
    note: Option<String>,
}

/// 加签/减签审批人请求体。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AddOrRemoveApproverRequestBody {
    /// 类型标识：`add_approver` 表示加签，`remove_approver` 表示减签。
    pub approve_type: String,
    /// 入职任务 ID。
    pub task_id: String,
    /// 加签原因；加签时必填，最多 10 项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub add_approver_reasons: Option<Vec<String>>,
    /// 加签/减签审批人的雇佣 ID，最多 10 项。
    pub approver_employment_ids: Vec<String>,
    /// 备注，最长 500 字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// 加签/减签审批人响应数据。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct AddOrRemoveApproverResponse {
    /// 是否成功加签/减签。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub success: Option<bool>,
}

impl ApiResponseTrait for AddOrRemoveApproverResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl AddOrRemoveApproverRequest {
    /// 创建请求。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            pre_hire_id: None,
            approve_type: None,
            task_id: None,
            add_approver_reasons: None,
            approver_employment_ids: None,
            note: None,
        }
    }

    /// 待入职 ID。
    pub fn pre_hire_id(mut self, pre_hire_id: impl Into<String>) -> Self {
        self.pre_hire_id = Some(pre_hire_id.into());
        self
    }

    /// 类型标识：`add_approver` 或 `remove_approver`。
    pub fn approve_type(mut self, approve_type: impl Into<String>) -> Self {
        self.approve_type = Some(approve_type.into());
        self
    }

    /// 入职任务 ID。
    pub fn task_id(mut self, task_id: impl Into<String>) -> Self {
        self.task_id = Some(task_id.into());
        self
    }

    /// 加签原因。
    pub fn add_approver_reasons(mut self, add_approver_reasons: Vec<String>) -> Self {
        self.add_approver_reasons = Some(add_approver_reasons);
        self
    }

    /// 审批人的雇佣 ID 列表。
    pub fn approver_employment_ids(mut self, approver_employment_ids: Vec<String>) -> Self {
        self.approver_employment_ids = Some(approver_employment_ids);
        self
    }

    /// 备注。
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<AddOrRemoveApproverResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<AddOrRemoveApproverResponse> {
        let pre_hire_id = self.pre_hire_id.unwrap_or_default();
        let approve_type = self.approve_type.unwrap_or_default();
        let task_id = self.task_id.unwrap_or_default();
        validate_required!(pre_hire_id, "pre_hire_id 不能为空");
        validate_required!(approve_type, "approve_type 不能为空");
        validate_required!(task_id, "task_id 不能为空");
        let approver_employment_ids = self.approver_employment_ids.ok_or_else(|| {
            openlark_core::error::CoreError::validation_msg(
                "approver_employment_ids 必须提供（显式空数组合法）",
            )
        })?;
        validate_allow_empty_list!(
            approver_employment_ids,
            10,
            "approver_employment_ids 不能超过 10 项"
        );
        if let Some(reasons) = &self.add_approver_reasons {
            validate_allow_empty_list!(reasons, 10, "add_approver_reasons 不能超过 10 项");
        }
        if approve_type == "add_approver" && self.add_approver_reasons.is_none() {
            return Err(openlark_core::error::CoreError::validation_msg(
                "add_approver_reasons 在加签时必须提供",
            ));
        }
        let body = AddOrRemoveApproverRequestBody {
            approve_type,
            task_id,
            add_approver_reasons: self.add_approver_reasons,
            approver_employment_ids,
            note: self.note,
        };
        let request = ApiRequest::<AddOrRemoveApproverResponse>::post(
            FeishuPeopleApiV2::PreHireAddOrRemoveApprover(pre_hire_id).to_url(),
        )
        .with_supported_access_token_types(vec![AccessTokenType::Tenant])
        .body(serde_json::to_value(&body)?);
        Transport::request_typed(request, &self.config, Some(option), "加签/减签审批人").await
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

    #[test]
    fn endpoint_contains_pre_hire_id() {
        assert_eq!(
            FeishuPeopleApiV2::PreHireAddOrRemoveApprover("ph1".to_string()).to_url(),
            "/open-apis/corehr/v2/pre_hires/ph1/add_or_remove_approver"
        );
    }

    #[tokio::test]
    async fn add_approver_posts_body() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/corehr/v2/pre_hires/ph1/add_or_remove_approver",
            ))
            .and(header("Authorization", "Bearer test-tenant-token"))
            .and(body_json(json!({
                "approve_type": "add_approver",
                "task_id": "1",
                "add_approver_reasons": ["部门调整需额外审批"],
                "approver_employment_ids": ["7249657093666866732"],
                "note": "需行政准备新人工"
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {"success": true}
            })))
            .expect(1)
            .mount(&server)
            .await;

        let response = AddOrRemoveApproverRequest::new(config(&server))
            .pre_hire_id("ph1")
            .approve_type("add_approver")
            .task_id("1")
            .add_approver_reasons(vec!["部门调整需额外审批".to_string()])
            .approver_employment_ids(vec!["7249657093666866732".to_string()])
            .note("需行政准备新人工")
            .execute_with_options(
                RequestOption::builder()
                    .tenant_access_token("test-tenant-token")
                    .build(),
            )
            .await
            .expect("请求应成功");
        assert_eq!(response.success, Some(true));
    }
    #[tokio::test]
    async fn empty_required_lists_are_allowed_and_serialized() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/corehr/v2/pre_hires/ph1/add_or_remove_approver",
            ))
            .and(header("Authorization", "Bearer test-tenant-token"))
            .and(body_json(json!({
                "approve_type": "add_approver",
                "task_id": "1",
                "add_approver_reasons": [],
                "approver_employment_ids": []
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {"success": true}
            })))
            .expect(1)
            .mount(&server)
            .await;

        let response = AddOrRemoveApproverRequest::new(config(&server))
            .pre_hire_id("ph1")
            .approve_type("add_approver")
            .task_id("1")
            .add_approver_reasons(vec![])
            .approver_employment_ids(vec![])
            .execute_with_options(
                RequestOption::builder()
                    .tenant_access_token("test-tenant-token")
                    .build(),
            )
            .await
            .expect("官方长度下限为 0，空数组应合法");
        assert_eq!(response.success, Some(true));
    }

    #[tokio::test]
    async fn missing_add_approver_reasons_is_rejected_when_adding() {
        let server = MockServer::start().await;
        let err = AddOrRemoveApproverRequest::new(config(&server))
            .pre_hire_id("ph1")
            .approve_type("add_approver")
            .task_id("1")
            .approver_employment_ids(vec![])
            .execute_with_options(
                RequestOption::builder()
                    .tenant_access_token("test-tenant-token")
                    .build(),
            )
            .await
            .expect_err("加签时 missing add_approver_reasons 应拒绝");
        assert!(err.to_string().contains("add_approver_reasons"), "{err}");
    }

    #[tokio::test]
    async fn missing_add_approver_reasons_is_allowed_when_removing() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/corehr/v2/pre_hires/ph1/add_or_remove_approver",
            ))
            .and(header("Authorization", "Bearer test-tenant-token"))
            .and(body_json(json!({
                "approve_type": "remove_approver",
                "task_id": "1",
                "approver_employment_ids": []
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {"success": true}
            })))
            .expect(1)
            .mount(&server)
            .await;

        let response = AddOrRemoveApproverRequest::new(config(&server))
            .pre_hire_id("ph1")
            .approve_type("remove_approver")
            .task_id("1")
            .approver_employment_ids(vec![])
            .execute_with_options(
                RequestOption::builder()
                    .tenant_access_token("test-tenant-token")
                    .build(),
            )
            .await
            .expect("减签时 add_approver_reasons 可省略");
        assert_eq!(response.success, Some(true));
    }

    #[tokio::test]
    async fn list_length_over_10_is_rejected() {
        let server = MockServer::start().await;
        let err = AddOrRemoveApproverRequest::new(config(&server))
            .pre_hire_id("ph1")
            .approve_type("add_approver")
            .task_id("1")
            .add_approver_reasons(vec!["reason".to_string(); 11])
            .approver_employment_ids(vec![])
            .execute_with_options(
                RequestOption::builder()
                    .tenant_access_token("test-tenant-token")
                    .build(),
            )
            .await
            .expect_err("add_approver_reasons 超过 10 项应拒绝");
        assert!(err.to_string().contains("10"), "{err}");

        let err = AddOrRemoveApproverRequest::new(config(&server))
            .pre_hire_id("ph1")
            .approve_type("add_approver")
            .task_id("1")
            .add_approver_reasons(vec![])
            .approver_employment_ids(vec!["employment".to_string(); 11])
            .execute_with_options(
                RequestOption::builder()
                    .tenant_access_token("test-tenant-token")
                    .build(),
            )
            .await
            .expect_err("approver_employment_ids 超过 10 项应拒绝");
        assert!(err.to_string().contains("10"), "{err}");
    }
    #[tokio::test]
    async fn missing_approver_employment_ids_is_rejected() {
        let server = MockServer::start().await;
        let err = AddOrRemoveApproverRequest::new(config(&server))
            .pre_hire_id("ph1")
            .approve_type("add_approver")
            .task_id("1")
            .add_approver_reasons(vec![])
            .execute_with_options(
                RequestOption::builder()
                    .tenant_access_token("test-tenant-token")
                    .build(),
            )
            .await
            .expect_err("必填字段 approver_employment_ids 完全未提供应在本地拒绝");
        assert!(err.to_string().contains("approver_employment_ids"), "{err}");
    }

    #[tokio::test]
    async fn unit60_default_execute_posts_body() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/corehr/v2/pre_hires/ph1/add_or_remove_approver",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {"success": true}
            })))
            .mount(&server)
            .await;
        let response = AddOrRemoveApproverRequest::new(config(&server))
            .pre_hire_id("ph1")
            .approve_type("remove_approver")
            .task_id("1")
            .approver_employment_ids(vec!["7249657093666866732".to_string()])
            .execute()
            .await
            .expect("default execute");
        assert_eq!(response.success, Some(true));
    }
}
