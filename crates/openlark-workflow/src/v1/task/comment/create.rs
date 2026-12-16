//! 创建任务评论（v1）
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/task-v1/taskcomment/create>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    validate_required,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// 创建任务评论请求体（v1）
#[derive(Debug, Clone, Serialize, Default)]
/// 创建任务评论请求体。
pub struct CreateTaskCommentBodyV1 {
    /// 评论内容
    pub content: String,

    /// 富文本评论内容（优先使用；与 content 同时存在时只使用富文本评论内容）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rich_content: Option<String>,

    /// 评论创建的时间戳（毫秒，用于展示；官方注明创建时不用填写）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub create_milli_time: Option<String>,

    /// 父评论 ID（回复评论时使用）
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 父评论 ID。
    pub parent_id: Option<String>,
}

/// 创建任务评论响应（v1）
#[derive(Debug, Clone, Deserialize)]
/// 创建任务评论响应。
pub struct CreateTaskCommentResponseV1 {
    /// 评论 ID
    pub comment_id: String,
}

/// 创建任务评论请求（v1）
#[derive(Debug, Clone)]
/// 创建任务评论请求构建器。
pub struct CreateTaskCommentRequestV1 {
    config: Arc<Config>,
    task_id: String,
    body: CreateTaskCommentBodyV1,
}

impl CreateTaskCommentRequestV1 {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>, task_id: impl Into<String>) -> Self {
        Self {
            config,
            task_id: task_id.into(),
            body: CreateTaskCommentBodyV1::default(),
        }
    }

    /// 设置评论内容
    pub fn content(mut self, content: impl Into<String>) -> Self {
        self.body.content = content.into();
        self
    }

    /// 设置富文本评论内容（优先使用；与 content 同时存在时只使用富文本评论内容）
    pub fn rich_content(mut self, rich_content: impl Into<String>) -> Self {
        self.body.rich_content = Some(rich_content.into());
        self
    }

    /// 设置父评论 ID（回复评论时使用）
    pub fn parent_id(mut self, parent_id: impl Into<String>) -> Self {
        self.body.parent_id = Some(parent_id.into());
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<CreateTaskCommentResponseV1> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<CreateTaskCommentResponseV1> {
        validate_required!(self.body.content.trim(), "评论内容不能为空");

        let api_endpoint =
            crate::common::api_endpoints::TaskApiV1::TaskCommentCreate(self.task_id.clone());
        let mut request = ApiRequest::<CreateTaskCommentResponseV1>::post(api_endpoint.to_url());

        let body_json = serde_json::to_value(&self.body).map_err(|e| {
            openlark_core::error::validation_error("序列化请求体失败", e.to_string().as_str())
        })?;

        request = request.body(body_json);

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "响应数据为空",
        )
        .await
    }
}

impl ApiResponseTrait for CreateTaskCommentResponseV1 {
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
    fn test_create_task_comment_v1_builder() {
        let config = Arc::new(
            openlark_core::config::Config::builder()
                .app_id("test")
                .app_secret("test")
                .build(),
        );

        let request = CreateTaskCommentRequestV1::new(config.clone(), "task_123")
            .content("这是一条评论")
            .rich_content("举杯邀明月，对影成三人<at id=7058204817822318612></at>")
            .parent_id("comment_parent");

        assert_eq!(request.body.content, "这是一条评论");
        assert_eq!(
            request.body.rich_content,
            Some("举杯邀明月，对影成三人<at id=7058204817822318612></at>".to_string())
        );
        assert_eq!(request.body.parent_id, Some("comment_parent".to_string()));
    }

    #[test]
    fn test_task_comment_create_v1_url() {
        let endpoint =
            crate::common::api_endpoints::TaskApiV1::TaskCommentCreate("task_123".to_string());
        assert_eq!(
            endpoint.to_url(),
            "/open-apis/task/v1/tasks/task_123/comments"
        );
    }
}

#[cfg(test)]
mod offline_twenty_fifth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_task_comment_create() {
        let config = Arc::new(Config::builder().app_id("ci").app_secret("ci").build());
        assert!(
            CreateTaskCommentRequestV1::new(config, "task_123")
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/task/v1/tasks/task_123/comments"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "comment_id": "c1" }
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
        CreateTaskCommentRequestV1::new(config.clone(), "task_123")
            .content("hi")
            .rich_content("rich")
            .parent_id("p1")
            .execute()
            .await
            .expect("create");
        CreateTaskCommentRequestV1::new(config, "task_123")
            .content("hi")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("create options");
        assert_eq!(
            CreateTaskCommentResponseV1::data_format(),
            ResponseFormat::Data
        );
    }
}
