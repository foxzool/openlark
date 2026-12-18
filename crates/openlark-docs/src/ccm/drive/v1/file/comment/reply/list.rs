//! 获取回复信息
//!
//! 获取指定评论的所有回复列表。
//!
//! ## 功能说明
//! - 获取评论下的所有回复
//! - 支持分页查询
//!
//! ## 字段说明
//! - `file_token`: 文件 token，标识文档
//! - `comment_id`: 评论 ID，标识评论
//! - `file_type`: 文件类型，如 docx、sheet、bitable 等
//! - `page_size`: 分页大小，1~100
//! - `page_token`: 分页标记
//! - `user_id_type`: 用户 ID 类型，默认为 open_id
//!
//! ## 使用示例
//! ```ignore
//! let request = ListCommentReplyRequest::new("file_token", "comment_123", "docx")
//!     .page_size(20)
//!     .page_token("token");
//! let response = list_comment_reply(request, &config, None).await?;
//! ```
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/CommentAPI/list-2>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
};

use serde::{Deserialize, Serialize};

use crate::common::api_endpoints::DriveApi;

use super::models::ReplyInfo;

/// 获取评论回复列表请求。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListCommentReplyRequest {
    /// 文件 token。
    pub file_token: String,

    /// 评论 ID。
    pub comment_id: String,

    /// 云文档类型（必填）
    pub file_type: String,

    /// 分页标记。
    pub page_token: Option<String>,

    /// 分页大小。
    pub page_size: Option<i32>,

    /// 用户 ID 类型。
    pub user_id_type: Option<String>,
}

impl ListCommentReplyRequest {
    /// 创建新的回复列表请求。
    pub fn new(
        file_token: impl Into<String>,

        comment_id: impl Into<String>,

        file_type: impl Into<String>,
    ) -> Self {
        Self {
            file_token: file_token.into(),

            comment_id: comment_id.into(),

            file_type: file_type.into(),

            page_token: None,

            page_size: None,

            user_id_type: None,
        }
    }

    /// 设置分页标记。
    pub fn page_token(mut self, page_token: impl Into<String>) -> Self {
        self.page_token = Some(page_token.into());

        self
    }

    /// 设置分页大小。
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);

        self
    }

    /// 设置用户 ID 类型。
    pub fn user_id_type(mut self, user_id_type: impl Into<String>) -> Self {
        self.user_id_type = Some(user_id_type.into());

        self
    }
}

/// 获取评论回复列表响应 data。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListCommentReplyResponse {
    /// 回复列表。
    #[serde(default)]
    pub items: Vec<ReplyInfo>,

    /// 下一页分页标记。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,

    /// 是否还有更多数据。
    pub has_more: bool,
}

impl ApiResponseTrait for ListCommentReplyResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 获取指定评论的回复列表。
pub async fn list_comment_reply(
    request: ListCommentReplyRequest,

    config: &Config,

    option: Option<openlark_core::req_option::RequestOption>,
) -> SDKResult<ListCommentReplyResponse> {
    // ========== 参数校验 ==========

    if request.file_token.trim().is_empty() {
        return Err(openlark_core::error::validation_error(
            "file_token",
            "file_token 不能为空",
        ));
    }

    if request.comment_id.trim().is_empty() {
        return Err(openlark_core::error::validation_error(
            "comment_id",
            "comment_id 不能为空",
        ));
    }

    if request.file_type.trim().is_empty() {
        return Err(openlark_core::error::validation_error(
            "file_type",
            "file_type 不能为空",
        ));
    }

    super::super::validate_comment_file_type_for_list_like(&request.file_type)?;

    if let Some(page_size) = request.page_size
        && !(1..=100).contains(&page_size)
    {
        return Err(openlark_core::error::validation_error(
            "page_size",
            "page_size 必须在 1~100 之间",
        ));
    }

    // ========== 构建 API 请求 ==========

    let api_endpoint =
        DriveApi::ListCommentReplies(request.file_token.clone(), request.comment_id.clone());

    let mut api_request: ApiRequest<ListCommentReplyResponse> = api_endpoint.to_request();

    api_request = api_request.query("file_type", &request.file_type);

    if let Some(token) = &request.page_token {
        api_request = api_request.query("page_token", token);
    }

    if let Some(size) = request.page_size {
        api_request = api_request.query("page_size", &size.to_string());
    }

    if let Some(user_id_type) = &request.user_id_type {
        api_request = api_request.query("user_id_type", user_id_type);
    }

    // ========== 发送请求并返回响应 ==========
    Transport::request_typed(api_request, config, option, "获取回复信息").await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_list_comment_reply_request_builder() {
        let request = ListCommentReplyRequest::new("file_token", "comment_123", "docx");

        assert_eq!(request.file_token, "file_token");
        assert_eq!(request.comment_id, "comment_123");
        assert_eq!(request.file_type, "docx");
        assert!(request.page_size.is_none());
        assert!(request.page_token.is_none());
    }

    #[test]
    fn test_list_comment_reply_request_with_params() {
        let request = ListCommentReplyRequest::new("file_token", "comment_123", "docx")
            .page_size(20)
            .page_token("next_page_token")
            .user_id_type("union_id");

        assert_eq!(request.page_size, Some(20));
        assert_eq!(request.page_token, Some("next_page_token".to_string()));
        assert_eq!(request.user_id_type, Some("union_id".to_string()));
    }

    #[test]
    fn test_list_comment_reply_request_empty_fields() {
        let request = ListCommentReplyRequest::new("", "comment_123", "docx");
        assert!(request.file_token.is_empty());

        let request2 = ListCommentReplyRequest::new("token", "", "docx");
        assert!(request2.comment_id.is_empty());

        let request3 = ListCommentReplyRequest::new("token", "comment_123", "");
        assert!(request3.file_type.is_empty());
    }

    #[test]
    fn test_response_trait() {
        assert_eq!(
            ListCommentReplyResponse::data_format(),
            ResponseFormat::Data
        );
    }
}

#[cfg(test)]
mod offline_thirteenth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_list_comment_reply_execute_and_validation() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(
                "/open-apis/drive/v1/files/file_token/comments/c1/replies",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "items": [], "has_more": false }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        list_comment_reply(
            ListCommentReplyRequest::new("file_token", "c1", "docx")
                .page_size(20)
                .page_token("tok")
                .user_id_type("open_id"),
            &config,
            Some(openlark_core::req_option::RequestOption::default()),
        )
        .await
        .expect("list replies");
        list_comment_reply(
            ListCommentReplyRequest::new("file_token", "c1", "docx"),
            &config,
            None,
        )
        .await
        .expect("list replies plain");
        let blank = Config::builder().app_id("a").app_secret("b").build();
        for request in [
            ListCommentReplyRequest::new(" ", "c1", "docx"),
            ListCommentReplyRequest::new("file_token", " ", "docx"),
            ListCommentReplyRequest::new("file_token", "c1", " "),
            ListCommentReplyRequest::new("file_token", "c1", "docx").page_size(0),
            ListCommentReplyRequest::new("file_token", "c1", "docx").page_size(101),
        ] {
            assert!(list_comment_reply(request, &blank, None).await.is_err());
        }
    }
}
