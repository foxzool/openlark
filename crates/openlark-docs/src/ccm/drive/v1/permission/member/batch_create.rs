//! 批量增加协作者权限
//!
//! 批量为文件或文件夹添加协作者权限。
//!
//! docPath: <https://open.feishu.cn/document/docs/permission/permission-member/batch_create>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required, validate_required_list,
};
use serde::{Deserialize, Serialize};

use crate::common::{api_endpoints::DriveApi, api_utils::*};

use super::models::PermissionMember;

/// 批量增加协作者权限请求
#[derive(Debug, Clone)]
pub struct BatchCreatePermissionMemberRequest {
    config: Config,
    /// 文件token
    pub token: String,
    /// 云文档类型（query 参数 `type`，需要与 token 匹配）
    pub file_type: String,
    /// 是否发送通知（query 参数 `need_notification`，默认 false）
    pub need_notification: Option<bool>,
    /// 成员权限列表
    pub members: Vec<PermissionMember>,
}

/// 批量增加协作者权限请求体
///
/// 字段与官方文档对齐：`members` 必填（最多 10 个）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchCreatePermissionMemberBody {
    /// 本次要增加权限的协作者列表
    pub members: Vec<PermissionMember>,
}

impl BatchCreatePermissionMemberRequest {
    /// 创建新的批量增加协作者请求。
    /// 创建批量增加协作者权限请求
    ///
    /// # 参数
    /// * `config` - 配置
    /// * `token` - 文件token
    /// * `file_type` - 云文档类型（query 参数 `type`）
    /// * `members` - 成员权限列表
    pub fn new(
        config: Config,
        token: impl Into<String>,
        file_type: impl Into<String>,
        members: Vec<PermissionMember>,
    ) -> Self {
        Self {
            config,
            token: token.into(),
            file_type: file_type.into(),
            need_notification: None,
            members,
        }
    }

    /// 设置是否发送通知（默认 false）
    pub fn need_notification(mut self, need_notification: bool) -> Self {
        self.need_notification = Some(need_notification);
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<BatchCreatePermissionMemberResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<BatchCreatePermissionMemberResponse> {
        // === 必填字段验证 ===
        validate_required!(self.token, "token 不能为空");
        validate_required!(self.file_type, "file_type 不能为空");
        validate_required_list!(self.members, 10, "members 不能为空且单次最多 10 个");

        // === 枚举值验证 ===
        match self.file_type.as_str() {
            "doc" | "sheet" | "file" | "wiki" | "bitable" | "docx" | "folder" | "mindnote"
            | "minutes" | "slides" => {}
            _ => {
                return Err(openlark_core::error::validation_error(
                    "file_type",
                    "file_type 必须为 doc/sheet/file/wiki/bitable/docx/folder/mindnote/minutes/slides",
                ));
            }
        }

        // === 成员列表验证 ===
        for member in &self.members {
            if member.member_type.is_empty() {
                return Err(openlark_core::error::validation_error(
                    "members.member_type",
                    "member_type 不能为空",
                ));
            }
            match member.member_type.as_str() {
                "email" | "openid" | "unionid" | "openchat" | "opendepartmentid" | "userid"
                | "groupid" | "wikispaceid" => {}
                _ => {
                    return Err(openlark_core::error::validation_error(
                        "members.member_type",
                        "member_type 必须为 email/openid/unionid/openchat/opendepartmentid/userid/groupid/wikispaceid",
                    ));
                }
            }
            if member.member_id.is_empty() {
                return Err(openlark_core::error::validation_error(
                    "members.member_id",
                    "member_id 不能为空",
                ));
            }
            if member.perm.is_empty() {
                return Err(openlark_core::error::validation_error(
                    "members.perm",
                    "perm 不能为空",
                ));
            }
            match member.perm.as_str() {
                "view" | "edit" | "full_access" => {}
                _ => {
                    return Err(openlark_core::error::validation_error(
                        "members.perm",
                        "perm 必须为 view/edit/full_access",
                    ));
                }
            }

            // === 业务规则验证 ===
            if self.file_type == "minutes" && member.perm == "full_access" {
                return Err(openlark_core::error::validation_error(
                    "members.perm",
                    "当 file_type=minutes 时，不支持 full_access",
                ));
            }
            if let Some(perm_type) = &member.perm_type {
                match perm_type.as_str() {
                    "container" | "single_page" => {}
                    _ => {
                        return Err(openlark_core::error::validation_error(
                            "members.perm_type",
                            "perm_type 必须为 container/single_page",
                        ));
                    }
                }
            }
            if let Some(member_kind) = &member.r#type {
                match member_kind.as_str() {
                    "user" | "chat" | "department" | "group" | "wiki_space_member"
                    | "wiki_space_viewer" | "wiki_space_editor" => {}
                    _ => {
                        return Err(openlark_core::error::validation_error(
                            "members.type",
                            "type 必须为 user/chat/department/group/wiki_space_member/wiki_space_viewer/wiki_space_editor",
                        ));
                    }
                }
            }
            if member.member_type == "wikispaceid" {
                match member.r#type.as_deref() {
                    Some("wiki_space_member" | "wiki_space_viewer" | "wiki_space_editor") => {}
                    _ => {
                        return Err(openlark_core::error::validation_error(
                            "members.type",
                            "当 member_type=wikispaceid 时，type 必须为 wiki_space_member/wiki_space_viewer/wiki_space_editor",
                        ));
                    }
                }
            }
        }

