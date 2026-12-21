//! 获取部门列表
//!
//! 文档: <https://open.feishu.cn/document/directory-v1/department/filter>
//! docPath: <https://open.feishu.cn/document/directory-v1/department/filter>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    req_option::RequestOption,
    validate_required,
};
use serde::{Deserialize, Serialize};

/// 获取部门列表 Builder
#[derive(Debug, Clone)]
pub struct DepartmentFilterRequestBuilder {
    config: Config,
    /// 查询条件
    filter: MultiFilterCondition,
    /// 需要查询的字段列表
    required_fields: Vec<String>,
    /// 分页信息
    page_request: PageCondition,
    /// 用户 ID 类型（查询参数，可选：open_id/union_id/employee_id）
    employee_id_type: Option<String>,
    /// 部门 ID 类型（查询参数，可选：department_id/open_department_id）
    department_id_type: Option<String>,
}

impl DepartmentFilterRequestBuilder {
    /// 创建新的 Builder
    pub fn new(config: Config) -> Self {
        Self {
            config,
            filter: MultiFilterCondition::default(),
            required_fields: Vec::new(),
            page_request: PageCondition::default(),
            employee_id_type: None,
            department_id_type: None,
        }
    }

    /// 添加比较表达式（多个表达式之间的关系为「且」）。
    ///
    /// `field` 仅支持 `parent_department_id`；`operator` 可选 `eq`/`in`；
    /// `value` 为转义后的 JSON 字符串（如 `"\"0\""`）。
    pub fn condition(
        mut self,
        field: impl Into<String>,
        operator: impl Into<String>,
        value: impl Into<String>,
    ) -> Self {
        self.filter.conditions.push(FilterCondition {
            field: field.into(),
            operator: operator.into(),
            value: value.into(),
        });
        self
    }

