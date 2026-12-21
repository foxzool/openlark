//! 重置登录密码
//!
//! docPath: <https://open.feishu.cn/document/uAjLw4CM/ukTMukTMukTM/passport-v1/password/update>
//!
//! # 示例
//!
//! ```rust,no_run
//! use openlark_auth::passport::passport::v1::password::update::{
//!     PassportUserIdType, UpdatePasswordBody, UpdatePasswordRequest,
//! };
//! use openlark_core::config::Config;
//!
//! # async fn run() -> openlark_core::SDKResult<()> {
//! let config = Config::builder()
//!     .app_id("your_app_id")
//!     .app_secret("your_app_secret")
//!     .build();
//!
//! UpdatePasswordRequest::new(config)
//!     .user_id_type(PassportUserIdType::OpenId)
//!     .execute(UpdatePasswordBody {
//!         user_id: "ou_xxx".to_string(),
//!         password: Some("1234abcd".to_string()),
//!         require_reset: Some(true),
//!     })
//!     .await?;
//! # Ok(())
//! # }
//! ```

use crate::common::api_endpoints::PassportApiV1;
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

/// 用户 ID 类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PassportUserIdType {
    /// 应用内用户标识。
    #[serde(rename = "open_id")]
    OpenId,
    /// 开发商维度用户标识。
    #[serde(rename = "union_id")]
    UnionId,
    /// 租户内用户标识。
    #[serde(rename = "user_id")]
    UserId,
}

impl PassportUserIdType {
    /// 获取查询参数值。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OpenId => "open_id",
            Self::UnionId => "union_id",
            Self::UserId => "user_id",
        }
    }
}

/// 重置登录密码请求体。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdatePasswordBody {
    /// 待重置密码的用户 ID，类型需与 `user_id_type` 一致。
    pub user_id: String,
    /// 新密码，不少于 8 个字符，且至少包含字母、数字、符号中的两类。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    /// 是否要求用户下次登录时重新设置密码。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_reset: Option<bool>,
}

/// 重置登录密码响应数据。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdatePasswordResponse {}

impl ApiResponseTrait for UpdatePasswordResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 重置登录密码请求。
#[derive(Debug, Clone)]
pub struct UpdatePasswordRequest {
    config: Config,
    user_id_type: Option<PassportUserIdType>,
}

impl UpdatePasswordRequest {
    /// 创建重置登录密码请求。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            user_id_type: None,
        }
    }

    /// 设置用户 ID 类型；未设置时服务端默认使用 `open_id`。
    pub fn user_id_type(mut self, user_id_type: PassportUserIdType) -> Self {
        self.user_id_type = Some(user_id_type);
        self
    }

    /// 使用默认请求选项执行请求。
    pub async fn execute(self, body: UpdatePasswordBody) -> SDKResult<UpdatePasswordResponse> {
        self.execute_with_options(body, RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        body: UpdatePasswordBody,
        option: RequestOption,
    ) -> SDKResult<UpdatePasswordResponse> {
        validate_required!(body.user_id, "user_id 不能为空");

        let mut req: ApiRequest<UpdatePasswordResponse> =
            ApiRequest::put(PassportApiV1::PasswordUpdate.path())
                .body(serde_json::to_value(&body)?)
                .with_supported_access_token_types(vec![AccessTokenType::Tenant]);

        if let Some(user_id_type) = self.user_id_type {
            req = req.query("user_id_type", user_id_type.as_str());
        }

        Transport::request_typed(req, &self.config, Some(option), "重置登录密码").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passport_user_id_type_as_str_covers_open_and_union() {
        assert_eq!(PassportUserIdType::OpenId.as_str(), "open_id");
        assert_eq!(PassportUserIdType::UnionId.as_str(), "union_id");
        assert_eq!(PassportUserIdType::UserId.as_str(), "user_id");
    }
}

#[cfg(test)]
mod unit85_password_update_without_user_id_type {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit85_password_update_without_user_id_type() {
        let server = MockServer::start().await;
        Mock::given(method("PUT"))
            .and(path("/open-apis/passport/v1/password"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": {}
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let _decoded = UpdatePasswordRequest::new(config)
            .execute_with_options(
                UpdatePasswordBody {
                    user_id: "u_085".to_string(),
                    password: Some("1234abcd".to_string()),
                    require_reset: Some(true),
                },
                RequestOption::builder()
                    .tenant_access_token("tenant-token")
                    .build(),
            )
            .await
            .expect("password update without user_id_type");
        let received = server.received_requests().await.unwrap_or_default();
        let query = received[0].url.query().unwrap_or("");
        assert!(!query.contains("user_id_type="), "{query}");
    }
}

#[cfg(test)]
mod offline_unit118_password_validate {
    use super::*;

    #[tokio::test]
    async fn unit118_empty_user_id_rejected() {
        let config = Config::builder().app_id("a").app_secret("b").build();
        let err = UpdatePasswordRequest::new(config)
            .execute(UpdatePasswordBody {
                user_id: String::new(),
                password: Some("Abcd1234!".into()),
                require_reset: None,
            })
            .await
            .expect_err("empty user_id");
        assert!(err.to_string().contains("user_id"), "{err}");
    }
}

#[cfg(test)]
mod offline_unit120_password_user_id_type {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit120_password_with_user_id_type() {
        let server = MockServer::start().await;
        Mock::given(method("PUT"))
            .and(path("/open-apis/passport/v1/password"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": {}
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        UpdatePasswordRequest::new(config)
            .user_id_type(PassportUserIdType::OpenId)
            .execute_with_options(
                UpdatePasswordBody {
                    user_id: "ou_unit120".into(),
                    password: Some("Abcd1234!".into()),
                    require_reset: None,
                },
                RequestOption::builder()
                    .tenant_access_token("tenant-token")
                    .build(),
            )
            .await
            .expect("password with user_id_type");
        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        let query = received[0].url.query().unwrap_or("");
        assert!(query.contains("user_id_type=open_id"), "{query}");
    }
}
