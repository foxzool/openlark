//! 取消运行
//!
//! docPath: <https://open.feishu.cn/document/aily-v1/aily_session-run/cancel>

use crate::endpoints::AILY_V1_RUN_CANCEL;
use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, validate_required,
};

/// 取消运行请求
///
/// 用于取消正在运行中的任务。
///
/// # 字段说明
///
/// - `config`: 配置信息
/// - `aily_session_id`: 会话 ID，必填
/// - `run_id`: 运行 ID，必填
///
/// # 示例
///
/// ```rust,ignore
/// let request = CancelRunRequest::new(config)
///     .aily_session_id("session_xxx")
///     .run_id("run_xxx")
///     .execute().await?;
/// ```
pub struct CancelRunRequest {
    config: Config,
    aily_session_id: String,
    run_id: String,
}

impl CancelRunRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            aily_session_id: String::new(),
            run_id: String::new(),
        }
    }

    /// 会话 ID（路径参数）
    pub fn aily_session_id(mut self, aily_session_id: impl Into<String>) -> Self {
        self.aily_session_id = aily_session_id.into();
        self
    }

    /// 运行 ID（路径参数）
    pub fn run_id(mut self, run_id: impl Into<String>) -> Self {
        self.run_id = run_id.into();
        self
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/aily-v1/aily_session-run/cancel>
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
        validate_required!(self.run_id, "run_id 不能为空");

        let url = AILY_V1_RUN_CANCEL
            .replace("{session_id}", &self.aily_session_id)
            .replace("{run_id}", &self.run_id);
        let req: ApiRequest<serde_json::Value> = ApiRequest::post(&url);

        Transport::request_typed(req, &self.config, Some(option), "取消运行").await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_cancel_run_request_builder() {
        let config = Config::default();
        let request = CancelRunRequest::new(config)
            .aily_session_id("session_xxx")
            .run_id("run_xxx");
        assert_eq!(request.aily_session_id, "session_xxx");
        assert_eq!(request.run_id, "run_xxx");
    }

    #[test]
    fn test_cancel_run_request_default_values() {
        let config = Config::default();
        let request = CancelRunRequest::new(config);
        assert_eq!(request.aily_session_id, "");
        assert_eq!(request.run_id, "");
    }

    #[test]
    fn test_cancel_run_request_with_session_id_only() {
        let config = Config::default();
        let request = CancelRunRequest::new(config).aily_session_id("session_123");
        assert_eq!(request.aily_session_id, "session_123");
        assert_eq!(request.run_id, "");
    }

    #[test]
    fn test_cancel_run_request_url_construction() {
        use crate::endpoints::aily::AILY_V1_RUN_CANCEL;
        let url = AILY_V1_RUN_CANCEL
            .replace("{session_id}", "sess_1")
            .replace("{run_id}", "run_1");
        assert_eq!(url, "/open-apis/aily/v1/sessions/sess_1/runs/run_1/cancel");
        assert!(
            !url.contains("{session_id}"),
            "URL should not contain unreplaced session_id"
        );
        assert!(
            !url.contains("{run_id}"),
            "URL should not contain unreplaced run_id"
        );
    }

    #[test]
    fn test_cancel_run_request_chaining() {
        let config = Config::default();
        let request = CancelRunRequest::new(config)
            .aily_session_id("session_xxx")
            .run_id("run_xxx");
        assert_eq!(request.aily_session_id, "session_xxx");
        assert_eq!(request.run_id, "run_xxx");
    }
}

#[cfg(test)]
mod offline_thirty_eighth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_aily_run_cancel() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(CancelRunRequest::new(config).execute().await.is_err());
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/aily/v1/sessions/sess1/runs/run1/cancel"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "ok": true }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        CancelRunRequest::new(config.clone())
            .aily_session_id("sess1")
            .run_id("run1")
            .execute()
            .await
            .expect("cancel");
        CancelRunRequest::new(config)
            .aily_session_id("sess1")
            .run_id("run1")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
