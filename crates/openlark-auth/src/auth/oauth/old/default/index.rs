//! 获取登录预授权码 API
use crate::models::oauth::*;
///
/// API文档: <https://open.feishu.cn/document/server-docs/authentication-management/login-state-management/obtain-code>
///
/// 应用请求用户身份验证时，需构造登录链接，并引导用户跳转至此链接。
/// 用户登录成功后会生成登录预授权码 code，并作为参数追加到重定向URL。
use openlark_core::{SDKResult, config::Config, req_option::RequestOption, validate_required};
use serde::{Deserialize, Serialize};

/// 授权码请求构建器
pub struct AuthorizationRequestBuilder {
    app_id: String,
    redirect_uri: String,
    scope: Option<String>,
    state: Option<String>,
    response_type: Option<String>,
    /// 配置信息
    config: Config,
}

/// 授权码响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AuthorizationCodeResponseData {
    /// 授权URL
    pub data: AuthorizationUrlResponse,
}

/// 授权URL响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AuthorizationUrlResponse {
    /// 完整的授权URL
    pub authorization_url: String,
    /// 应用ID
    pub app_id: String,
    /// 重定向URI
    pub redirect_uri: String,
    /// 权限范围
    pub scope: Option<String>,
    /// 状态参数
    pub state: Option<String>,
}

impl AuthorizationRequestBuilder {
    /// 创建 authorization 请求
    pub fn new(config: Config) -> Self {
        Self {
            app_id: String::new(),
            redirect_uri: String::new(),
            scope: None,
            state: None,
            response_type: Some("code".to_string()),
            config,
        }
    }

    /// 设置应用ID
    pub fn app_id(mut self, app_id: impl Into<String>) -> Self {
        self.app_id = app_id.into();
        self
    }

    /// 设置重定向URI
    pub fn redirect_uri(mut self, uri: impl Into<String>) -> Self {
        self.redirect_uri = uri.into();
        self
    }

    /// 设置权限范围
    pub fn scope(mut self, scope: impl Into<String>) -> Self {
        self.scope = Some(scope.into());
        self
    }

    /// 设置状态参数，用于防止CSRF攻击
    pub fn state(mut self, state: impl Into<String>) -> Self {
        self.state = Some(state.into());
        self
    }

    /// 执行请求 - 生成授权URL
    pub async fn execute(self) -> SDKResult<AuthorizationCodeResponseData> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 执行请求（带选项）- 生成授权URL
    ///
    /// 注意：OAuth 授权是重定向流程，此方法仅构建授权 URL，不发起网络请求。
    pub async fn execute_with_options(
        self,
        _option: RequestOption,
    ) -> SDKResult<AuthorizationCodeResponseData> {
        // 验证必填字段
        validate_required!(self.app_id, "应用ID不能为空");
        validate_required!(self.redirect_uri, "重定向URI不能为空");

        let url = self.build_authorization_url();

        // OAuth授权是重定向流程，返回构建的URL
        Ok(AuthorizationCodeResponseData {
            data: AuthorizationUrlResponse {
                authorization_url: url.clone(),
                app_id: self.app_id,
                redirect_uri: self.redirect_uri,
                scope: self.scope,
                state: self.state,
            },
        })
    }

    fn build_authorization_url(&self) -> String {
        // 🚀 使用新的enum+builder系统生成API端点
        use crate::common::api_endpoints::OAuthApiOld;
        let api_endpoint = OAuthApiOld::Index;

        // 构建基础URL
        let mut url = format!(
            "{}{}?app_id={}&redirect_uri={}",
            self.config.base_url(),
            api_endpoint.path(),
            urlencoding::encode(&self.app_id),
            urlencoding::encode(&self.redirect_uri)
        );

        // 添加可选参数
        if let Some(scope) = &self.scope {
            url.push_str(&format!("&scope={}", urlencoding::encode(scope)));
        }

        if let Some(state) = &self.state {
            url.push_str(&format!("&state={}", urlencoding::encode(state)));
        }

        url.push_str(&format!(
            "&response_type={}",
            self.response_type.clone().unwrap_or_default()
        ));

        url
    }

