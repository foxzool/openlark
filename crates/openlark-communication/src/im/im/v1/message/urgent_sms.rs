//! 发送短信加急
//!
//! docPath: <https://open.feishu.cn/document/server-docs/im-v1/buzz-messages/urgent_sms>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    error,
    http::Transport,
    validate_required, validate_required_list,
};
use serde::{Deserialize, Serialize};

use crate::{
    common::api_utils::serialize_params, endpoints::IM_V1_MESSAGES,
    im::v1::message::models::UserIdType,
};

/// 发送短信加急请求体
///
/// # 字段说明
///
/// - `user_id_list`: 用户 ID 列表，必填，至少包含 1 项
///
/// # 示例
///
/// ```rust,ignore
/// let body = UrgentSmsBody::new()
///     .user_id_list(vec!["ou_xxx".to_string()]);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UrgentSmsBody {
    /// 需要接收短信加急的用户 ID 列表。
    pub user_id_list: Vec<String>,
}

impl Default for UrgentSmsBody {
    fn default() -> Self {
        Self::new()
    }
}

impl UrgentSmsBody {
    /// 创建空的请求体构建器。
    pub fn new() -> Self {
        Self {
            user_id_list: Vec::new(),
        }
    }

    /// 设置接收短信加急的用户列表。
    pub fn user_id_list(mut self, user_id_list: Vec<String>) -> Self {
        self.user_id_list = user_id_list;
        self
    }
}

/// 发送短信加急响应 data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UrgentSmsResponse {
    /// 无法发送短信加急的用户 ID 列表。
    #[serde(default)]
    pub invalid_user_id_list: Vec<String>,
}

impl ApiResponseTrait for UrgentSmsResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 发送短信加急请求
///
/// 用于对指定消息发送短信加急通知。
///
/// # 字段说明
///
/// - `config`: 配置信息
/// - `message_id`: 待加急的消息 ID，必填
/// - `user_id_type`: 用户 ID 类型，必填
///
/// # 示例
///
/// ```rust,ignore
/// let body = UrgentSmsBody::new()
///     .user_id_list(vec!["ou_xxx".to_string()]);
/// let request = UrgentSmsRequest::new(config)
///     .message_id("msg_xxx")
///     .user_id_type(UserIdType::OpenId)
///     .execute(body).await?;
/// ```
pub struct UrgentSmsRequest {
    config: Config,
    message_id: String,
    user_id_type: Option<UserIdType>,
}

impl UrgentSmsRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            message_id: String::new(),
            user_id_type: None,
        }
    }

    /// 待加急的消息 ID（路径参数）
    pub fn message_id(mut self, message_id: impl Into<String>) -> Self {
        self.message_id = message_id.into();
        self
    }

    /// 用户 ID 类型（查询参数，必填）
    pub fn user_id_type(mut self, user_id_type: UserIdType) -> Self {
        self.user_id_type = Some(user_id_type);
        self
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/server-docs/im-v1/buzz-messages/urgent_sms>
    pub async fn execute(self, body: UrgentSmsBody) -> SDKResult<UrgentSmsResponse> {
        self.execute_with_options(body, openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        body: UrgentSmsBody,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<UrgentSmsResponse> {
        // === 必填字段验证 ===
        validate_required!(self.message_id, "message_id 不能为空");
        validate_required_list!(
            body.user_id_list,
            200,
            "user_id_list 不能为空且不能超过 200 个"
        );
        let user_id_type = self.user_id_type.ok_or_else(|| {
            error::validation_error(
                "user_id_type 不能为空".to_string(),
                "发送短信加急需要指定 user_id_type".to_string(),
            )
        })?;

        // url: PATCH:/open-apis/im/v1/messages/:message_id/urgent_sms
        let req: ApiRequest<UrgentSmsResponse> =
            ApiRequest::patch(format!("{}/{}/urgent_sms", IM_V1_MESSAGES, self.message_id))
                .query("user_id_type", user_id_type.as_str())
                .body(serialize_params(&body, "发送短信加急")?);

        Transport::request_typed(req, &self.config, Some(option), "发送短信加急").await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_urgent_sms_body_builder() {
        let body =
            UrgentSmsBody::new().user_id_list(vec!["ou_xxx".to_string(), "ou_yyy".to_string()]);
        assert_eq!(body.user_id_list.len(), 2);
    }

    #[test]
    fn test_urgent_sms_body_default() {
        let body = UrgentSmsBody::new();
        assert!(body.user_id_list.is_empty());
    }

    #[test]
    fn test_urgent_sms_request_builder() {
        let config = Config::default();
        let request = UrgentSmsRequest::new(config)
            .message_id("msg_xxx")
            .user_id_type(UserIdType::OpenId);
        assert_eq!(request.message_id, "msg_xxx");
        assert_eq!(request.user_id_type, Some(UserIdType::OpenId));
    }

    #[test]
    fn test_urgent_sms_request_default_values() {
        let config = Config::default();
        let request = UrgentSmsRequest::new(config);
        assert_eq!(request.message_id, "");
        assert!(request.user_id_type.is_none());
    }

    #[test]
    fn test_urgent_sms_request_with_different_user_id_types() {
        let config = Config::default();
        let request1 = UrgentSmsRequest::new(config.clone()).user_id_type(UserIdType::UserId);
        let request2 = UrgentSmsRequest::new(config).user_id_type(UserIdType::OpenId);
        assert_eq!(request1.user_id_type, Some(UserIdType::UserId));
        assert_eq!(request2.user_id_type, Some(UserIdType::OpenId));
    }
}

#[cfg(test)]
mod offline_twentieth_unit {
    use super::*;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_urgent_sms_execute_and_validation() {
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .build();
        assert!(
            UrgentSmsRequest::new(config.clone())
                .execute(UrgentSmsBody::new().user_id_list(vec!["ou_1".to_string()]))
                .await
                .is_err()
        );
        assert!(
            UrgentSmsRequest::new(config.clone())
                .message_id("msg_1")
                .execute(UrgentSmsBody::new())
                .await
                .is_err()
        );
        assert!(
            UrgentSmsRequest::new(config)
                .message_id("msg_1")
                .execute(UrgentSmsBody::new().user_id_list(vec!["ou_1".to_string()]))
                .await
                .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("PATCH"))
            .and(path_regex(r"^/open-apis/im/v1/messages/msg_1/urgent_sms"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "invalid_user_id_list": [] }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        UrgentSmsRequest::new(config.clone())
            .message_id("msg_1")
            .user_id_type(UserIdType::OpenId)
            .execute(UrgentSmsBody::new().user_id_list(vec!["ou_1".to_string()]))
            .await
            .expect("sms");
        UrgentSmsRequest::new(config)
            .message_id("msg_1")
            .user_id_type(UserIdType::OpenId)
            .execute_with_options(
                UrgentSmsBody::new().user_id_list(vec!["ou_1".to_string()]),
                openlark_core::req_option::RequestOption::default(),
            )
            .await
            .expect("sms options");
        let _ = UrgentSmsBody::default();
        assert_eq!(UrgentSmsResponse::data_format(), ResponseFormat::Data);
    }

    #[tokio::test]
    async fn unit63_over_limit_list_is_rejected() {
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .build();
        let err = UrgentSmsRequest::new(config)
            .message_id("msg_63")
            .user_id_type(UserIdType::OpenId)
            .execute(
                UrgentSmsBody::new().user_id_list((0..201).map(|i| format!("ou_{i}")).collect()),
            )
            .await
            .expect_err("over limit");
        assert!(err.to_string().contains("user_id_list"), "{err}");
    }
}
