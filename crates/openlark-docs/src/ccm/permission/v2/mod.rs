/// CCM Drive Permission V2 API 模块
///
/// 文档权限管理API实现，包含3个API构建器：
/// - CheckMemberPermissionRequest: 判断协作者是否有某权限
/// - TransferOwnerRequest: 转移拥有者
/// - GetPublicPermissionRequest: 获取云文档权限设置V2
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    req_option::RequestOption,
    validate_required,
};

use crate::common::api_endpoints::PermissionApiOld;
use crate::common::api_utils::*;

/// 权限接口模型模块。
pub mod models;

impl ApiResponseTrait for CheckMemberPermissionResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl ApiResponseTrait for TransferOwnerResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl ApiResponseTrait for GetPublicPermissionResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[derive(Debug, Clone)]
/// 检查协作者权限请求构建器。
pub struct CheckMemberPermissionRequest {
    config: Config,
    params: CheckMemberPermissionParams,
}

impl CheckMemberPermissionRequest {
    /// 创建检查协作者权限请求。
    pub fn new(config: Config, params: CheckMemberPermissionParams) -> Self {
        Self { config, params }
    }

    /// 使用默认请求选项执行请求。
    pub async fn execute(self) -> SDKResult<CheckMemberPermissionResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<CheckMemberPermissionResponse> {
        validate_required!(self.params.obj_token.trim(), "文件Token不能为空");
        validate_required!(self.params.permission.trim(), "权限类型不能为空");

        let api_endpoint = PermissionApiOld::MemberPermitted;
        let api_request: ApiRequest<CheckMemberPermissionResponse> = api_endpoint
            .to_request()
            .body(serialize_params(&self.params, "检查成员权限")?);

        Transport::request_typed(api_request, &self.config, Some(option), "检查成员权限").await
    }
}

#[derive(Debug, Clone)]
/// 转移文档拥有者请求构建器。
pub struct TransferOwnerRequest {
    config: Config,
    params: TransferOwnerParams,
}

impl TransferOwnerRequest {
    /// 创建转移拥有者请求。
    pub fn new(config: Config, params: TransferOwnerParams) -> Self {
        Self { config, params }
    }

    /// 使用默认请求选项执行请求。
    pub async fn execute(self) -> SDKResult<TransferOwnerResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<TransferOwnerResponse> {
        validate_required!(self.params.obj_token.trim(), "文件Token不能为空");
        validate_required!(self.params.member_id.trim(), "新拥有者用户ID不能为空");
        validate_required!(self.params.member_id_type.trim(), "用户ID类型不能为空");

        let api_endpoint = PermissionApiOld::MemberTransfer;

        let api_request: ApiRequest<TransferOwnerResponse> = api_endpoint
            .to_request()
            .body(serialize_params(&self.params, "转移拥有者")?);

        Transport::request_typed(api_request, &self.config, Some(option), "转移拥有者").await
    }
}

#[derive(Debug, Clone)]
/// 获取公开权限设置请求构建器。
pub struct GetPublicPermissionRequest {
    config: Config,
    params: GetPublicPermissionParams,
}

impl GetPublicPermissionRequest {
    /// 创建获取公开权限设置请求。
    pub fn new(config: Config, params: GetPublicPermissionParams) -> Self {
        Self { config, params }
    }

    /// 使用默认请求选项执行请求。
    pub async fn execute(self) -> SDKResult<GetPublicPermissionResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<GetPublicPermissionResponse> {
        validate_required!(self.params.obj_token.trim(), "文件Token不能为空");

        let api_endpoint = PermissionApiOld::Public;

        // #440: method 来自 catalog
        let api_request: ApiRequest<GetPublicPermissionResponse> = api_endpoint
            .to_request()
            .body(serialize_params(&self.params, "获取公开权限设置")?);

        Transport::request_typed(api_request, &self.config, Some(option), "获取公开权限设置").await
    }
}

// API函数已经在模块中定义，不需要重复导出

