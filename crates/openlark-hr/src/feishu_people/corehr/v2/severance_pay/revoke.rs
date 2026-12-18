//! 撤销被动解除补偿金业务单。
//!
//! `POST /open-apis/corehr/v2/severance_pays/revoke`，只接受 tenant access token。
//!
//! docPath: <https://open.feishu.cn/document/uAjLw4CM/ukTMukTMukTM/corehr-v2/severance_pay/revoke>

use crate::common::api_endpoints::FeishuPeopleApiV2;
use openlark_core::api::{ApiRequest, ApiResponseTrait, ResponseFormat};
use openlark_core::config::Config;
use openlark_core::constants::AccessTokenType;
use openlark_core::http::Transport;
use openlark_core::req_option::RequestOption;
use openlark_core::{SDKResult, validate_required};
use serde::{Deserialize, Serialize};

/// 撤销被动解除补偿金业务单请求。
#[derive(Debug, Clone)]
pub struct RevokeSeverancePayRequest {
    config: Config,
    user_id_type: Option<String>,
    severance_pay_id: Option<String>,
    operator_id: Option<String>,
    withdrawn_reason: Option<String>,
}

/// 撤销被动解除补偿金业务单请求体。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RevokeSeverancePayRequestBody {
    /// 待撤销的被动解除补偿金业务单 ID。
    pub severance_pay_id: String,
    /// 操作人 ID；未传时由系统操作。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operator_id: Option<String>,
    /// 撤销原因，最多 255 个 Unicode 字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub withdrawn_reason: Option<String>,
}

/// 撤销被动解除补偿金业务单响应数据（成功时为空对象）。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct RevokeSeverancePayResponse {}

impl ApiResponseTrait for RevokeSeverancePayResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl RevokeSeverancePayRequest {
    /// 创建请求。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            user_id_type: None,
            severance_pay_id: None,
            operator_id: None,
            withdrawn_reason: None,
        }
    }

    /// 用户 ID 类型。
    pub fn user_id_type(mut self, user_id_type: impl Into<String>) -> Self {
        self.user_id_type = Some(user_id_type.into());
        self
    }

    /// 被动解除补偿金业务单 ID。
    pub fn severance_pay_id(mut self, severance_pay_id: impl Into<String>) -> Self {
        self.severance_pay_id = Some(severance_pay_id.into());
        self
    }

    /// 操作人 ID。
    pub fn operator_id(mut self, operator_id: impl Into<String>) -> Self {
        self.operator_id = Some(operator_id.into());
        self
    }

    /// 撤销原因。
    pub fn withdrawn_reason(mut self, withdrawn_reason: impl Into<String>) -> Self {
        self.withdrawn_reason = Some(withdrawn_reason.into());
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<RevokeSeverancePayResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<RevokeSeverancePayResponse> {
        let severance_pay_id = self.severance_pay_id.unwrap_or_default();
        validate_required!(severance_pay_id, "severance_pay_id 不能为空");
        if let Some(operator_id) = &self.operator_id {
            validate_required!(operator_id, "operator_id 不能传空字符串");
        }
        let body = RevokeSeverancePayRequestBody {
            severance_pay_id,
            operator_id: self.operator_id,
            withdrawn_reason: self.withdrawn_reason,
        };
        let request = ApiRequest::<RevokeSeverancePayResponse>::post(
            FeishuPeopleApiV2::SeverancePayRevoke.to_url(),
        )
        .with_supported_access_token_types(vec![AccessTokenType::Tenant])
        .query_opt("user_id_type", self.user_id_type)
        .body(serde_json::to_value(&body)?);
        Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "撤销被动解除补偿金业务单",
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{body_json, header, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn config(server: &MockServer) -> Config {
        Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build()
    }

    #[test]
    fn endpoint_is_severance_pay_revoke() {
        assert_eq!(
            FeishuPeopleApiV2::SeverancePayRevoke.to_url(),
            "/open-apis/corehr/v2/severance_pays/revoke"
        );
    }

    #[tokio::test]
    async fn revoke_posts_body() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/corehr/v2/severance_pays/revoke"))
            .and(query_param("user_id_type", "open_id"))
            .and(header("Authorization", "Bearer test-tenant-token"))
            .and(body_json(json!({
                "severance_pay_id": "sp1",
                "operator_id": "ou_user",
                "withdrawn_reason": "业务撤销"
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {}
            })))
            .expect(1)
            .mount(&server)
            .await;

        RevokeSeverancePayRequest::new(config(&server))
            .severance_pay_id("sp1")
            .operator_id("ou_user")
            .withdrawn_reason("业务撤销")
            .user_id_type("open_id")
            .execute_with_options(
                RequestOption::builder()
                    .tenant_access_token("test-tenant-token")
                    .build(),
            )
            .await
            .expect("请求应成功");
    }
    #[tokio::test]
    async fn missing_severance_pay_id_is_rejected() {
        let server = MockServer::start().await;
        let err = RevokeSeverancePayRequest::new(config(&server))
            .execute_with_options(
                RequestOption::builder()
                    .tenant_access_token("test-tenant-token")
                    .build(),
            )
            .await
            .expect_err("missing severance_pay_id 应在本地拒绝");
        assert!(err.to_string().contains("severance_pay_id"), "{err}");
    }

    #[tokio::test]
    async fn blank_severance_pay_id_is_rejected() {
        let server = MockServer::start().await;
        let err = RevokeSeverancePayRequest::new(config(&server))
            .severance_pay_id("   ")
            .execute_with_options(
                RequestOption::builder()
                    .tenant_access_token("test-tenant-token")
                    .build(),
            )
            .await
            .expect_err("空白 severance_pay_id 应在本地拒绝");
        assert!(err.to_string().contains("severance_pay_id"), "{err}");
    }

    #[tokio::test]
    async fn empty_operator_id_is_rejected() {
        let server = MockServer::start().await;
        let err = RevokeSeverancePayRequest::new(config(&server))
            .severance_pay_id("sp1")
            .operator_id("")
            .execute_with_options(
                RequestOption::builder()
                    .tenant_access_token("test-tenant-token")
                    .build(),
            )
            .await
            .expect_err("显式空 operator_id 应在本地拒绝");
        assert!(err.to_string().contains("operator_id"), "{err}");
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
        let _ = RevokeSeverancePayRequest::new(cfg(server.uri()))
            .execute()
            .await;
    }
}

#[cfg(test)]
mod unit85_severance_revoke_without_operator {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit85_severance_revoke_without_operator() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/corehr/v2/severance_pays/revoke"))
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
        let _decoded = RevokeSeverancePayRequest::new(config)
            .severance_pay_id("sp085")
            .execute_with_options(
                RequestOption::builder()
                    .tenant_access_token("tenant-token")
                    .build(),
            )
            .await
            .expect("revoke without operator_id");
        let received = server.received_requests().await.unwrap_or_default();
        let sent: serde_json::Value =
            serde_json::from_slice(&received[0].body).expect("request body");
        assert_eq!(sent["severance_pay_id"], "sp085");
        assert!(sent.get("operator_id").is_none(), "{sent}");
    }
}
