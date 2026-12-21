//! 删除部门
//!
//! docPath: <https://open.feishu.cn/document/server-docs/contact-v3/department/delete>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, validate_required,
};

use crate::{
    common::models::EmptyData, contact::contact::v3::user::models::DepartmentIdType,
    endpoints::CONTACT_V3_DEPARTMENTS,
};

/// 删除部门请求
///
/// 用于删除通讯录中的部门。
///
/// # 字段说明
///
/// - `config`: 配置信息
/// - `department_id`: 部门 ID，必填
/// - `department_id_type`: 部门 ID 类型（可选）
///
/// # 示例
///
/// ```rust,ignore
/// let request = DeleteDepartmentRequest::new(config)
///     .department_id("dept_xxx")
///     .department_id_type(DepartmentIdType::OpenDepartmentId);
/// ```
pub struct DeleteDepartmentRequest {
    config: Config,
    department_id: String,
    department_id_type: Option<DepartmentIdType>,
}

impl DeleteDepartmentRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            department_id: String::new(),
            department_id_type: None,
        }
    }

    /// 部门 ID（路径参数）
    pub fn department_id(mut self, department_id: impl Into<String>) -> Self {
        self.department_id = department_id.into();
        self
    }

    /// 部门 ID 类型（查询参数，可选）
    pub fn department_id_type(mut self, department_id_type: DepartmentIdType) -> Self {
        self.department_id_type = Some(department_id_type);
        self
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/server-docs/contact-v3/department/delete>
    pub async fn execute(self) -> SDKResult<EmptyData> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<EmptyData> {
        // === 必填字段验证 ===
        validate_required!(self.department_id, "department_id 不能为空");

        // url: DELETE:/open-apis/contact/v3/departments/:department_id
        let mut req: ApiRequest<EmptyData> =
            ApiRequest::delete(format!("{}/{}", CONTACT_V3_DEPARTMENTS, self.department_id));

        if let Some(department_id_type) = self.department_id_type {
            req = req.query("department_id_type", department_id_type.as_str());
        }
        Transport::request_typed(req, &self.config, Some(option), "删除部门").await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_delete_department_request_builder() {
        let config = Config::default();
        let request = DeleteDepartmentRequest::new(config).department_id("dept_xxx");
        assert_eq!(request.department_id, "dept_xxx");
    }

    #[test]
    fn test_delete_department_request_with_department_id_type() {
        let config = Config::default();
        let request = DeleteDepartmentRequest::new(config)
            .department_id("dept_xxx")
            .department_id_type(DepartmentIdType::OpenDepartmentId);
        assert_eq!(
            request.department_id_type,
            Some(DepartmentIdType::OpenDepartmentId)
        );
    }

    #[test]
    fn test_delete_department_request_default_values() {
        let config = Config::default();
        let request = DeleteDepartmentRequest::new(config);
        assert_eq!(request.department_id, "");
        assert_eq!(request.department_id_type, None);
    }

    #[test]
    fn test_delete_department_request_with_all_options() {
        let config = Config::default();
        let request = DeleteDepartmentRequest::new(config)
            .department_id("dept_123")
            .department_id_type(DepartmentIdType::DepartmentId);
        assert_eq!(request.department_id, "dept_123");
        assert_eq!(
            request.department_id_type,
            Some(DepartmentIdType::DepartmentId)
        );
    }
}

#[cfg(test)]
mod offline_thirty_ninth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_department_delete() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(
            DeleteDepartmentRequest::new(config)
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path("/open-apis/contact/v3/departments/dept1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        DeleteDepartmentRequest::new(config.clone())
            .department_id("dept1")
            .department_id_type(DepartmentIdType::DepartmentId)
            .execute()
            .await
            .expect("delete");
        DeleteDepartmentRequest::new(config)
            .department_id("dept1")
            .department_id_type(DepartmentIdType::OpenDepartmentId)
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}

#[cfg(test)]
mod unit84_department_delete_without_id_type {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit84_department_delete_without_id_type() {
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path("/open-apis/contact/v3/departments/dept084"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": {}
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let _decoded = DeleteDepartmentRequest::new(config)
            .department_id("dept084")
            .execute()
            .await
            .expect("department delete without department_id_type");
        let received = server.received_requests().await.unwrap_or_default();
        let query = received[0].url.query().unwrap_or("");
        assert!(!query.contains("department_id_type="), "{query}");
    }
}
