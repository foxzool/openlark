//! 查询用户组列表
//!
//! docPath: <https://open.feishu.cn/document/server-docs/contact-v3/group/simplelist>

use openlark_core::{SDKResult, api::ApiRequest, config::Config, http::Transport};

use crate::{
    contact::contact::v3::group::models::SimpleListGroupsResponse,
    endpoints::CONTACT_V3_GROUP_SIMPLELIST,
};

/// 查询用户组列表请求
///
/// 用于分页查询租户下的所有用户组信息。
///
/// # 字段说明
///
/// - `config`: 配置信息
/// - `page_size`: 分页大小（可选，默认 50，最大 100）
/// - `page_token`: 分页标记（可选）
/// - `group_type`: 用户组类型（可选，默认 1）
///
/// # 示例
///
/// ```rust,ignore
/// let request = SimpleListGroupsRequest::new(config)
///     .page_size(50)
///     .group_type(1);
/// ```
pub struct SimpleListGroupsRequest {
    /// 配置信息。
    config: Config,
    /// 分页大小。
    page_size: Option<i32>,
    /// 分页标记。
    page_token: Option<String>,
    /// 用户组类型。
    r#type: Option<i32>,
}

impl SimpleListGroupsRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            page_size: None,
            page_token: None,
            r#type: None,
        }
    }

    /// 分页大小（查询参数，可选，默认 50，最大 100）
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 分页标记（查询参数，可选）
    pub fn page_token(mut self, page_token: impl Into<String>) -> Self {
        self.page_token = Some(page_token.into());
        self
    }

    /// 用户组类型（查询参数，可选，默认 1）
    pub fn group_type(mut self, group_type: i32) -> Self {
        self.r#type = Some(group_type);
        self
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/server-docs/contact-v3/group/simplelist>
    pub async fn execute(self) -> SDKResult<SimpleListGroupsResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<SimpleListGroupsResponse> {
        let mut req: ApiRequest<SimpleListGroupsResponse> =
            ApiRequest::get(CONTACT_V3_GROUP_SIMPLELIST);

        if let Some(page_size) = self.page_size {
            req = req.query("page_size", page_size.to_string());
        }
        if let Some(page_token) = self.page_token {
            req = req.query("page_token", page_token);
        }
        if let Some(group_type) = self.r#type {
            req = req.query("type", group_type.to_string());
        }
        Transport::request_typed(req, &self.config, Some(option), "查询用户组列表").await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_list_groups_request_builder() {
        let config = Config::default();
        let request = SimpleListGroupsRequest::new(config).page_size(50);
        assert_eq!(request.page_size, Some(50));
    }

    #[test]
    fn test_simple_list_groups_request_with_page_token() {
        let config = Config::default();
        let request = SimpleListGroupsRequest::new(config).page_token("token123");
        assert_eq!(request.page_token, Some("token123".to_string()));
    }

    #[test]
    fn test_simple_list_groups_request_with_group_type() {
        let config = Config::default();
        let request = SimpleListGroupsRequest::new(config).group_type(1);
        assert_eq!(request.r#type, Some(1));
    }

    #[test]
    fn test_simple_list_groups_request_default_values() {
        let config = Config::default();
        let request = SimpleListGroupsRequest::new(config);
        assert_eq!(request.page_size, None);
        assert_eq!(request.page_token, None);
        assert_eq!(request.r#type, None);
    }

    #[test]
    fn test_simple_list_groups_request_with_all_options() {
        let config = Config::default();
        let request = SimpleListGroupsRequest::new(config)
            .page_size(100)
            .page_token("next_token")
            .group_type(2);
        assert_eq!(request.page_size, Some(100));
        assert_eq!(request.page_token, Some("next_token".to_string()));
        assert_eq!(request.r#type, Some(2));
    }
}

#[cfg(test)]
mod offline_thirty_third_unit {
    use super::*;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_group_simplelist() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path_regex(r"^/open-apis/contact/v3/group/simplelist"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "grouplist": [] }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        SimpleListGroupsRequest::new(config.clone())
            .page_size(20)
            .page_token("tok")
            .group_type(1)
            .execute()
            .await
            .expect("list");
        SimpleListGroupsRequest::new(config)
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