    /// 设置比较表达式列表
    pub fn conditions(mut self, conditions: Vec<FilterCondition>) -> Self {
        self.filter.conditions = conditions;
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

    /// 设置本次请求条数（最大 100 条，默认 20）
    pub fn page_size(mut self, page_size: u32) -> Self {
        self.page_request.page_size = Some(page_size);
        self
    }

    /// 设置分页标记（第一次传空或不传，后续传上一次返回的 page_token）
    pub fn page_token(mut self, page_token: impl Into<String>) -> Self {
        self.page_request.page_token = Some(page_token.into());
        self
    }

    /// 设置用户 ID 类型（查询参数）
    pub fn employee_id_type(mut self, employee_id_type: impl Into<String>) -> Self {
        self.employee_id_type = Some(employee_id_type.into());
        self
    }

    /// 设置部门 ID 类型（查询参数）
    pub fn department_id_type(mut self, department_id_type: impl Into<String>) -> Self {
        self.department_id_type = Some(department_id_type.into());
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<DepartmentFilterResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用选项执行请求
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<DepartmentFilterResponse> {
        validate_required!(self.filter.conditions, "filter.conditions 不能为空");
        validate_required!(self.required_fields, "required_fields 不能为空");

        let url = "/open-apis/directory/v1/departments/filter";

        let body = DepartmentFilterBody {
            filter: self.filter,
            required_fields: self.required_fields,
            page_request: self.page_request,
        };

        let req: ApiRequest<DepartmentFilterResponse> = ApiRequest::post(url)
            .body(serde_json::to_value(&body)?)
            .query_opt("employee_id_type", self.employee_id_type)
            .query_opt("department_id_type", self.department_id_type);
        Transport::request_typed(req, &self.config, Some(option), "获取部门列表").await
    }
}

/// 获取部门列表请求体
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DepartmentFilterBody {
    /// 查询条件
    pub filter: MultiFilterCondition,
    /// 需要查询的字段列表，如 ["name"]（不传则不会返回任何字段）
    pub required_fields: Vec<String>,
    /// 分页信息
    pub page_request: PageCondition,
}

/// 查询条件（官方 multi_filter_condition）
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct MultiFilterCondition {
    /// 比较表达式列表（0~10 个），多个表达式之间的关系为「且」
    pub conditions: Vec<FilterCondition>,
}

/// 比较表达式（官方 filter_condition）
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FilterCondition {
    /// 筛选条件的左值，部门仅支持 `parent_department_id`
    pub field: String,
    /// 比较操作符，可选 `eq`（等于）/ `in`（属于任一）
    pub operator: String,
    /// 筛选条件的右值，为转义后的 JSON 字符串（如 `"\"0\""`）
    pub value: String,
}

/// 分页参数（官方 page_condition）
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct PageCondition {
    /// 本次请求条数，最大 100 条，默认 20
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u32>,
    /// 分页标记，顺序分页查询，第一次传空或不传
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
}

/// 部门简要信息
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DepartmentBrief {
    /// 部门 ID
    #[serde(rename = "department_id")]
    department_id: String,
    /// 部门名称
    #[serde(rename = "name")]
    name: String,
    /// 父部门 ID
    #[serde(rename = "parent_id", skip_serializing_if = "Option::is_none")]
    parent_id: Option<String>,
}

/// 获取部门列表响应
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DepartmentFilterResponse {
    /// 部门列表
    #[serde(rename = "items")]
    pub items: Vec<DepartmentBrief>,
    /// 是否有更多
    #[serde(rename = "has_more")]
    pub has_more: bool,
    /// 页码
    #[serde(rename = "page")]
    pub page: u32,
    /// 每页数量
    #[serde(rename = "page_size")]
    pub page_size: u32,
}

impl ApiResponseTrait for DepartmentFilterResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 旧名兼容别名（将在 v1.0 移除）
#[deprecated(note = "renamed to DepartmentFilterRequestBuilder, will be removed in v1.0 (#271)")]
pub type DepartmentFilterBuilder = DepartmentFilterRequestBuilder;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::MockServer;
    use wiremock::matchers::{body_json, method, path};
    use wiremock::{Mock, ResponseTemplate};

    /// 端到端：POST 官方 filter + required_fields + page_request 请求体 → 强类型 DepartmentFilterResponse。
    #[tokio::test]
    async fn test_filter_department_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/directory/v1/departments/filter"))
            .and(body_json(json!({
                "filter": {
                    "conditions": [
                        {
                            "field": "parent_department_id",
                            "operator": "eq",
                            "value": "\"0\""
                        }
                    ]
                },
                "required_fields": ["name"],
                "page_request": {
                    "page_size": 20
                }
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "items": [
                        {
                            "department_id": "dept_001",
                            "name": "Engineering",
                            "parent_id": "dept_000"
                        }
                    ],
                    "has_more": false,
                    "page": 1,
                    "page_size": 20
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

        let resp = DepartmentFilterRequestBuilder::new(config)
            .condition("parent_department_id", "eq", "\"0\"")
            .required_field("name")
            .page_size(20)
            .execute()
            .await
            .expect("获取部门列表应成功");
        assert_eq!(resp.items.len(), 1);
        assert_eq!(resp.items[0].department_id, "dept_001");
        assert!(!resp.has_more);
        assert_eq!(resp.page, 1);
        assert_eq!(resp.page_size, 20);

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(
            received[0].url.path(),
            "/open-apis/directory/v1/departments/filter"
        );
        assert_eq!(received[0].method, "POST");
    }

    /// 必填校验：conditions 为空时不发请求。
    #[tokio::test]
    async fn test_filter_department_validates_required_fields() {
        let server = MockServer::start().await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();

        let result = DepartmentFilterRequestBuilder::new(config)
            .required_field("name")
            .execute()
            .await;
        assert!(result.is_err());
        assert!(
            server
                .received_requests()
                .await
                .unwrap_or_default()
                .is_empty()
        );
    }
}

#[cfg(test)]
mod offline_thirty_fifth_unit {
    use super::*;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_department_filter() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path_regex(r"^/open-apis/directory/v1/departments/filter"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": { "items": [], "has_more": false, "page": 1, "page_size": 20 }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        DepartmentFilterRequestBuilder::new(config)
            .conditions(vec![FilterCondition {
                field: "parent_department_id".to_string(),
                operator: "eq".to_string(),
                value: "\"0\"".to_string(),
            }])
            .required_fields(["name"])
            .page_token("tok")
            .employee_id_type("open_id")
            .department_id_type("department_id")
            .execute_with_options(RequestOption::default())
            .await
            .expect("filter");
    }
}