/// 重新导出权限接口模型。
pub use models::{
    CheckMemberPermissionParams, CheckMemberPermissionResponse, GetPublicPermissionParams,
    GetPublicPermissionResponse, PermissionCheckResult, PublicPermission, TransferOwnerParams,
    TransferOwnerResponse, TransferResult, UserInfo,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::test_utils::tenant_test_transport;
    use serde_json::json;
    use wiremock::matchers::{header, method, path};
    use wiremock::{Mock, ResponseTemplate};

    #[tokio::test]
    async fn check_member_permission_uses_catalog_request_semantics() {
        let (server, config, option) = tenant_test_transport().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/drive/v1/permission/member/permitted"))
            .and(header("Authorization", "Bearer test-tenant-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "data": {
                        "permitted": true,
                        "permission": "view"
                    }
                }
            })))
            .mount(&server)
            .await;

        let params = CheckMemberPermissionParams {
            obj_token: "doc_token".to_string(),
            permission: "view".to_string(),
            member_id: Some("ou_test".to_string()),
            member_id_type: Some("open_id".to_string()),
        };

        let response = CheckMemberPermissionRequest::new(config, params)
            .execute_with_options(option)
            .await
            .expect("检查成员权限应成功");
        assert!(response.data.expect("响应应包含权限结果").permitted);

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        let body: serde_json::Value =
            serde_json::from_slice(&received[0].body).expect("请求体应为合法 JSON");
        assert_eq!(body["obj_token"], "doc_token");
        assert_eq!(body["permission"], "view");
        assert_eq!(body["member_id"], "ou_test");
        assert_eq!(body["member_id_type"], "open_id");
    }
}

#[cfg(test)]
mod offline_twelfth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_permission_v2_execute_and_validation() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/drive/v1/permission/member/permitted"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "data": { "permitted": true, "permission": "view" } }
            })))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/open-apis/drive/v1/permission/member/transfer"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "data": { "success": true } }
            })))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/open-apis/drive/v1/permission/v2/public/"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "data": { "is_public": true, "need_password": false } }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        CheckMemberPermissionRequest::new(
            config.clone(),
            CheckMemberPermissionParams {
                obj_token: "doc_token".into(),
                permission: "view".into(),
                member_id: Some("ou".into()),
                member_id_type: Some("open_id".into()),
            },
        )
        .execute()
        .await
        .expect("check");
        TransferOwnerRequest::new(
            config.clone(),
            TransferOwnerParams {
                obj_token: "doc_token".into(),
                member_id: "ou".into(),
                member_id_type: "open_id".into(),
            },
        )
        .execute()
        .await
        .expect("transfer");
        TransferOwnerRequest::new(
            config.clone(),
            TransferOwnerParams {
                obj_token: "doc_token".into(),
                member_id: "ou".into(),
                member_id_type: "open_id".into(),
            },
        )
        .execute_with_options(RequestOption::default())
        .await
        .expect("transfer options");
        GetPublicPermissionRequest::new(
            config.clone(),
            GetPublicPermissionParams {
                obj_token: "doc_token".into(),
            },
        )
        .execute()
        .await
        .expect("public");
        GetPublicPermissionRequest::new(
            config,
            GetPublicPermissionParams {
                obj_token: "doc_token".into(),
            },
        )
        .execute_with_options(RequestOption::default())
        .await
        .expect("public options");
        let blank = Config::builder().app_id("a").app_secret("b").build();
        assert!(
            CheckMemberPermissionRequest::new(
                blank.clone(),
                CheckMemberPermissionParams {
                    obj_token: " ".into(),
                    permission: "view".into(),
                    member_id: None,
                    member_id_type: None,
                },
            )
            .execute()
            .await
            .is_err()
        );
        assert!(
            CheckMemberPermissionRequest::new(
                blank.clone(),
                CheckMemberPermissionParams {
                    obj_token: "doc".into(),
                    permission: " ".into(),
                    member_id: None,
                    member_id_type: None,
                },
            )
            .execute()
            .await
            .is_err()
        );
        assert!(
            TransferOwnerRequest::new(
                blank.clone(),
                TransferOwnerParams {
                    obj_token: " ".into(),
                    member_id: "ou".into(),
                    member_id_type: "open_id".into(),
                },
            )
            .execute()
            .await
            .is_err()
        );
        assert!(
            TransferOwnerRequest::new(
                blank.clone(),
                TransferOwnerParams {
                    obj_token: "doc".into(),
                    member_id: " ".into(),
                    member_id_type: "open_id".into(),
                },
            )
            .execute()
            .await
            .is_err()
        );
        assert!(
            TransferOwnerRequest::new(
                blank.clone(),
                TransferOwnerParams {
                    obj_token: "doc".into(),
                    member_id: "ou".into(),
                    member_id_type: " ".into(),
                },
            )
            .execute()
            .await
            .is_err()
        );
        assert!(
            GetPublicPermissionRequest::new(
                blank,
                GetPublicPermissionParams {
                    obj_token: " ".into(),
                },
            )
            .execute()
            .await
            .is_err()
        );
        assert_eq!(
            CheckMemberPermissionResponse::data_format(),
            ResponseFormat::Data
        );
        assert_eq!(TransferOwnerResponse::data_format(), ResponseFormat::Data);
        assert_eq!(
            GetPublicPermissionResponse::data_format(),
            ResponseFormat::Data
        );
        let user = UserInfo {
            open_id: "ou".into(),
            name: "n".into(),
        };
        assert_eq!(user.name, "n");
    }
}
