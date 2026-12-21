//! 查询用户组成员列表
//!
//! docPath: <https://open.feishu.cn/document/server-docs/contact-v3/group-member/simplelist>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, validate_required,
};

use crate::{
    contact::contact::v3::group::member::models::SimpleListGroupMembersResponse,
    endpoints::CONTACT_V3_GROUP,
};

/// 查询用户组成员列表请求
///
/// 用于分页查询指定用户组的成员列表。
///
/// # 字段说明
///
/// - `config`: 配置信息
/// - `group_id`: 用户组 ID，必填
/// - `page_size`: 分页大小（可选，默认 50，最大 100）
/// - `page_token`: 分页标记（可选）
/// - `member_id_type`: 成员 ID 类型（可选）
/// - `member_type`: 成员类型（可选）
///
/// # 示例
///
/// ```rust,ignore
/// let request = SimpleListGroupMembersRequest::new(config)
///     .group_id("group_xxx")
///     .page_size(50);
/// ```
pub struct SimpleListGroupMembersRequest {
    /// 配置信息。
    config: Config,
    /// 用户组 ID。
    group_id: String,
    /// 分页大小。
    page_size: Option<i32>,
    /// 分页标记。
    page_token: Option<String>,
    /// 成员 ID 类型。
    member_id_type: Option<String>,
    /// 成员类型。
    member_type: Option<String>,
}

impl SimpleListGroupMembersRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            group_id: String::new(),
            page_size: None,
            page_token: None,
            member_id_type: None,
            member_type: None,
        }
    }

    /// 用户组 ID（路径参数）
    pub fn group_id(mut self, group_id: impl Into<String>) -> Self {
        self.group_id = group_id.into();
        self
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

    /// 成员 ID 类型（查询参数，可选）
    pub fn member_id_type(mut self, member_id_type: impl Into<String>) -> Self {
        self.member_id_type = Some(member_id_type.into());
        self
    }

    /// 成员类型（查询参数，可选）
    pub fn member_type(mut self, member_type: impl Into<String>) -> Self {
        self.member_type = Some(member_type.into());
        self
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/server-docs/contact-v3/group-member/simplelist>
    pub async fn execute(self) -> SDKResult<SimpleListGroupMembersResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    /// 使用指定请求选项执行请求。
    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<SimpleListGroupMembersResponse> {
        // === 必填字段验证 ===
        validate_required!(self.group_id, "group_id 不能为空");

        // url: GET:/open-apis/contact/v3/group/:group_id/member/simplelist
        let mut req: ApiRequest<SimpleListGroupMembersResponse> = ApiRequest::get(format!(
            "{}/{}/member/simplelist",
            CONTACT_V3_GROUP, self.group_id
        ));

        if let Some(page_size) = self.page_size {
            req = req.query("page_size", page_size.to_string());
        }
        if let Some(page_token) = self.page_token {
            req = req.query("page_token", page_token);
        }
        if let Some(member_id_type) = self.member_id_type {
            req = req.query("member_id_type", member_id_type);
        }
        if let Some(member_type) = self.member_type {
            req = req.query("member_type", member_type);
        }
        Transport::request_typed(req, &self.config, Some(option), "查询用户组成员列表").await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_list_group_members_request_builder() {
        let config = Config::default();
        let request = SimpleListGroupMembersRequest::new(config).group_id("group_xxx");
        assert_eq!(request.group_id, "group_xxx");
    }

    #[test]
    fn test_simple_list_group_members_request_with_page_size() {
        let config = Config::default();
        let request = SimpleListGroupMembersRequest::new(config)
            .group_id("group_xxx")
            .page_size(50);
        assert_eq!(request.page_size, Some(50));
    }

    #[test]
    fn test_simple_list_group_members_request_with_all_options() {
        let config = Config::default();
        let request = SimpleListGroupMembersRequest::new(config)
            .group_id("group_123")
            .page_size(100)
            .page_token("token789")
            .member_id_type("open_id")
            .member_type("user");
        assert_eq!(request.group_id, "group_123");
        assert_eq!(request.page_size, Some(100));
        assert_eq!(request.page_token, Some("token789".to_string()));
        assert_eq!(request.member_id_type, Some("open_id".to_string()));
        assert_eq!(request.member_type, Some("user".to_string()));
    }

    #[test]
    fn test_simple_list_group_members_request_default_values() {
        let config = Config::default();
        let request = SimpleListGroupMembersRequest::new(config);
        assert_eq!(request.group_id, "");
        assert_eq!(request.page_size, None);
        assert_eq!(request.member_id_type, None);
    }

    #[test]
    fn test_simple_list_group_members_request_with_member_type() {
        let config = Config::default();
        let request = SimpleListGroupMembersRequest::new(config)
            .group_id("group_xxx")
            .member_type("user");
        assert_eq!(request.member_type, Some("user".to_string()));
    }
}

#[cfg(test)]
mod offline_twenty_fifth_unit {
    use super::*;
    use openlark_core::api::ApiResponseTrait;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_group_member_simplelist() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(
            SimpleListGroupMembersRequest::new(config)
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path_regex(
                r"^/open-apis/contact/v3/group/g1/member/simplelist",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "memberlist": [], "has_more": false }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        SimpleListGroupMembersRequest::new(config.clone())
            .group_id("g1")
            .page_size(10)
            .page_token("tok")
            .member_id_type("open_id")
            .member_type("user")
            .execute()
            .await
            .expect("list");
        SimpleListGroupMembersRequest::new(config)
            .group_id("g1")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("list options");
        assert_eq!(
            SimpleListGroupMembersResponse::data_format(),
            openlark_core::api::ResponseFormat::Data
        );
    }
}
