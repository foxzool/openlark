//! 移除 Pin 消息
//!
//! docPath: <https://open.feishu.cn/document/server-docs/im-v1/pin/delete>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, validate_required,
};

use crate::{common::models::EmptyData, endpoints::IM_V1_PINS};

/// 移除 Pin 消息请求
///
/// 用于移除群组中的 Pin 消息。
///
/// # 字段说明
///
/// - `config`: 配置信息
/// - `message_id`: 消息 ID，必填
///
/// # 示例
///
/// ```rust,ignore
/// let request = DeletePinRequest::new(config)
///     .message_id("msg_xxx")
///     .execute().await?;
/// ```
pub struct DeletePinRequest {
    config: Config,
    message_id: String,
}

impl DeletePinRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            message_id: String::new(),
        }
    }

    /// 消息 ID（路径参数）
    pub fn message_id(mut self, message_id: impl Into<String>) -> Self {
        self.message_id = message_id.into();
        self
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/server-docs/im-v1/pin/delete>
    pub async fn execute(self) -> SDKResult<EmptyData> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<EmptyData> {
        // === 必填字段验证 ===
        validate_required!(self.message_id, "message_id 不能为空");

        // url: DELETE:/open-apis/im/v1/pins/:message_id
        let req: ApiRequest<EmptyData> =
            ApiRequest::delete(format!("{}/{}", IM_V1_PINS, self.message_id));

        Transport::request_typed(req, &self.config, Some(option), "移除 Pin 消息").await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_delete_pin_request_builder() {
        let config = Config::default();
        let request = DeletePinRequest::new(config).message_id("msg_xxx");
        assert_eq!(request.message_id, "msg_xxx");
    }

    #[test]
    fn test_delete_pin_request_default_values() {
        let config = Config::default();
        let request = DeletePinRequest::new(config);
        assert_eq!(request.message_id, "");
    }

    #[test]
    fn test_delete_pin_request_with_different_ids() {
        let config = Config::default();
        let request1 = DeletePinRequest::new(config.clone()).message_id("msg_111");
        let request2 = DeletePinRequest::new(config).message_id("msg_222");
        assert_eq!(request1.message_id, "msg_111");
        assert_eq!(request2.message_id, "msg_222");
    }
}

#[cfg(test)]
mod offline_forty_second_unit {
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
    async fn offline_delete_remaining() {
        assert!(
            DeletePinRequest::new(offline_plain_config())
                .execute()
                .await
                .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path("/open-apis/im/v1/pins/om_42"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { }
            })))
            .mount(&server)
            .await;

        DeletePinRequest::new(offline_mock_config(server.uri()))
            .message_id("om_42")
            .execute()
            .await
            .expect("delete");
        DeletePinRequest::new(offline_mock_config(server.uri()))
            .message_id("om_42")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
