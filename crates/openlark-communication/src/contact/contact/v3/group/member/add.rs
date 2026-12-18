//! 添加用户组成员
//!
//! docPath: <https://open.feishu.cn/document/server-docs/contact-v3/group-member/add>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, validate_required,
};
use serde::{Deserialize, Serialize};

use crate::{
    common::api_utils::serialize_params, common::models::EmptyData,
    contact::contact::v3::user::models::UserIdType, endpoints::CONTACT_V3_GROUP,
};

/// 添加用户组成员请求体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddGroupMemberBody {
    /// 用户组成员类型（目前仅支持 user）。
    pub member_type: String,
    /// 用户 ID 类型。
    pub member_id_type: String,
    /// 用户 ID。
    pub member_id: String,
}

/// 添加用户组成员请求
///
/// 用于向指定用户组添加单个成员。
///
/// # 字段说明
///
/// - `config`: 配置信息
/// - `group_id`: 用户组 ID，必填
///
/// # 请求参数
///
/// - `member_id_type`: 成员 ID 类型
/// - `member_id`: 成员 ID
///
/// # 示例
///
/// ```rust,ignore
/// let request = AddGroupMemberRequest::new(config)
///     .group_id("group_xxx")
///     .execute(UserIdType::OpenId, "user_xxx").await?;
/// ```
pub struct AddGroupMemberRequest {
    config: Config,
    group_id: String,
}

impl AddGroupMemberRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            group_id: String::new(),
        }
    }

    /// 用户组 ID（路径参数）
    pub fn group_id(mut self, group_id: impl Into<String>) -> Self {
        self.group_id = group_id.into();
        self
    }

    /// 执行请求
    ///
    /// 说明：该接口目前仅支持 `member_type=user`。
    ///
    /// docPath: <https://open.feishu.cn/document/server-docs/contact-v3/group-member/add>
    pub async fn execute(
        self,
        member_id_type: UserIdType,
        member_id: impl Into<String>,
    ) -> SDKResult<EmptyData> {
        self.execute_with_options(
            member_id_type,
            member_id,
            openlark_core::req_option::RequestOption::default(),
        )
        .await
    }

    /// 使用指定请求选项执行请求。
    /// 使用指定请求选项执行请求。
    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        member_id_type: UserIdType,
        member_id: impl Into<String>,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<EmptyData> {
        // === 必填字段验证 ===
        validate_required!(self.group_id, "group_id 不能为空");
        let member_id = member_id.into();
        validate_required!(member_id, "member_id 不能为空");

        // url: POST:/open-apis/contact/v3/group/:group_id/member/add
        let body = AddGroupMemberBody {
            member_type: "user".to_string(),
            member_id_type: member_id_type.as_str().to_string(),
            member_id,
        };
        let req: ApiRequest<EmptyData> =
            ApiRequest::post(format!("{}/{}/member/add", CONTACT_V3_GROUP, self.group_id))
                .body(serialize_params(&body, "添加用户组成员")?);

        Transport::request_typed(req, &self.config, Some(option), "添加用户组成员").await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_add_group_member_request_builder() {
        let config = Config::default();
        let request = AddGroupMemberRequest::new(config).group_id("group_xxx");
        assert_eq!(request.group_id, "group_xxx");
    }

    #[test]
    fn test_add_group_member_request_default_values() {
        let config = Config::default();
        let request = AddGroupMemberRequest::new(config);
        assert_eq!(request.group_id, "");
    }

    #[test]
    fn test_add_group_member_body_structure() {
        let body = AddGroupMemberBody {
            member_type: "user".to_string(),
            member_id_type: "open_id".to_string(),
            member_id: "user_123".to_string(),
        };
        assert_eq!(body.member_type, "user");
        assert_eq!(body.member_id, "user_123");
    }

    #[test]
    fn test_add_group_member_request_with_multiple_ids() {
        let config = Config::default();
        let request1 = AddGroupMemberRequest::new(config.clone()).group_id("group_111");
        let request2 = AddGroupMemberRequest::new(config).group_id("group_222");
        assert_eq!(request1.group_id, "group_111");
        assert_eq!(request2.group_id, "group_222");
    }
}

#[cfg(test)]
mod offline_twenty_second_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_group_member_add_execute_and_validation() {
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .build();
        assert!(
            AddGroupMemberRequest::new(config.clone())
                .execute(UserIdType::OpenId, "user_1")
                .await
                .is_err()
        );
        assert!(
            AddGroupMemberRequest::new(config)
                .group_id("g1")
                .execute(UserIdType::UnionId, "")
                .await
                .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/contact/v3/group/g1/member/add"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        AddGroupMemberRequest::new(config.clone())
            .group_id("g1")
            .execute(UserIdType::OpenId, "user_1")
            .await
            .expect("add");
        AddGroupMemberRequest::new(config)
            .group_id("g1")
            .execute_with_options(
                UserIdType::UserId,
                "user_1",
                openlark_core::req_option::RequestOption::default(),
            )
            .await
            .expect("add options");
    }
}
