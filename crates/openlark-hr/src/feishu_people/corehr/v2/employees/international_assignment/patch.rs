//! 更新外派信息
//!
//! docPath: <https://open.feishu.cn/document/server-docs/corehr-v2/employees.international_assignment/patch>

use super::create::EmployeesInternationalAssignmentResp;
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// `PatchRequest` 请求。
#[derive(Debug, Clone)]
pub struct PatchRequest {
    config: Config,
    international_assignment_id: Option<String>,
    request_body: Option<Value>,
}

impl PatchRequest {
    /// 创建新的请求实例。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            international_assignment_id: None,
            request_body: None,
        }
    }

    /// 设置 `international_assignment_id`。
    pub fn international_assignment_id(mut self, international_assignment_id: String) -> Self {
        self.international_assignment_id = Some(international_assignment_id);
        self
    }

    /// 设置 `request_body`。
    pub fn request_body(mut self, request_body: Value) -> Self {
        self.request_body = Some(request_body);
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<PatchResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<PatchResponse> {
        use crate::common::api_endpoints::FeishuPeopleApiV2;

        let international_assignment_id = self.international_assignment_id.unwrap_or_default();
        validate_required!(
            international_assignment_id.trim(),
            "international_assignment_id 不能为空"
        );
        let api_endpoint =
            FeishuPeopleApiV2::EmployeesInternationalAssignmentPatch(international_assignment_id);
        let mut request = ApiRequest::<PatchResponse>::patch(api_endpoint.to_url());

        if let Some(request_body) = self.request_body {
            request = request.body(request_body);
        }

        Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "更新外派信息响应数据为空",
        )
        .await
    }
}

/// `PatchResponse` 响应。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PatchResponse {
    /// 外派信息
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub international_assignment: Option<EmployeesInternationalAssignmentResp>,
}

impl ApiResponseTrait for PatchResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::MockServer;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, ResponseTemplate};

    /// 端到端：PATCH /open-apis/corehr/v2/employees/international_assignments/test001
    #[tokio::test]
    async fn test_patch_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("PATCH"))
            .and(path(
                "/open-apis/corehr/v2/employees/international_assignments/test001",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "international_assignment": {
                        "work_location_id": "7127921432117937708",
                        "service_company": "7127921432117937708",
                        "work_shift": {
                            "enum_name": "phone_type",
                            "display": [ { "lang": "zh-CN", "value": "中文示例" } ]
                        },
                        "weekly_working_hours_v2": 8,
                        "department_id": "7127921432117937708",
                        "compensation_type": {
                            "enum_name": "phone_type",
                            "display": [ { "lang": "zh-CN", "value": "中文示例" } ]
                        },
                        "employment_id": "7127921432117937708",
                        "custom_fields": [
                            { "field_name": "name", "value": "Sandy" }
                        ],
                        "international_assignment_status": {
                            "enum_name": "phone_type",
                            "display": [ { "lang": "zh-CN", "value": "中文示例" } ]
                        },
                        "effective_time": "2024-01-02",
                        "expiration_time": "2024-01-02",
                        "id": "7127921432117937708"
                    }
                }
            })))
            .mount(&server)
            .await;

        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();

        let resp = PatchRequest::new(config)
            .international_assignment_id("test001".to_string())
            .execute()
            .await
            .expect("请求应成功");

        let assignment = resp.international_assignment.expect("应解析外派信息");
        assert_eq!(
            assignment.work_location_id,
            Some("7127921432117937708".to_string())
        );
        assert_eq!(assignment.weekly_working_hours_v2, Some(8.0));
        assert_eq!(assignment.id, Some("7127921432117937708".to_string()));

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
    }
}

#[cfg(test)]
mod offline_fifty_second_reachable {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::method;
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn cfg(base: impl Into<String>) -> Config {
        Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(base)
            .enable_token_cache(false)
            .build()
    }

    async fn mock_any(server: &MockServer) {
        for verb in ["GET", "POST", "PUT", "PATCH", "DELETE"] {
            Mock::given(method(verb))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "code": 0, "msg": "success", "data": {}
                })))
                .mount(server)
                .await;
        }
    }

    #[tokio::test]
    async fn unit52_international_assignment_patch_body() {
        let server = MockServer::start().await;
        mock_any(&server).await;
        let _ = PatchRequest::new(cfg(server.uri()))
            .international_assignment_id("ia52".into())
            .request_body(json!({"note": "n"}))
            .execute()
            .await;
    }

    #[tokio::test]
    async fn unit61_empty_id_is_rejected() {
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .build();
        let err = PatchRequest::new(config)
            .execute()
            .await
            .expect_err("empty id");
        assert!(
            err.to_string().contains("international_assignment_id"),
            "{err}"
        );
    }
}
