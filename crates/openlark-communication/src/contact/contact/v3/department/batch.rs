//! 批量获取部门信息
//!
//! docPath: <https://open.feishu.cn/document/contact-v3/department/batch>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, validate_required_list,
};

use crate::{
    contact::contact::v3::{
        department::models::BatchGetDepartmentsResponse,
        user::models::{DepartmentIdType, UserIdType},
    },
    endpoints::CONTACT_V3_DEPARTMENTS_BATCH,
};

/// 批量获取部门信息请求
///
/// 用于通过部门 ID 批量获取部门详细信息。
///
/// # 字段说明
///
/// - `config`: 配置信息
/// - `department_ids`: 部门 ID 列表，必填（1-50 个）
/// - `department_id_type`: 部门 ID 类型（可选）
/// - `user_id_type`: 用户 ID 类型（可选）
///
/// # 示例
///
/// ```rust,ignore
/// let request = BatchGetDepartmentsRequest::new(config)
///     .push_department_id("dept_1")
///     .push_department_id("dept_2")
///     .department_id_type(DepartmentIdType::OpenDepartmentId);
/// ```
pub struct BatchGetDepartmentsRequest {
    config: Config,
    department_ids: Vec<String>,
    department_id_type: Option<DepartmentIdType>,
    user_id_type: Option<UserIdType>,
}

impl BatchGetDepartmentsRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            department_ids: Vec::new(),
            department_id_type: None,
            user_id_type: None,
        }
    }

    /// 追加一个部门 ID（查询参数 department_ids，可多次传递，1-50 个）
    pub fn push_department_id(mut self, department_id: impl Into<String>) -> Self {
        self.department_ids.push(department_id.into());
        self
    }

    /// 部门 ID 类型（查询参数，可选）
    pub fn department_id_type(mut self, department_id_type: DepartmentIdType) -> Self {
        self.department_id_type = Some(department_id_type);
        self
    }

    /// 用户 ID 类型（查询参数，可选）
    pub fn user_id_type(mut self, user_id_type: UserIdType) -> Self {
        self.user_id_type = Some(user_id_type);
        self
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/contact-v3/department/batch>
    pub async fn execute(self) -> SDKResult<BatchGetDepartmentsResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<BatchGetDepartmentsResponse> {
        // === 必填字段验证 ===
        validate_required_list!(self.department_ids, 50, "department_ids 不能为空");

        // url: GET:/open-apis/contact/v3/departments/batch
        let mut req: ApiRequest<BatchGetDepartmentsResponse> =
            ApiRequest::get(CONTACT_V3_DEPARTMENTS_BATCH);

        for department_id in self.department_ids {
            req = req.query("department_ids", department_id);
        }
        if let Some(department_id_type) = self.department_id_type {
            req = req.query("department_id_type", department_id_type.as_str());
        }
        if let Some(user_id_type) = self.user_id_type {
            req = req.query("user_id_type", user_id_type.as_str());
        }

        Transport::request_typed(req, &self.config, Some(option), "批量获取部门信息").await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_batch_get_departments_request_builder() {
        let config = Config::default();
        let request = BatchGetDepartmentsRequest::new(config)
            .push_department_id("dept_1")
            .push_department_id("dept_2");
        assert_eq!(request.department_ids.len(), 2);
    }

    #[test]
    fn test_batch_get_departments_request_with_department_id_type() {
        let config = Config::default();
        let request = BatchGetDepartmentsRequest::new(config)
            .push_department_id("dept_1")
            .department_id_type(DepartmentIdType::DepartmentId);
        assert_eq!(
            request.department_id_type,
            Some(DepartmentIdType::DepartmentId)
        );
    }

    #[test]
    fn test_batch_get_departments_request_with_user_id_type() {
        let config = Config::default();
        let request = BatchGetDepartmentsRequest::new(config)
            .push_department_id("dept_1")
            .user_id_type(UserIdType::OpenId);
        assert_eq!(request.user_id_type, Some(UserIdType::OpenId));
    }

    #[test]
    fn test_batch_get_departments_request_default_values() {
        let config = Config::default();
        let request = BatchGetDepartmentsRequest::new(config);
        assert_eq!(request.department_ids.len(), 0);
        assert_eq!(request.department_id_type, None);
        assert_eq!(request.user_id_type, None);
    }

    #[test]
    fn test_batch_get_departments_request_with_all_options() {
        let config = Config::default();
        let request = BatchGetDepartmentsRequest::new(config)
            .push_department_id("dept_1")
            .push_department_id("dept_2")
            .department_id_type(DepartmentIdType::OpenDepartmentId)
            .user_id_type(UserIdType::UnionId);
        assert_eq!(request.department_ids.len(), 2);
        assert_eq!(
            request.department_id_type,
            Some(DepartmentIdType::OpenDepartmentId)
        );
        assert_eq!(request.user_id_type, Some(UserIdType::UnionId));
    }
}

#[cfg(test)]
mod offline_fiftieth_unit {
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
    async fn unit50_default_execute_with_id_types() {
        let server = MockServer::start().await;
        mock_any(&server).await;
        let _ = BatchGetDepartmentsRequest::new(cfg(server.uri()))
            .push_department_id("dept_50")
            .department_id_type(DepartmentIdType::OpenDepartmentId)
            .user_id_type(UserIdType::OpenId)
            .execute()
            .await;
    }
}

#[cfg(test)]
mod unit83_department_batch_without_optional_query {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit83_department_batch_without_optional_query() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/contact/v3/departments/batch"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": { "items": [{ "name": "批量部门", "department_id": "dept083" }] }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let resp = BatchGetDepartmentsRequest::new(config)
            .push_department_id("dept083")
            .execute()
            .await
            .expect("department batch without optional query");
        assert_eq!(resp.items[0].name.as_deref(), Some("批量部门"));
        assert_eq!(resp.items[0].department_id.as_deref(), Some("dept083"));
        let received = server.received_requests().await.unwrap_or_default();
        let query = received[0].url.query().unwrap_or("");
        assert!(query.contains("department_ids=dept083"), "{query}");
        assert!(!query.contains("department_id_type="), "{query}");
        assert!(!query.contains("user_id_type="), "{query}");
    }
}