        let api_endpoint = DriveApi::BatchCreatePermissionMember(self.token.clone());

        let body = BatchCreatePermissionMemberBody {
            members: self.members,
        };

        let mut api_request: ApiRequest<BatchCreatePermissionMemberResponse> =
            api_endpoint.to_request().query("type", &self.file_type);

        if let Some(need_notification) = self.need_notification {
            api_request = api_request.query("need_notification", need_notification.to_string());
        }

        api_request = api_request.body(serialize_params(&body, "批量增加协作者权限")?);

        Transport::request_typed(api_request, &self.config, Some(option), "创建").await
    }
}

/// 批量增加协作者权限响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchCreatePermissionMemberResponse {
    /// 本次新增的协作者列表
    #[serde(default)]
    pub members: Vec<PermissionMember>,
}

impl ApiResponseTrait for BatchCreatePermissionMemberResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openlark_core::testing::prelude::test_runtime;

    #[test]
    fn test_batch_create_permission_member_request_builder() {
        let config = Config::default();
        let member = PermissionMember::new("openid", "ou_123", "view");
        let request =
            BatchCreatePermissionMemberRequest::new(config, "file_token", "docx", vec![member])
                .need_notification(true);

        assert_eq!(request.token, "file_token");
        assert_eq!(request.members.len(), 1);
        assert_eq!(request.need_notification, Some(true));
    }

    #[test]
    fn test_response_trait() {
        assert_eq!(
            BatchCreatePermissionMemberResponse::data_format(),
            ResponseFormat::Data
        );
    }

    #[test]
    fn test_empty_token() {
        let config = Config::default();
        let member = PermissionMember::new("openid", "ou_123", "view");
        let request = BatchCreatePermissionMemberRequest::new(config, "", "docx", vec![member]);
        let rt = test_runtime();
        let result = rt.block_on(request.execute());

        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("token"));
    }

    #[test]
    fn test_empty_file_type() {
        let config = Config::default();
        let member = PermissionMember::new("openid", "ou_123", "view");
        let request =
            BatchCreatePermissionMemberRequest::new(config, "file_token", "", vec![member]);
        let rt = test_runtime();
        let result = rt.block_on(request.execute());

        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("file_type"));
    }

    #[test]
    fn test_empty_members() {
        let config = Config::default();
        let request = BatchCreatePermissionMemberRequest::new(config, "file_token", "docx", vec![]);
        let rt = test_runtime();
        let result = rt.block_on(request.execute());

        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("members"));
    }

    #[test]
    fn test_invalid_member_type() {
        let config = Config::default();
        let mut member = PermissionMember::new("openid", "ou_123", "view");
        member.member_type = "invalid_type".to_string();
        let request =
            BatchCreatePermissionMemberRequest::new(config, "file_token", "docx", vec![member]);
        let rt = test_runtime();
        let result = rt.block_on(request.execute());

        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("member_type"));
    }

    #[test]
    fn test_invalid_perm() {
        let config = Config::default();
        let member = PermissionMember::new("openid", "ou_123", "invalid_perm");
        let request =
            BatchCreatePermissionMemberRequest::new(config, "file_token", "docx", vec![member]);
        let rt = test_runtime();
        let result = rt.block_on(request.execute());

        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("perm"));
    }

    #[test]
    fn test_minutes_with_full_access() {
        let config = Config::default();
        let member = PermissionMember::new("openid", "ou_123", "full_access");
        let request =
            BatchCreatePermissionMemberRequest::new(config, "file_token", "minutes", vec![member]);
        let rt = test_runtime();
        let result = rt.block_on(request.execute());

        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("full_access"));
    }
}

