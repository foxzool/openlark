//! Pin 消息
//!
//! docPath: <https://open.feishu.cn/document/server-docs/im-v1/pin/create>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, validate_required,
};

use crate::{common::api_utils::serialize_params, endpoints::IM_V1_PINS};
// 单独平铺 import：Body/Response 定义在同目录 models.rs，供字段契约核对工具识别
use crate::im::v1::pin::models::{CreatePinBody, CreatePinResponse};

/// Pin 消息请求
///
///用于在群组中 Pin 一条消息，使其固定显示在聊天界面顶部。
///
/// # 字段说明
///
/// - `config`: 配置信息
///
/// # 示例
///
/// ```rust,ignore
/// let body = CreatePinBody::new("msg_xxx", "oc_xxx");
/// let request = CreatePinRequest::new(config)
///     .execute(body).await?;
/// ```
pub struct CreatePinRequest {
    config: Config,
}

impl CreatePinRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/server-docs/im-v1/pin/create>
    pub async fn execute(self, body: CreatePinBody) -> SDKResult<CreatePinResponse> {
        self.execute_with_options(body, openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        body: CreatePinBody,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<CreatePinResponse> {
        // === 必填字段验证 ===
        validate_required!(body.message_id, "message_id 不能为空");

        // url: POST:/open-apis/im/v1/pins
        let req: ApiRequest<CreatePinResponse> =
            ApiRequest::post(IM_V1_PINS).body(serialize_params(&body, "Pin 消息")?);

        Transport::request_typed(req, &self.config, Some(option), "Pin 消息").await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_create_pin_request_builder() {
        let config = Config::default();
        let request = CreatePinRequest::new(config);
        // Just verify the request can be created
        assert_eq!(request.config.app_id(), "");
    }

    #[test]
    fn test_create_pin_request_new() {
        let config = Config::default();
        let request = CreatePinRequest::new(config);
        // Verify the request struct is properly initialized
        assert_eq!(request.config.app_id(), "");
    }
}

#[cfg(test)]
mod offline_forty_first_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn offline_plain_config() -> Config {
        Config::builder().app_id("ci").app_secret("ci").build()
    }

    fn offline_mock_config(base: String) -> Config {
        Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(base)
            .enable_token_cache(false)
            .build()
    }

    fn pin_body() -> CreatePinBody {
        CreatePinBody {
            message_id: "om".into(),
        }
    }

    #[tokio::test]
    async fn offline_pin_create() {
        assert!(
            CreatePinRequest::new(offline_plain_config())
                .execute(CreatePinBody {
                    message_id: " ".into()
                })
                .await
                .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/im/v1/pins"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "pin": { "message_id": "om", "chat_id": "oc", "operator_id": "ou", "operator_id_type": "open_id", "create_time": "1" } }
            })))
            .mount(&server)
            .await;

        CreatePinRequest::new(offline_mock_config(server.uri()))
            .execute(pin_body())
            .await
            .expect("pin");
        CreatePinRequest::new(offline_mock_config(server.uri()))
            .execute_with_options(
                pin_body(),
                openlark_core::req_option::RequestOption::default(),
            )
            .await
            .expect("options");
    }
}
