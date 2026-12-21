//! 获取评论详情
//!
//! docPath: <https://open.feishu.cn/document/task-v2/comment/get>

use crate::common::api_endpoints::TaskApiV2;
use crate::v2::comment::models::GetCommentResponse;
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    validate_required,
};
use std::sync::Arc;

/// 获取评论请求
#[derive(Debug, Clone)]
pub struct GetCommentRequest {
    /// 配置信息
    config: Arc<Config>,
    /// 评论 GUID
    comment_guid: String,
    /// 用户 ID 类型
    user_id_type: Option<String>,
}

impl GetCommentRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>, comment_guid: String) -> Self {
        Self {
            config,
            comment_guid,
            user_id_type: None,
        }
    }

    /// 设置用户 ID 类型。
    pub fn user_id_type(mut self, user_id_type: impl Into<String>) -> Self {
        self.user_id_type = Some(user_id_type.into());
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<GetCommentResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<GetCommentResponse> {
        // 验证必填字段
        validate_required!(self.comment_guid.trim(), "评论GUID不能为空");

        let api_endpoint = TaskApiV2::CommentGet(self.comment_guid.clone());
        let mut request = ApiRequest::<GetCommentResponse>::get(api_endpoint.to_url());
        if let Some(user_id_type) = &self.user_id_type {
            request = request.query("user_id_type", user_id_type);
        }

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "获取评论",
        )
        .await
    }
}

impl ApiResponseTrait for GetCommentResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use std::sync::Arc;

    use super::*;

    #[test]
    fn test_get_comment_request() {
        let config = openlark_core::config::Config::builder()
            .app_id("test")
            .app_secret("test")
            .build();

        let request = GetCommentRequest::new(Arc::new(config), "comment_456".to_string());

        assert_eq!(request.comment_guid, "comment_456");
    }
}

#[cfg(test)]
mod offline_twenty_fourth_unit {
    use super::*;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_comment_get_execute_and_validation() {
        let config = Arc::new(
            Config::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .build(),
        );
        assert!(
            GetCommentRequest::new(config, "  ".into())
                .execute()
                .await
                .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path_regex(r"^/open-apis/task/v2/comments/c1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "comment": { "id": "c1", "content": "ok" } }
            })))
            .mount(&server)
            .await;
        let config = Arc::new(
            Config::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .base_url(server.uri())
                .enable_token_cache(false)
                .build(),
        );
        GetCommentRequest::new(config.clone(), "c1".into())
            .user_id_type("open_id")
            .execute()
            .await
            .expect("get");
        GetCommentRequest::new(config, "c1".into())
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("get options");
        assert_eq!(GetCommentResponse::data_format(), ResponseFormat::Data);
    }
}
