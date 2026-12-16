//! 删除会话
//!
//! docPath: <https://open.feishu.cn/document/aily-v1/aily_session/delete>

use crate::endpoints::AILY_V1_SESSION;
use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, validate_required,
};

/// 删除会话请求
///
/// 用于删除指定的 Aily AI 会话。
///
/// # 字段说明
///
/// - `config`: 配置信息
/// - `aily_session_id`: 会话 ID，必填
///
/// # 示例
///
/// ```rust,ignore
/// let request = DeleteSessionRequest::new(config)
///     .aily_session_id("session_xxx")
///     .execute().await?;
/// ```
pub struct DeleteSessionRequest {
    config: Config,
    aily_session_id: String,
}

impl DeleteSessionRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            aily_session_id: String::new(),
        }
    }

    /// 会话 ID（路径参数）
    pub fn aily_session_id(mut self, aily_session_id: impl Into<String>) -> Self {
        self.aily_session_id = aily_session_id.into();
        self
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/aily-v1/aily_session/delete>
    pub async fn execute(self) -> SDKResult<serde_json::Value> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<serde_json::Value> {
        // === 必填字段验证 ===
        validate_required!(self.aily_session_id, "aily_session_id 不能为空");

        let url = AILY_V1_SESSION.replace("{session_id}", &self.aily_session_id);
        let req: ApiRequest<()> = ApiRequest::delete(&url);

        Transport::request_typed(req, &self.config, Some(option), "删除会话").await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_delete_session_request_builder() {
        let config = Config::default();
        let request = DeleteSessionRequest::new(config).aily_session_id("session_xxx");
        assert_eq!(request.aily_session_id, "session_xxx");
    }

    #[test]
    fn test_delete_session_request_default_values() {
        let config = Config::default();
        let request = DeleteSessionRequest::new(config);
        assert_eq!(request.aily_session_id, "");
    }

    #[test]
    fn test_delete_session_request_with_multiple_ids() {
        let config = Config::default();
        let request1 = DeleteSessionRequest::new(config.clone()).aily_session_id("session_111");
        let request2 = DeleteSessionRequest::new(config).aily_session_id("session_222");
        assert_eq!(request1.aily_session_id, "session_111");
        assert_eq!(request2.aily_session_id, "session_222");
    }

    #[test]
    fn test_delete_session_request_url_construction() {
        use crate::endpoints::aily::AILY_V1_SESSION;
        let url = AILY_V1_SESSION.replace("{session_id}", "sess_1");
        assert_eq!(url, "/open-apis/aily/v1/sessions/sess_1");
        assert!(
            !url.contains("{session_id}"),
            "URL should not contain unreplaced placeholder"
        );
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

    #[tokio::test]
    async fn offline_aily_session_delete() {
        assert!(
            DeleteSessionRequest::new(offline_plain_config())
                .execute()
                .await
                .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path("/open-apis/aily/v1/sessions/sess1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;

        DeleteSessionRequest::new(offline_mock_config(server.uri()))
            .aily_session_id("sess1")
            .execute()
            .await
            .expect("delete");
        DeleteSessionRequest::new(offline_mock_config(server.uri()))
            .aily_session_id("sess1")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
