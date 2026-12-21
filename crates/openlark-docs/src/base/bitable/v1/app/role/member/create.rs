//! Bitable 新增协作者（自定义角色）
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/bitable-v1/app-role-member/create>

use openlark_core::{
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    error::SDKResult,
    http::Transport,
    req_option::RequestOption,
    validate_required,
};
use serde::{Deserialize, Serialize};

use super::models::RoleMemberIdType;

/// 新增协作者请求。
#[derive(Debug, Clone)]
pub struct CreateRoleMemberRequest {
    config: Config,
    app_token: String,
    role_id: String,
    /// 查询参数：协作者 ID 的类型（默认 open_id）
    member_id_type: Option<RoleMemberIdType>,
    /// 请求体：协作者的 ID
    member_id: String,
}

impl CreateRoleMemberRequest {
    /// 创建新的协作者新增请求。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            app_token: String::new(),
            role_id: String::new(),
            member_id_type: None,
            member_id: String::new(),
        }
    }

    /// 设置多维表格 token。
    pub fn app_token(mut self, app_token: String) -> Self {
        self.app_token = app_token;
        self
    }

    /// 设置角色 ID。
    pub fn role_id(mut self, role_id: String) -> Self {
        self.role_id = role_id;
        self
    }

    /// 设置成员 ID 类型。
    pub fn member_id_type(mut self, member_id_type: RoleMemberIdType) -> Self {
        self.member_id_type = Some(member_id_type);
        self
    }

    /// 设置成员 ID。
    pub fn member_id(mut self, member_id: String) -> Self {
        self.member_id = member_id;
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<CreateRoleMemberResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<CreateRoleMemberResponse> {
        // === 必填字段验证 ===
        validate_required!(self.app_token.trim(), "app_token");
        validate_required!(self.role_id.trim(), "role_id");
        validate_required!(self.member_id.trim(), "member_id");

        use crate::common::api_endpoints::BitableApiV1;
        let api_endpoint =
            BitableApiV1::RoleMemberCreate(self.app_token.clone(), self.role_id.clone());

        // #439: method 来自 catalog
        let mut api_request: ApiRequest<CreateRoleMemberResponse> = api_endpoint
            .to_request::<CreateRoleMemberResponse>()
            .body(serde_json::to_vec(&CreateRoleMemberRequestBody {
                member_id: self.member_id,
            })?);

        // query 参数需要字符串值（open_id / user_id / ...），这里用枚举做一次映射。
        if let Some(member_id_type) = self.member_id_type {
            let member_id_type = match member_id_type {
                RoleMemberIdType::OpenId => "open_id",
                RoleMemberIdType::UnionId => "union_id",
                RoleMemberIdType::UserId => "user_id",
                RoleMemberIdType::ChatId => "chat_id",
                RoleMemberIdType::DepartmentId => "department_id",
                RoleMemberIdType::OpenDepartmentId => "open_department_id",
            };
            api_request = api_request.query("member_id_type", member_id_type);
        }

        Transport::request_typed(
            api_request,
            &self.config,
            Some(option),
            "Bitable 新增协作者（自定义角色）",
        )
        .await
    }
}

/// 新增协作者请求体。
#[derive(Serialize)]
pub struct CreateRoleMemberRequestBody {
    /// 协作者的 ID
    pub member_id: String,
}

/// 新增协作者响应（data 为 {}）。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreateRoleMemberResponse {}

impl ApiResponseTrait for CreateRoleMemberResponse {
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
        let request = CreateRoleMemberRequest::new(config)
            .app_token("".to_string())
            .role_id("role_id".to_string())
            .member_id("member_id".to_string());
        let rt = test_runtime();
        let result = rt.block_on(request.execute());
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("app_token"));
    }

    #[test]
    fn test_empty_role_id() {
        let config = Config::default();
        let request = CreateRoleMemberRequest::new(config)
            .app_token("app_token".to_string())
            .role_id("".to_string())
            .member_id("member_id".to_string());
        let rt = test_runtime();
        let result = rt.block_on(request.execute());
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("role_id"));
    }

    #[test]
    fn test_empty_member_id() {
        let config = Config::default();
        let request = CreateRoleMemberRequest::new(config)
            .app_token("app_token".to_string())
            .role_id("role_id".to_string())
            .member_id("".to_string());
        let rt = test_runtime();
        let result = rt.block_on(request.execute());
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("member_id"));
    }

    #[test]
    fn test_response_trait() {
        assert_eq!(
            CreateRoleMemberResponse::data_format(),
            ResponseFormat::Data
        );
    }
}

#[cfg(test)]
mod offline_twenty_eighth_unit {
    use super::*;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_bitable_role_member_create() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(
            CreateRoleMemberRequest::new(config)
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path_regex(
                r"^/open-apis/bitable/v1/apps/app/roles/r1/members",
            ))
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
        CreateRoleMemberRequest::new(config.clone())
            .app_token("app".into())
            .role_id("r1".into())
            .member_id("m1".into())
            .member_id_type(RoleMemberIdType::OpenId)
            .execute()
            .await
            .expect("create");
        CreateRoleMemberRequest::new(config)
            .app_token("app".into())
            .role_id("r1".into())
            .member_id("m1".into())
            .execute_with_options(RequestOption::default())
            .await
            .expect("options");
    }
}

#[cfg(test)]
mod offline_fifty_third_reachable {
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

    #[tokio::test]
    async fn unit53_reachable_setters_and_execute() {
        let server = MockServer::start().await;
        for verb in ["GET", "POST", "PUT", "PATCH", "DELETE"] {
            Mock::given(method(verb))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "code": 0, "msg": "success", "data": {}
                })))
                .mount(&server)
                .await;
        }
        let _ = CreateRoleMemberRequest::new(cfg(server.uri()))
            .execute()
            .await;
    }
}

#[cfg(test)]
mod offline_fifty_fourth_reachable {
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

    async fn mock(server: &MockServer) {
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
    async fn unit54_reachable_body_and_execute() {
        let server = MockServer::start().await;
        mock(&server).await;

        for id_type in [
            RoleMemberIdType::OpenId,
            RoleMemberIdType::UnionId,
            RoleMemberIdType::UserId,
            RoleMemberIdType::ChatId,
            RoleMemberIdType::DepartmentId,
            RoleMemberIdType::OpenDepartmentId,
        ] {
            let _ = CreateRoleMemberRequest::new(cfg(server.uri()))
                .app_token("app".to_string())
                .role_id("r1".to_string())
                .member_id("m1".to_string())
                .member_id_type(id_type)
                .execute()
                .await;
        }
    }
}
