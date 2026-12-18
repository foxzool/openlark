//! 获取部门直属用户列表
//!
//! docPath: <https://open.feishu.cn/document/server-docs/contact-v3/user/find_by_department>

use openlark_core::{SDKResult, api::ApiRequest, config::Config, error, http::Transport};

use crate::{
    contact::contact::v3::user::list::ListUsersResponse,
    contact::contact::v3::user::models::{DepartmentIdType, UserIdType},
    endpoints::CONTACT_V3_USERS_FIND_BY_DEPARTMENT,
};

/// 获取部门直属用户列表请求
///
/// 用于获取指定部门的直属用户列表。
///
/// # 字段说明
///
/// - `config`: 配置信息
/// - `department_id`: 部门 ID，必填
/// - `user_id_type`: 用户 ID 类型（可选）
/// - `department_id_type`: 部门 ID 类型（可选）
/// - `page_size`: 分页大小（可选，默认 10，最大 50）
/// - `page_token`: 分页标记（可选）
///
/// # 示例
///
/// ```rust,ignore
/// let request = FindUsersByDepartmentRequest::new(config)
///     .department_id("dept_xxx")
///     .page_size(20)
///     .user_id_type(UserIdType::OpenId);
/// ```
pub struct FindUsersByDepartmentRequest {
    config: Config,
    department_id: Option<String>,
    user_id_type: Option<UserIdType>,
    department_id_type: Option<DepartmentIdType>,
    page_size: Option<i32>,
    page_token: Option<String>,
}

impl FindUsersByDepartmentRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            department_id: None,
            user_id_type: None,
            department_id_type: None,
            page_size: None,
            page_token: None,
        }
    }

    /// 部门 ID（查询参数，必填）
    pub fn department_id(mut self, department_id: impl Into<String>) -> Self {
        self.department_id = Some(department_id.into());
        self
    }

    /// 用户 ID 类型（查询参数，可选）
    pub fn user_id_type(mut self, user_id_type: UserIdType) -> Self {
        self.user_id_type = Some(user_id_type);
        self
    }

    /// 部门 ID 类型（查询参数，可选）
    pub fn department_id_type(mut self, department_id_type: DepartmentIdType) -> Self {
        self.department_id_type = Some(department_id_type);
        self
    }

    /// 分页大小（查询参数，可选，默认 10，最大 50）
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 分页标记（查询参数，可选）
    pub fn page_token(mut self, page_token: impl Into<String>) -> Self {
        self.page_token = Some(page_token.into());
        self
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/server-docs/contact-v3/user/find_by_department>
    pub async fn execute(self) -> SDKResult<ListUsersResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<ListUsersResponse> {
        // === 必填字段验证 ===
        let department_id = self.department_id.ok_or_else(|| {
            error::validation_error(
                "department_id 不能为空".to_string(),
                "department_id 为必填查询参数".to_string(),
            )
        })?;

        // url: GET:/open-apis/contact/v3/users/find_by_department
        let mut req: ApiRequest<ListUsersResponse> =
            ApiRequest::get(CONTACT_V3_USERS_FIND_BY_DEPARTMENT)
                .query("department_id", department_id);

        if let Some(user_id_type) = self.user_id_type {
            req = req.query("user_id_type", user_id_type.as_str());
        }
        if let Some(department_id_type) = self.department_id_type {
            req = req.query("department_id_type", department_id_type.as_str());
        }
        if let Some(page_size) = self.page_size {
            req = req.query("page_size", page_size.to_string());
        }
        if let Some(page_token) = self.page_token {
            req = req.query("page_token", page_token);
        }
        Transport::request_typed(req, &self.config, Some(option), "获取部门直属用户列表").await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_find_users_by_department_request_builder() {
        let config = Config::default();
        let request = FindUsersByDepartmentRequest::new(config).department_id("dept_xxx");
        assert_eq!(request.department_id, Some("dept_xxx".to_string()));
    }

    #[test]
    fn test_find_users_by_department_request_with_user_id_type() {
        let config = Config::default();
        let request = FindUsersByDepartmentRequest::new(config)
            .department_id("dept_xxx")
            .user_id_type(UserIdType::OpenId);
        assert_eq!(request.user_id_type, Some(UserIdType::OpenId));
    }

    #[test]
    fn test_find_users_by_department_request_with_page_size() {
        let config = Config::default();
        let request = FindUsersByDepartmentRequest::new(config)
            .department_id("dept_xxx")
            .page_size(20);
        assert_eq!(request.page_size, Some(20));
    }

    #[test]
    fn test_find_users_by_department_request_with_page_token() {
        let config = Config::default();
        let request = FindUsersByDepartmentRequest::new(config)
            .department_id("dept_xxx")
            .page_token("token123");
        assert_eq!(request.page_token, Some("token123".to_string()));
    }

    #[test]
    fn test_find_users_by_department_request_default_values() {
        let config = Config::default();
        let request = FindUsersByDepartmentRequest::new(config);
        assert_eq!(request.department_id, None);
        assert_eq!(request.user_id_type, None);
        assert_eq!(request.page_size, None);
    }

    #[test]
    fn test_find_users_by_department_request_with_all_options() {
        let config = Config::default();
        let request = FindUsersByDepartmentRequest::new(config)
            .department_id("dept_456")
            .user_id_type(UserIdType::UnionId)
            .department_id_type(DepartmentIdType::OpenDepartmentId)
            .page_size(50)
            .page_token("token789");
        assert_eq!(request.department_id, Some("dept_456".to_string()));
        assert_eq!(request.user_id_type, Some(UserIdType::UnionId));
        assert_eq!(
            request.department_id_type,
            Some(DepartmentIdType::OpenDepartmentId)
        );
        assert_eq!(request.page_size, Some(50));
        assert_eq!(request.page_token, Some("token789".to_string()));
    }
}

#[cfg(test)]
mod offline_twenty_first_unit {
    use super::*;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_find_users_by_department_execute_and_validation() {
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .build();
        assert!(
            FindUsersByDepartmentRequest::new(config)
                .execute()
                .await
                .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path_regex(
                r"^/open-apis/contact/v3/users/find_by_department",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "items": [], "has_more": false }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        FindUsersByDepartmentRequest::new(config.clone())
            .department_id("dept")
            .user_id_type(UserIdType::OpenId)
            .department_id_type(DepartmentIdType::DepartmentId)
            .page_size(10)
            .page_token("tok")
            .execute()
            .await
            .expect("find");
        FindUsersByDepartmentRequest::new(config)
            .department_id("dept")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("find options");
    }
}