    /// 构建授权URL（保持向后兼容）
    ///
    /// 返回一个完整的OAuth授权URL，用户需要访问此URL进行身份验证。
    /// 验证成功后，飞书会将用户重定向到指定的redirect_uri，
    /// 并附带授权码code参数。
    pub fn build_url(self) -> String {
        self.build_authorization_url()
    }

    /// 获取授权码（OAuth流程）
    ///
    /// 注意：OAuth授权是重定向流程，不直接返回响应。
    /// 实际使用时应该：
    /// 1. 调用 build_url() 获取授权链接
    /// 2. 引导用户访问该链接
    /// 3. 用户授权后，飞书重定向到redirect_uri并附带code参数
    /// 4. 使用获取到的code调用user_access_token接口获取访问令牌
    pub async fn send(self) -> SDKResult<AuthorizationCodeResponse> {
        Err(openlark_core::error::configuration_error(
            "OAuth授权需要重定向流程，请使用 build_url() 获取授权链接",
        ))
    }
}

/// OAuth旧版本API服务
#[derive(Debug)]
pub struct OAuthServiceOld {
    config: Config,
}

impl OAuthServiceOld {
    /// 创建 OAuth 服务实例
    ///
    /// # 参数
    /// - `config`: SDK 配置信息
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    /// 获取授权码
    pub fn authorization(&self) -> AuthorizationRequestBuilder {
        AuthorizationRequestBuilder::new(self.config.clone())
    }

    /// 获取登录预授权码（index方法别名）
    pub fn index(&self) -> AuthorizationRequestBuilder {
        self.authorization()
    }
}

/// 旧名兼容别名（将在 v1.0 移除）
#[deprecated(note = "renamed to AuthorizationRequestBuilder, will be removed in v1.0 (#271)")]
pub type AuthorizationBuilder = AuthorizationRequestBuilder;

#[cfg(test)]
mod tests {
    use super::*;

    /// OAuth 授权是重定向流程（无 HTTP 调用），验证构建的授权 URL 含必填参数。
    #[tokio::test]
    async fn test_authorization_url_contains_required_params() {
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .build();

        let resp = AuthorizationRequestBuilder::new(config)
            .app_id("test_app")
            .redirect_uri("http://localhost/cb")
            .execute()
            .await
            .expect("构建授权 URL 应成功");

        let url = resp.data.authorization_url;
        assert!(url.contains("app_id="), "URL 应含 app_id: {url}");
        assert!(
            url.contains("redirect_uri="),
            "URL 应含 redirect_uri: {url}"
        );
    }
}

#[cfg(test)]
mod offline_thirtieth_unit {
    use super::*;

    #[tokio::test]
    async fn offline_oauth_old_index() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(
            AuthorizationRequestBuilder::new(config.clone())
                .execute()
                .await
                .is_err()
        );
        assert!(
            AuthorizationRequestBuilder::new(config.clone())
                .app_id("app")
                .execute()
                .await
                .is_err()
        );
        let resp = AuthorizationRequestBuilder::new(config.clone())
            .app_id("app")
            .redirect_uri("https://example.com/cb")
            .scope("contact")
            .state("s1")
            .execute_with_options(RequestOption::default())
            .await
            .expect("url");
        assert!(resp.data.authorization_url.contains("scope="));
        assert!(resp.data.authorization_url.contains("state="));
        let url = AuthorizationRequestBuilder::new(config.clone())
            .app_id("app")
            .redirect_uri("https://example.com/cb")
            .build_url();
        assert!(url.contains("app_id="));
        assert!(
            AuthorizationRequestBuilder::new(config.clone())
                .send()
                .await
                .is_err()
        );
        let service = OAuthServiceOld::new(config);
        let _ = service.authorization();
        let _ = service.index();
    }
}
