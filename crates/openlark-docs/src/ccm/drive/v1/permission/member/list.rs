//! 获取云文档协作者
//!
//! 获取文件或文件夹的协作者列表。
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/permission/permission-member/list>

use openlark_core::{
    SDKResult,
    api::{ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required,
};
use serde::{Deserialize, Serialize};

use crate::common::api_endpoints::DriveApi;

use super::models::PermissionMemberItem;

/// 获取协作者列表请求
#[derive(Debug, Clone)]
pub struct ListPermissionMembersRequest {
    config: Config,
    /// 文件token
    pub token: String,
    /// 云文档类型（query 参数 `type`，需要与 token 匹配）
    pub file_type: String,
    /// 返回字段（query 参数 `fields`）
    pub fields: Option<String>,
    /// 权限角色类型（query 参数 `perm_type`）
    pub perm_type: Option<String>,
}

impl ListPermissionMembersRequest {
    /// 创建新的协作者列表请求。
    /// 创建获取协作者列表请求
    ///
    /// # 参数
    /// * `config` - 配置
    /// * `token` - 文件token
    /// * `file_type` - 云文档类型（query 参数 `type`）
    pub fn new(config: Config, token: impl Into<String>, file_type: impl Into<String>) -> Self {
        Self {
            config,
            token: token.into(),
            file_type: file_type.into(),
            fields: None,
            perm_type: None,
        }
    }

    /// 设置返回字段（如 `*`）
    pub fn fields(mut self, fields: impl Into<String>) -> Self {
        self.fields = Some(fields.into());
        self
    }

    /// 设置权限角色类型（知识库文档有效）
    pub fn perm_type(mut self, perm_type: impl Into<String>) -> Self {
        self.perm_type = Some(perm_type.into());
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<ListPermissionMembersResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<ListPermissionMembersResponse> {
        // ===== 验证必填字段 =====
        validate_required!(self.token, "token 不能为空");
        validate_required!(self.file_type, "file_type 不能为空");
        // ===== 验证字段枚举值 =====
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
        if let Some(perm_type) = &self.perm_type {
            match perm_type.as_str() {
                "container" | "single_page" => {}
                _ => {
                    return Err(openlark_core::error::validation_error(
                        "perm_type",
                        "perm_type 必须为 container/single_page",
                    ));
                }
            }
        }

        let api_endpoint = DriveApi::ListPermissionMembers(self.token.clone());

        let mut api_request = api_endpoint.to_request::<ListPermissionMembersResponse>();

        api_request = api_request.query("type", &self.file_type);
        if let Some(fields) = &self.fields {
            api_request = api_request.query("fields", fields);
        }
        if let Some(perm_type) = &self.perm_type {
            api_request = api_request.query("perm_type", perm_type);
        }

        Transport::request_typed(api_request, &self.config, Some(option), "列表").await
    }
}

/// 获取协作者列表响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListPermissionMembersResponse {
    /// 协作者列表
    #[serde(default)]
    pub items: Vec<PermissionMemberItem>,
}

impl ApiResponseTrait for ListPermissionMembersResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 测试构建器模式
    #[test]
    fn test_list_permission_members_request_builder() {
        let config = Config::default();
        let request = ListPermissionMembersRequest::new(config, "file_token", "docx");

        assert_eq!(request.token, "file_token");
        assert_eq!(request.file_type, "docx");
    }

    /// 测试带参数的请求
    #[test]
    fn test_list_permission_members_request_with_params() {
        let config = Config::default();
        let request = ListPermissionMembersRequest::new(config, "file_token", "docx")
            .fields("*")
            .perm_type("container");

        assert_eq!(request.token, "file_token");
        assert_eq!(request.file_type, "docx");
        assert_eq!(
            request
                .fields
                .expect("fields should be set when .fields() is called"),
            "*"
        );
        assert_eq!(
            request
                .perm_type
                .expect("perm_type should be set when .perm_type() is called"),
            "container"
        );
    }

    /// 测试响应格式
    #[test]
    fn test_response_trait() {
        assert_eq!(
            ListPermissionMembersResponse::data_format(),
            ResponseFormat::Data
        );
    }

    /// 测试支持的 file_type 类型
    #[test]
    fn test_supported_file_types() {
        let config = Config::default();

        for file_type in [
            "doc", "sheet", "file", "wiki", "bitable", "docx", "folder", "mindnote", "minutes",
            "slides",
        ] {
            let request =
                ListPermissionMembersRequest::new(config.clone(), "token", file_type.to_string());
            assert_eq!(request.file_type, file_type);
        }
    }

    /// 测试可选参数
    #[test]
    fn test_optional_parameters() {
        let config = Config::default();
        let request = ListPermissionMembersRequest::new(config.clone(), "token", "docx");

        assert!(request.fields.is_none());
        assert!(request.perm_type.is_none());

        let request2 = ListPermissionMembersRequest::new(config.clone(), "token", "docx")
            .fields("*")
            .perm_type("container");

        assert_eq!(request2.fields, Some("*".to_string()));
        assert_eq!(request2.perm_type, Some("container".to_string()));
    }

    /// 端到端：GET /open-apis/drive/v1/permissions/{token}/members → ListPermissionMembersResponse。
    #[tokio::test]
    async fn test_list_permission_members_returns_data_on_success() {
        use serde_json::json;
        use wiremock::MockServer;
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(
                "/open-apis/drive/v1/permissions/file_token_001/members",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "items": [
                        {
                            "member_type": "openid",
                            "member_id": "ou_member_001",
                            "perm": "view",
                            "name": "张三"
                        },
                        {
                            "member_type": "email",
                            "member_id": "user@example.com",
                            "perm": "edit"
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

        let resp = ListPermissionMembersRequest::new(config, "file_token_001", "docx")
            .execute()
            .await
            .expect("获取协作者列表应成功");
        assert_eq!(resp.items.len(), 2);
        assert_eq!(resp.items[0].member_id, "ou_member_001");
        assert_eq!(resp.items[0].perm, "view");
        assert_eq!(resp.items[1].member_type, "email");

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(
            received[0].url.path(),
            "/open-apis/drive/v1/permissions/file_token_001/members"
        );
        let query = received[0].url.query().unwrap_or("");
        assert!(
            query.contains("type=docx"),
            "query 应携带 type=docx，实际：{query}"
        );
    }
}

#[cfg(test)]
mod offline_forty_fourth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn offline_mock_config(base: String) -> Config {
        Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(base)
            .enable_token_cache(false)
            .build()
    }

    fn offline_plain_config() -> Config {
        Config::builder().app_id("ci").app_secret("ci").build()
    }

    #[tokio::test]
    async fn offline_permission_member_list_remaining() {
        assert!(
            ListPermissionMembersRequest::new(offline_plain_config(), "tok", "unknown")
                .execute()
                .await
                .is_err()
        );
        assert!(
            ListPermissionMembersRequest::new(offline_plain_config(), "tok", "docx")
                .perm_type("other")
                .execute()
                .await
                .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(
                "/open-apis/drive/v1/permissions/file_token_44/members",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "items": [] }
            })))
            .mount(&server)
            .await;

        ListPermissionMembersRequest::new(
            offline_mock_config(server.uri()),
            "file_token_44",
            "docx",
        )
        .fields("*")
        .perm_type("container")
        .execute()
        .await
        .expect("list");
        ListPermissionMembersRequest::new(
            offline_mock_config(server.uri()),
            "file_token_44",
            "wiki",
        )
        .fields("name")
        .perm_type("single_page")
        .execute_with_options(openlark_core::req_option::RequestOption::default())
        .await
        .expect("options");
    }
}
