//! 创建评论
//!
//! docPath: <https://open.feishu.cn/document/task-v2/comment/create>

use crate::common::{api_endpoints::TaskApiV2, api_utils::*};
use crate::v2::comment::models::{CreateCommentBody, CreateCommentResponse};
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    validate_required,
};
use std::sync::Arc;

/// 创建评论请求
#[derive(Debug, Clone)]
pub struct CreateCommentRequest {
    /// 配置信息
    config: Arc<Config>,
    /// 请求体
    body: CreateCommentBody,
    /// 用户 ID 类型
    user_id_type: Option<String>,
}

impl CreateCommentRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>, task_guid: String) -> Self {
        Self {
            config,
            body: CreateCommentBody {
                resource_type: Some("task".to_string()),
                resource_id: Some(task_guid),
                ..CreateCommentBody::default()
            },
            user_id_type: None,
        }
    }

    /// 设置评论内容（必填，最长 3000 个 UTF-8 字符）
    pub fn content(mut self, content: impl Into<String>) -> Self {
        self.body.content = content.into();
        self
    }

    /// 设置被回复评论的 ID。
    pub fn reply_to_comment_id(mut self, comment_id: impl Into<String>) -> Self {
        self.body.reply_to_comment_id = Some(comment_id.into());
        self
    }

    /// 设置资源类型。
    pub fn resource_type(mut self, resource_type: impl Into<String>) -> Self {
        self.body.resource_type = Some(resource_type.into());
        self
    }

    /// 设置资源 ID。
    pub fn resource_id(mut self, resource_id: impl Into<String>) -> Self {
        self.body.resource_id = Some(resource_id.into());
        self
    }

    /// 设置用户 ID 类型。
    pub fn user_id_type(mut self, user_id_type: impl Into<String>) -> Self {
        self.user_id_type = Some(user_id_type.into());
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<CreateCommentResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<CreateCommentResponse> {
        // 验证必填字段
        validate_required!(self.body.content.trim(), "评论内容不能为空");

        let api_endpoint = TaskApiV2::CommentCreate;
        let mut request = ApiRequest::<CreateCommentResponse>::post(api_endpoint.to_url());

        let request_body = &self.body;
        request = request.body(serialize_params(request_body, "创建评论")?);
        if let Some(user_id_type) = &self.user_id_type {
            request = request.query("user_id_type", user_id_type);
        }

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "创建评论",
        )
        .await
    }
}

impl ApiResponseTrait for CreateCommentResponse {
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
    fn test_create_comment_builder() {
        let config = Arc::new(
            openlark_core::config::Config::builder()
                .app_id("test")
                .app_secret("test")
                .build(),
        );

        let request =
            CreateCommentRequest::new(config, "task_123".to_string()).content("这是一条评论");

        assert_eq!(request.body.resource_id.as_deref(), Some("task_123"));
        assert_eq!(request.body.resource_type.as_deref(), Some("task"));
        assert_eq!(request.body.content, "这是一条评论");

        // content 必填，非 Option，序列化恒包含该字段
        let json = serde_json::to_value(&request.body).unwrap();
        assert_eq!(json["content"], "这是一条评论");
        assert_eq!(json["resource_id"], "task_123");
        assert_eq!(json["resource_type"], "task");
    }
}

#[cfg(test)]
mod offline_fourteenth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_create_comment_execute_and_validation() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/task/v2/comments"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "comment": { "id": "c1", "content": "评论" } }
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
        CreateCommentRequest::new(config.clone(), "task_1".into())
            .content("评论")
            .reply_to_comment_id("c0")
            .resource_type("task")
            .resource_id("task_1")
            .user_id_type("open_id")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("create options");
        CreateCommentRequest::new(config, "task_1".into())
            .content("评论")
            .execute()
            .await
            .expect("create execute");
        assert!(
            CreateCommentRequest::new(
                Arc::new(Config::builder().app_id("a").app_secret("b").build()),
                "task_1".into(),
            )
            .content(" ")
            .execute()
            .await
            .is_err()
        );
        assert_eq!(CreateCommentResponse::data_format(), ResponseFormat::Data);
    }
}
