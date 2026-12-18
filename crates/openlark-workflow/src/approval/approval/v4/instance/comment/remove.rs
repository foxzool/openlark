//! 清空评论（v4）
//!
//! docPath: <https://open.feishu.cn/document/server-docs/approval-v4/instance-comment/remove>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    validate_required,
};
use serde::Deserialize;
use std::sync::Arc;

/// 清空评论响应（v4）
#[derive(Debug, Clone, Deserialize)]
pub struct RemoveInstanceCommentResponseV4 {
    /// 是否成功
    pub success: bool,
}

/// 清空评论请求（v4）
#[derive(Debug, Clone)]
pub struct RemoveInstanceCommentRequestV4 {
    config: Arc<Config>,
    instance_id: String,
}

impl RemoveInstanceCommentRequestV4 {
    /// 创建请求实例。
    pub fn new(config: Arc<Config>, instance_id: impl Into<String>) -> Self {
        Self {
            config,
            instance_id: instance_id.into(),
        }
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<RemoveInstanceCommentResponseV4> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<RemoveInstanceCommentResponseV4> {
        validate_required!(self.instance_id.trim(), "审批实例 ID 不能为空");

        let url = format!(
            "/open-apis/approval/v4/instances/{}/comments/remove",
            self.instance_id
        );
        let request = ApiRequest::<RemoveInstanceCommentResponseV4>::post(url);

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "响应数据为空",
        )
        .await
    }
}

impl ApiResponseTrait for RemoveInstanceCommentResponseV4 {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn test_instance_comment_remove_v4_url() {
        let request = RemoveInstanceCommentRequestV4::new(
            Arc::new(
                openlark_core::config::Config::builder()
                    .app_id("test_app_id")
                    .app_secret("test_app_secret")
                    .build(),
            ),
            "test_instance_id".to_string(),
        );
        // Just verify it doesn't panic
        let _ = request.clone();
    }
}

#[cfg(test)]
mod offline_thirtieth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_instance_comment_remove() {
        let local = Arc::new(Config::builder().app_id("ci").app_secret("ci").build());
        assert!(
            RemoveInstanceCommentRequestV4::new(local, " ")
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/approval/v4/instances/i1/comments/remove"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "success": true }
            })))
            .mount(&server)
            .await;
        let config = Arc::new(
            Config::builder()
                .app_id("ci")
                .app_secret("ci")
                .base_url(server.uri())
                .enable_token_cache(false)
                .build(),
        );
        RemoveInstanceCommentRequestV4::new(config.clone(), "i1")
            .execute()
            .await
            .expect("remove");
        RemoveInstanceCommentRequestV4::new(config, "i1")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
