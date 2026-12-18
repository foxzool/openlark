//! 批量获取部门信息
//!
//! 文档: <https://open.feishu.cn/document/directory-v1/department/mget>
//! docPath: <https://open.feishu.cn/document/directory-v1/department/mget>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    req_option::RequestOption,
    validate_required, validate_required_list,
};
use serde::{Deserialize, Serialize};

/// 批量获取部门信息 Builder
#[derive(Debug, Clone)]
pub struct DepartmentMgetRequestBuilder {
    config: Config,
    /// 部门 ID 列表
    department_ids: Vec<String>,
    /// 需要查询的字段列表
    required_fields: Vec<String>,
    /// 部门 ID 类型（查询参数，可选：department_id/open_department_id）
    department_id_type: Option<String>,
}

impl DepartmentMgetRequestBuilder {
    /// 创建新的 Builder
    pub fn new(config: Config) -> Self {
        Self {
            config,
            department_ids: Vec::new(),
            required_fields: Vec::new(),
            department_id_type: None,
        }
    }

    /// 添加部门 ID
    pub fn department_id(mut self, department_id: impl Into<String>) -> Self {
        self.department_ids.push(department_id.into());
        self
    }

    /// 添加多个部门 ID
    pub fn department_ids(
        mut self,
        department_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.department_ids
            .extend(department_ids.into_iter().map(Into::into));
        self
    }

    /// 添加需要查询的字段（如 "name"）
    pub fn required_field(mut self, field: impl Into<String>) -> Self {
        self.required_fields.push(field.into());
        self
    }

    /// 设置需要查询的字段列表
    pub fn required_fields(mut self, fields: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.required_fields = fields.into_iter().map(Into::into).collect();
        self
    }

    /// 设置部门 ID 类型（查询参数）
    pub fn department_id_type(mut self, department_id_type: impl Into<String>) -> Self {
        self.department_id_type = Some(department_id_type.into());
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<DepartmentMgetResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用选项执行请求
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<DepartmentMgetResponse> {
        validate_required_list!(
            self.department_ids,
            100,
            "department_ids 不能为空且不能超过 100 个"
        );
        validate_required!(self.required_fields, "required_fields 不能为空");

        let url = "/open-apis/directory/v1/departments/mget";

        let body = DepartmentMgetBody {
            department_ids: self.department_ids,
            required_fields: self.required_fields,
        };

        let req: ApiRequest<DepartmentMgetResponse> = ApiRequest::post(url)
            .body(serde_json::to_value(&body)?)
            .query_opt("department_id_type", self.department_id_type);
        Transport::request_typed(req, &self.config, Some(option), "批量获取部门信息").await
    }
}

/// 批量获取部门信息请求体
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DepartmentMgetBody {
    /// 部门 ID 列表，与 department_id_type 类型保持一致（1~100 个）
    pub department_ids: Vec<String>,
    /// 需要查询的字段列表，如 ["name"]（不传则不会返回任何字段）
    pub required_fields: Vec<String>,
}

/// 部门信息
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DepartmentInfo {
    /// 部门 ID
    #[serde(rename = "department_id")]
    department_id: String,
    /// 部门名称
    #[serde(rename = "name")]
    name: String,
    /// 父部门 ID
    #[serde(rename = "parent_id", skip_serializing_if = "Option::is_none")]
    parent_id: Option<String>,
    /// 部门负责人 ID
    #[serde(rename = "leader_user_id", skip_serializing_if = "Option::is_none")]
    leader_user_id: Option<String>,
    /// 排序序号
    #[serde(rename = "order", skip_serializing_if = "Option::is_none")]
    order: Option<u32>,
}

/// 批量获取部门信息响应
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DepartmentMgetResponse {
    /// 部门信息列表
    #[serde(rename = "items")]
    pub items: Vec<DepartmentInfo>,
}

impl ApiResponseTrait for DepartmentMgetResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 旧名兼容别名（将在 v1.0 移除）
#[deprecated(note = "renamed to DepartmentMgetRequestBuilder, will be removed in v1.0 (#271)")]
pub type DepartmentMgetBuilder = DepartmentMgetRequestBuilder;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::MockServer;
    use wiremock::matchers::{body_json, method, path};
    use wiremock::{Mock, ResponseTemplate};

    /// 端到端：POST 官方 department_ids + required_fields 请求体 → 强类型 DepartmentMgetResponse。
    #[tokio::test]
    async fn test_mget_department_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/directory/v1/departments/mget"))
            .and(body_json(json!({
                "department_ids": ["dept_001"],
                "required_fields": ["name"]
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "items": [
                        {
                            "department_id": "dept_001",
                            "name": "Engineering",
                            "parent_id": "dept_000",
                            "leader_user_id": "u_001",
                            "order": 1
                        }
                    ]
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

        let resp = DepartmentMgetRequestBuilder::new(config)
            .department_id("dept_001")
            .required_field("name")
            .execute()
            .await
            .expect("批量获取部门信息应成功");
        assert_eq!(resp.items.len(), 1);
        assert_eq!(resp.items[0].department_id, "dept_001");
        assert_eq!(resp.items[0].name, "Engineering");

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(
            received[0].url.path(),
            "/open-apis/directory/v1/departments/mget"
        );
        assert_eq!(received[0].method, "POST");
    }
}

#[cfg(test)]
mod offline_thirty_ninth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_department_mget() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/directory/v1/departments/mget"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "items": [] }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        DepartmentMgetRequestBuilder::new(config.clone())
            .department_ids(["dept_001"])
            .required_fields(["name"])
            .department_id_type("department_id")
            .execute()
            .await
            .expect("mget");
        DepartmentMgetRequestBuilder::new(config)
            .department_ids(["dept_001"])
            .required_fields(["name"])
            .department_id_type("open_department_id")
            .execute_with_options(RequestOption::default())
            .await
            .expect("options");
    }

    #[tokio::test]
    async fn unit63_over_limit_list_is_rejected() {
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .build();
        let err = DepartmentMgetRequestBuilder::new(config)
            .department_ids((0..101).map(|i| format!("d{i}")))
            .required_fields(["name"])
            .execute()
            .await
            .expect_err("over limit");
        assert!(err.to_string().contains("department_ids"), "{err}");
    }
}