#[cfg(test)]
mod offline_eleventh_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn member() -> PermissionMember {
        let mut member = PermissionMember::new("openid", "ou_123", "view");
        member.perm_type = Some("container".into());
        member.r#type = Some("user".into());
        member
    }

    #[tokio::test]
    async fn offline_batch_create_permission_member_execute_and_validation() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/drive/v1/permissions/file_token/members/batch_create",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "members": [] }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        BatchCreatePermissionMemberRequest::new(
            config.clone(),
            "file_token",
            "docx",
            vec![member()],
        )
        .need_notification(true)
        .execute()
        .await
        .expect("batch create");
        BatchCreatePermissionMemberRequest::new(config, "file_token", "docx", vec![member()])
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("batch options");
        let blank = Config::builder().app_id("a").app_secret("b").build();
        let mut empty_type = member();
        empty_type.member_type.clear();
        let mut empty_id = member();
        empty_id.member_id.clear();
        let mut empty_perm = member();
        empty_perm.perm.clear();
        let mut bad_perm_type = member();
        bad_perm_type.perm_type = Some("bad".into());
        let mut bad_kind = member();
        bad_kind.r#type = Some("bad".into());
        let mut wiki = PermissionMember::new("wikispaceid", "wiki", "view");
        wiki.r#type = Some("user".into());
        for request in [
            BatchCreatePermissionMemberRequest::new(blank.clone(), "tok", "bad", vec![member()]),
            BatchCreatePermissionMemberRequest::new(blank.clone(), "tok", "docx", vec![empty_type]),
            BatchCreatePermissionMemberRequest::new(blank.clone(), "tok", "docx", vec![empty_id]),
            BatchCreatePermissionMemberRequest::new(blank.clone(), "tok", "docx", vec![empty_perm]),
            BatchCreatePermissionMemberRequest::new(
                blank.clone(),
                "tok",
                "docx",
                vec![bad_perm_type],
            ),
            BatchCreatePermissionMemberRequest::new(blank.clone(), "tok", "docx", vec![bad_kind]),
            BatchCreatePermissionMemberRequest::new(blank, "tok", "wiki", vec![wiki]),
        ] {
            assert!(request.execute().await.is_err());
        }
    }
}

#[cfg(test)]
mod offline_sixty_fourth_unit {
    use super::*;
    use wiremock::matchers::any;
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit64_wikispace_member_kind_is_accepted() {
        let server = MockServer::start().await;
        Mock::given(any())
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
        let mut member = PermissionMember::new("wikispaceid", "wiki", "view");
        member.r#type = Some("wiki_space_member".into());
        BatchCreatePermissionMemberRequest::new(config, "file_token", "wiki", vec![member])
            .execute()
            .await
            .expect("wiki batch");
    }
}

#[cfg(test)]
mod unit85_member_batch_create_without_type {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit85_member_batch_create_without_type() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/drive/v1/permissions/tok085/members/batch_create",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "members": [{
                        "member_type": "openid",
                        "member_id": "ou085",
                        "perm": "view"
                    }]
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
        let resp = BatchCreatePermissionMemberRequest::new(
            config,
            "tok085",
            "docx",
            vec![PermissionMember::new("openid", "ou085", "view")],
        )
        .execute()
        .await
        .expect("batch create without type");
        assert_eq!(resp.members[0].member_id, "ou085");
        assert_eq!(resp.members[0].perm, "view");
        assert_eq!(resp.members[0].r#type, None);
        let received = server.received_requests().await.unwrap_or_default();
        let sent: serde_json::Value =
            serde_json::from_slice(&received[0].body).expect("request body");
        assert_eq!(sent["members"][0]["member_id"], "ou085");
        assert!(sent["members"][0].get("type").is_none(), "{sent}");
        let query = received[0].url.query().unwrap_or("");
        assert!(query.contains("type=docx"), "{query}");
        assert!(!query.contains("need_notification="), "{query}");
    }
}
