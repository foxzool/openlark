//! Bitable 新增自定义角色
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/bitable-v1/app-role/create>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required,
};
use serde::{Deserialize, Serialize};

use super::models::{BlockRole, Role, TableRole};
use crate::common::api_utils::*;

/// 新增自定义角色请求。
#[derive(Debug, Clone)]
pub struct CreateAppRoleRequest {
    config: Config,
    app_token: String,
    role_name: String,
    table_roles: Vec<TableRole>,
    block_roles: Option<Vec<BlockRole>>,
}

impl CreateAppRoleRequest {
    /// 创建新的自定义角色请求。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            app_token: String::new(),
            role_name: String::new(),
            table_roles: Vec::new(),
            block_roles: None,
        }
    }

    /// 设置多维表格 token。
    pub fn app_token(mut self, app_token: String) -> Self {
        self.app_token = app_token;
        self
    }

    /// 设置角色名称。
    pub fn role_name(mut self, role_name: String) -> Self {
        self.role_name = role_name;
        self
    }

    /// 设置表级权限列表。
    pub fn table_roles(mut self, table_roles: Vec<TableRole>) -> Self {
        self.table_roles = table_roles;
        self
    }

    /// 设置仪表盘权限列表。
    pub fn block_roles(mut self, block_roles: Vec<BlockRole>) -> Self {
        self.block_roles = Some(block_roles);
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<CreateAppRoleResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<CreateAppRoleResponse> {
        // === 必填字段验证 ===
        validate_required!(self.app_token.trim(), "应用令牌不能为空");
        validate_required!(self.role_name.trim(), "角色名称不能为空");
        validate_required!(self.table_roles, "表格角色列表不能为空");

        // === 边界值验证 ===
        if self.table_roles.len() > 100 {
            return Err(openlark_core::error::validation_error(
                "table_roles",
                "table_roles 最多 100 项",
            ));
        }
        if let Some(ref block_roles) = self.block_roles
            && block_roles.len() > 100
        {
            return Err(openlark_core::error::validation_error(
                "block_roles",
                "block_roles 最多 100 项",
            ));
        }

        use crate::common::api_endpoints::BitableApiV1;
        let api_endpoint = BitableApiV1::RoleCreate(self.app_token.clone());
        // #439: method 来自 catalog

        let api_request: ApiRequest<CreateAppRoleResponse> =
            api_endpoint.to_request().body(serialize_params(
                &CreateAppRoleRequestBody {
                    role_name: self.role_name,
                    table_roles: self.table_roles,
                    block_roles: self.block_roles,
                },
                "新增角色",
            )?);

        Transport::request_typed(api_request, &self.config, Some(option), "新增角色").await
    }
}

/// 新增自定义角色请求体。
#[derive(Serialize)]
pub struct CreateAppRoleRequestBody {
    /// 自定义角色名称
    pub role_name: String,
    /// 针对数据表的权限设置
    pub table_roles: Vec<TableRole>,
    /// 针对仪表盘的权限设置
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_roles: Option<Vec<BlockRole>>,
}

/// 新增自定义角色响应。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreateAppRoleResponse {
    /// 新建后的角色信息。
    pub role: Role,
}

impl ApiResponseTrait for CreateAppRoleResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openlark_core::testing::prelude::test_runtime;

    #[test]
    fn test_empty_app_token() {
        let config = Config::default();
        let request = CreateAppRoleRequest::new(config)
            .app_token("".to_string())
            .role_name("角色名".to_string())
            .table_roles(vec![]);
        let rt = test_runtime();
        let result = rt.block_on(request.execute());
        assert!(result.is_err());
    }

    #[test]
    fn test_empty_role_name() {
        let config = Config::default();
        let request = CreateAppRoleRequest::new(config)
            .app_token("app_token".to_string())
            .role_name("".to_string())
            .table_roles(vec![]);
        let rt = test_runtime();
        let result = rt.block_on(request.execute());
        assert!(result.is_err());
    }

    #[test]
    fn test_empty_table_roles() {
        let config = Config::default();
        let request = CreateAppRoleRequest::new(config)
            .app_token("app_token".to_string())
            .role_name("角色名".to_string())
            .table_roles(vec![]);
        let rt = test_runtime();
        let result = rt.block_on(request.execute());
        assert!(result.is_err());
    }

    #[test]
    fn test_response_trait() {
        assert_eq!(CreateAppRoleResponse::data_format(), ResponseFormat::Data);
    }
}

#[cfg(test)]
mod offline_twenty_eighth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn table_role() -> TableRole {
        TableRole::new(1)
    }

    #[tokio::test]
    async fn offline_bitable_role_create() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(
            CreateAppRoleRequest::new(config.clone())
                .execute()
                .await
                .is_err()
        );
        assert!(
            CreateAppRoleRequest::new(config.clone())
                .app_token("app".into())
                .execute()
                .await
                .is_err()
        );
        assert!(
            CreateAppRoleRequest::new(config)
                .app_token("app".into())
                .role_name("角色".into())
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/bitable/v1/apps/app/roles"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "role": { "role_name": "角色", "table_roles": [] } }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        CreateAppRoleRequest::new(config.clone())
            .app_token("app".into())
            .role_name("角色".into())
            .table_roles(vec![table_role()])
            .block_roles(vec![])
            .execute()
            .await
            .expect("create");
        CreateAppRoleRequest::new(config)
            .app_token("app".into())
            .role_name("角色".into())
            .table_roles(vec![table_role()])
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}

#[cfg(test)]
mod offline_forty_eighth_unit {
    use super::*;

    #[tokio::test]
    async fn role_create_rejects_oversize_table_and_block_roles() {
        let err = CreateAppRoleRequest::new(Config::default())
            .app_token("app48".into())
            .role_name("role48".into())
            .table_roles((0..101).map(|_| TableRole::new(1)).collect())
            .execute()
            .await
            .expect_err("table roles");
        assert!(err.to_string().contains("table_roles"));
        let err = CreateAppRoleRequest::new(Config::default())
            .app_token("app48".into())
            .role_name("role48".into())
            .table_roles(vec![TableRole::new(1)])
            .block_roles(
                (0..101)
                    .map(|i| BlockRole {
                        block_id: format!("blk{i}"),
                        block_perm: 1,
                    })
                    .collect(),
            )
            .execute()
            .await
            .expect_err("block roles");
        assert!(err.to_string().contains("block_roles"));
    }
}
