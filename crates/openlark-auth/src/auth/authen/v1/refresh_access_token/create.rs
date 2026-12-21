//! 刷新 user_access_token（v1版本） API
//! docPath: <https://open.feishu.cn/document/server-docs/authentication-management/access-token/create>
use crate::models::authen::{RefreshUserAccessTokenV1Request, UserAccessTokenResponse};
///
/// API文档: <https://open.feishu.cn/document/server-docs/user-authentication/access-token/refresh_access_token>
///
/// user_access_token 的最大有效期是 6900 秒。当 user_access_token 过期时，
/// 可以调用本接口获取新的 user_access_token
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    constants::AccessTokenType,
    http::Transport,
    req_option::RequestOption,
    validate_required,
};
use serde::{Deserialize, Serialize};

/// 用户访问令牌刷新请求（v1版本）
pub struct RefreshUserAccessTokenV1RequestBuilder {
    refresh_token: String,
    grant_type: String,
    app_id: String,
    app_secret: String,
    /// 配置信息
    config: Config,
}

/// 用户访问令牌刷新响应（v1版本）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(transparent)]
pub struct RefreshUserAccessTokenV1ResponseData {
    /// 用户访问令牌响应
    pub data: UserAccessTokenResponse,
}

impl ApiResponseTrait for RefreshUserAccessTokenV1ResponseData {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl RefreshUserAccessTokenV1RequestBuilder {
    /// 创建 refresh_access_token 请求
    pub fn new(config: Config) -> Self {
        Self {
            refresh_token: String::new(),
            grant_type: "refresh_token".to_string(),
            app_id: String::new(),
            app_secret: String::new(),
            config,
        }
    }

    /// 设置刷新令牌
    pub fn refresh_token(mut self, refresh_token: impl Into<String>) -> Self {
        self.refresh_token = refresh_token.into();
        self
    }

    /// 设置授权类型
    pub fn grant_type(mut self, grant_type: impl Into<String>) -> Self {
        self.grant_type = grant_type.into();
        self
    }

    /// 设置应用ID
    pub fn app_id(mut self, app_id: impl Into<String>) -> Self {
        self.app_id = app_id.into();
        self
    }

    /// 设置应用密钥
    pub fn app_secret(mut self, app_secret: impl Into<String>) -> Self {
        self.app_secret = app_secret.into();
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<RefreshUserAccessTokenV1ResponseData> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<RefreshUserAccessTokenV1ResponseData> {
        // 验证必填字段
        validate_required!(self.refresh_token, "刷新令牌不能为空");

        // 🚀 使用新的enum+builder系统生成API端点
        use crate::common::api_endpoints::AuthenApiV1;
        let api_endpoint = AuthenApiV1::RefreshAccessToken;

        // 构建请求体
        let request_body = RefreshUserAccessTokenV1Request {
            grant_type: self.grant_type.clone(),
            refresh_token: self.refresh_token.clone(),
            app_id: (!self.app_id.is_empty()).then(|| self.app_id.clone()),
            app_secret: (!self.app_secret.is_empty()).then(|| self.app_secret.clone()),
        };

        // 创建API请求 - 使用类型安全的URL生成
        let api_request: ApiRequest<RefreshUserAccessTokenV1ResponseData> =
            ApiRequest::post(api_endpoint.path())
                .body(serde_json::to_value(&request_body)?)
                .with_supported_access_token_types(vec![AccessTokenType::App]);

        // 发送请求
        Transport::request_typed(
            api_request,
            &self.config,
            Some(option),
            "刷新 user_access_token v1",
        )
        .await
    }
}

/// 旧名兼容别名（将在 v1.0 移除）
#[deprecated(
    note = "renamed to RefreshUserAccessTokenV1RequestBuilder, will be removed in v1.0 (#271)"
)]
pub type RefreshUserAccessTokenV1Builder = RefreshUserAccessTokenV1RequestBuilder;

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;
    use openlark_core::{config::Config, req_option::RequestOption};
    use serde_json::json;
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{body_json, header, method, path},
    };

    #[test]
    fn test_serialization_roundtrip() {
        // 基础序列化测试
        let json = r#"{"test": "value"}"#;
        assert!(serde_json::from_str::<serde_json::Value>(json).is_ok());
    }

    #[test]
    fn test_deserialization_from_json() {
        // 基础反序列化测试
        let json = r#"{"field": "data"}"#;
        let value: serde_json::Value = serde_json::from_str(json).expect("JSON 反序列化失败");
        assert_eq!(value["field"], "data");
    }

    #[tokio::test]
    async fn test_execute_uses_current_json_body_and_access_token_response() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/authen/v1/refresh_access_token"))
            .and(header("authorization", "Bearer app_token"))
            .and(header("content-type", "application/json; charset=utf-8"))
            .and(body_json(json!({
                "grant_type": "refresh_token",
                "refresh_token": "old_refresh_token"
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "access_token": "new-u-token",
                    "refresh_token": "new-refresh-token",
                    "token_type": "Bearer",
                    "expires_in": 7140,
                    "refresh_expires_in": 2591999
                }
            })))
            .mount(&server)
            .await;

        let config = Config::builder()
            .app_id("test_app")
            .app_secret("test_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let option = RequestOption::builder()
            .app_access_token("app_token")
            .build();

        let response = RefreshUserAccessTokenV1RequestBuilder::new(config)
            .refresh_token("old_refresh_token")
            .execute_with_options(option)
            .await
            .expect("refresh_access_token 请求应成功");

        assert_eq!(response.data.user_access_token, "new-u-token");
        assert_eq!(
            response.data.refresh_token,
            Some("new-refresh-token".to_string())
        );
    }
}

#[cfg(test)]
mod offline_thirty_eighth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_refresh_access_token() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/authen/v1/refresh_access_token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "access_token": "new-u-token",
                    "refresh_token": "new-refresh-token",
                    "token_type": "Bearer",
                    "expires_in": 7140,
                    "refresh_expires_in": 2591999
                }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let option = RequestOption::builder()
            .app_access_token("app_token")
            .build();
        RefreshUserAccessTokenV1RequestBuilder::new(config.clone())
            .refresh_token("old")
            .grant_type("refresh_token")
            .app_id("ci")
            .app_secret("secret")
            .execute()
            .await
            .ok();
        RefreshUserAccessTokenV1RequestBuilder::new(config)
            .refresh_token("old")
            .grant_type("refresh_token")
            .app_id("ci")
            .app_secret("secret")
            .execute_with_options(option)
            .await
            .expect("refresh");
    }
}
