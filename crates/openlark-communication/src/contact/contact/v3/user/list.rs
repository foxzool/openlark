//! 获取用户列表
//!
//! docPath: <https://open.feishu.cn/document/uAjLw4CM/ukTMukTMukTM/reference/contact-v3/user/list>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
};
use serde::{Deserialize, Serialize};

use crate::{
    contact::contact::v3::user::models::{DepartmentIdType, User, UserIdType},
    endpoints::CONTACT_V3_USERS,
};

/// 获取用户列表响应 data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListUsersResponse {
    /// 是否还有更多数据。
    #[serde(default)]
    pub has_more: bool,
    /// 分页标记。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
    /// 用户列表。
    #[serde(default)]
    pub items: Vec<User>,
}

impl ApiResponseTrait for ListUsersResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 获取用户列表请求
///
/// 用于分页获取通讯录中的用户列表。
///
/// # 字段说明
///
/// - `config`: 配置信息
/// - `user_id_type`: 用户 ID 类型（可选）
/// - `department_id_type`: 部门 ID 类型（可选）
/// - `department_id`: 部门 ID（可选）
/// - `page_token`: 分页标记（可选）
/// - `page_size`: 分页大小（可选）
///
/// # 示例
///
/// ```rust,ignore
/// let request = ListUsersRequest::new(config)
///     .department_id("dept_xxx")
///     .page_size(50)
///     .user_id_type(UserIdType::OpenId);
/// ```
pub struct ListUsersRequest {
    /// 配置信息。
    config: Config,
    /// 用户 ID 类型。
    user_id_type: Option<UserIdType>,
    /// 部门 ID 类型。
    department_id_type: Option<DepartmentIdType>,
    /// 部门 ID。
    department_id: Option<String>,
    /// 分页标记。
    page_token: Option<String>,
    /// 分页大小。
    page_size: Option<i32>,
}

impl ListUsersRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            user_id_type: None,
            department_id_type: None,
            department_id: None,
            page_token: None,
            page_size: None,
        }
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

    /// 部门 ID（查询参数，可选）
    pub fn department_id(mut self, department_id: impl Into<String>) -> Self {
        self.department_id = Some(department_id.into());
        self
    }

    /// 分页标记（查询参数，可选）
    pub fn page_token(mut self, page_token: impl Into<String>) -> Self {
        self.page_token = Some(page_token.into());
        self
    }

    /// 分页大小（查询参数，可选）
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/uAjLw4CM/ukTMukTMukTM/reference/contact-v3/user/list>
    pub async fn execute(self) -> SDKResult<ListUsersResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<ListUsersResponse> {
        let mut req: ApiRequest<ListUsersResponse> = ApiRequest::get(CONTACT_V3_USERS);

        if let Some(user_id_type) = self.user_id_type {
            req = req.query("user_id_type", user_id_type.as_str());
        }
        if let Some(department_id_type) = self.department_id_type {
            req = req.query("department_id_type", department_id_type.as_str());
        }
        if let Some(department_id) = self.department_id {
            req = req.query("department_id", department_id);
        }
        if let Some(page_token) = self.page_token {
            req = req.query("page_token", page_token);
        }
        if let Some(page_size) = self.page_size {
            req = req.query("page_size", page_size.to_string());
        }
        Transport::request_typed(req, &self.config, Some(option), "获取用户列表").await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_list_users_request_builder() {
        let config = Config::default();
        let request = ListUsersRequest::new(config);
        assert_eq!(request.user_id_type, None);
        assert_eq!(request.department_id_type, None);
    }

    #[test]
    fn test_list_users_request_with_user_id_type() {
        let config = Config::default();
        let request = ListUsersRequest::new(config).user_id_type(UserIdType::OpenId);
        assert_eq!(request.user_id_type, Some(UserIdType::OpenId));
    }

    #[test]
    fn test_list_users_request_with_department_id() {
        let config = Config::default();
        let request = ListUsersRequest::new(config).department_id("dept_xxx");
        assert_eq!(request.department_id, Some("dept_xxx".to_string()));
    }

    #[test]
    fn test_list_users_request_with_page_size() {
        let config = Config::default();
        let request = ListUsersRequest::new(config).page_size(50);
        assert_eq!(request.page_size, Some(50));
    }

    #[test]
    fn test_list_users_request_with_page_token() {
        let config = Config::default();
        let request = ListUsersRequest::new(config).page_token("token123");
        assert_eq!(request.page_token, Some("token123".to_string()));
    }

    #[test]
    fn test_list_users_request_with_all_options() {
        let config = Config::default();
        let request = ListUsersRequest::new(config)
            .user_id_type(UserIdType::UnionId)
            .department_id_type(DepartmentIdType::OpenDepartmentId)
            .department_id("dept_456")
            .page_size(100)
            .page_token("token789");
        assert_eq!(request.user_id_type, Some(UserIdType::UnionId));
        assert_eq!(
            request.department_id_type,
            Some(DepartmentIdType::OpenDepartmentId)
        );
        assert_eq!(request.department_id, Some("dept_456".to_string()));
        assert_eq!(request.page_size, Some(100));
        assert_eq!(request.page_token, Some("token789".to_string()));
    }
}

#[cfg(test)]
mod offline_twenty_seventh_unit {
    use super::*;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_user_list() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path_regex(r"^/open-apis/contact/v3/users"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "has_more": false, "items": [] }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        ListUsersRequest::new(config.clone())
            .user_id_type(UserIdType::OpenId)
            .department_id_type(DepartmentIdType::OpenDepartmentId)
            .department_id("od1")
            .page_token("tok")
            .page_size(10)
            .execute()
            .await
            .expect("list");
        ListUsersRequest::new(config)
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
