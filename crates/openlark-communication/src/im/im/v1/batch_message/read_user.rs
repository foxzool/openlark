//! 查询批量消息推送和阅读人数
//!
//! docPath: <https://open.feishu.cn/document/server-docs/im-v1/batch_message/read_user>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, validate_required,
};

use crate::{
    endpoints::IM_V1_BATCH_MESSAGES, im::v1::batch_message::models::BatchMessageReadUserResponse,
};

/// 查询批量消息推送和阅读人数请求
///
/// 用于查询指定批量消息任务的推送和阅读人数统计信息。
///
/// # 字段说明
///
/// - `config`: 配置信息
/// - `batch_message_id`: 批量消息任务 ID，必填
///
/// # 示例
///
/// ```rust,ignore
/// let request = GetBatchMessageReadUserRequest::new(config)
///     .batch_message_id("batch_xxx")
///     .execute().await?;
/// ```
pub struct GetBatchMessageReadUserRequest {
    /// 配置信息。
    config: Config,
    /// 批量消息任务 ID。
    batch_message_id: String,
}

impl GetBatchMessageReadUserRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            batch_message_id: String::new(),
        }
    }

    /// 批量消息任务 ID（路径参数）
    pub fn batch_message_id(mut self, batch_message_id: impl Into<String>) -> Self {
        self.batch_message_id = batch_message_id.into();
        self
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/server-docs/im-v1/batch_message/read_user>
    pub async fn execute(self) -> SDKResult<BatchMessageReadUserResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<BatchMessageReadUserResponse> {
        // === 必填字段验证 ===
        validate_required!(self.batch_message_id, "batch_message_id 不能为空");

        // url: GET:/open-apis/im/v1/batch_messages/:batch_message_id/read_user
        let req: ApiRequest<BatchMessageReadUserResponse> = ApiRequest::get(format!(
            "{}/{}/read_user",
            IM_V1_BATCH_MESSAGES, self.batch_message_id
        ));

        Transport::request_typed(
            req,
            &self.config,
            Some(option),
            "查询批量消息推送和阅读人数",
        )
        .await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_get_batch_message_read_user_request_builder() {
        let config = Config::default();
        let request = GetBatchMessageReadUserRequest::new(config).batch_message_id("batch_xxx");
        assert_eq!(request.batch_message_id, "batch_xxx");
    }

    #[test]
    fn test_get_batch_message_read_user_request_default_values() {
        let config = Config::default();
        let request = GetBatchMessageReadUserRequest::new(config);
        assert_eq!(request.batch_message_id, "");
    }

    #[test]
    fn test_get_batch_message_read_user_request_with_different_ids() {
        let config = Config::default();
        let request1 =
            GetBatchMessageReadUserRequest::new(config.clone()).batch_message_id("batch_111");
        let request2 = GetBatchMessageReadUserRequest::new(config).batch_message_id("batch_222");
        assert_eq!(request1.batch_message_id, "batch_111");
        assert_eq!(request2.batch_message_id, "batch_222");
    }

    #[test]
    fn test_get_batch_message_read_user_request_chaining() {
        let config = Config::default();
        let request = GetBatchMessageReadUserRequest::new(config).batch_message_id("batch_xxx");
        assert_eq!(request.batch_message_id, "batch_xxx");
    }
}

#[cfg(test)]
mod offline_thirty_second_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_batch_message_read_user() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(
            GetBatchMessageReadUserRequest::new(config)
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/im/v1/batch_messages/b1/read_user"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "read_user": { "read_count": "1", "total_count": "2" } }
            })))
            .mount(&server).await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        GetBatchMessageReadUserRequest::new(config.clone())
            .batch_message_id("b1")
            .execute()
            .await
            .expect("read");
        GetBatchMessageReadUserRequest::new(config)
            .batch_message_id("b1")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
