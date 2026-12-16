//! 删除回复
//!
//! 删除指定评论的某条回复。
//!
//! ## 功能说明
//! - 删除评论的单条回复
//! - 删除后无法恢复
//!
//! ## 字段说明
//! - `file_token`: 文件 token，标识文档
//! - `comment_id`: 评论 ID，标识评论
//! - `reply_id`: 回复 ID，标识要删除的回复
//! - `file_type`: 文件类型，如 docx、sheet、bitable 等
//!
//! ## 使用示例
//! ```ignore
//! let request = DeleteCommentReplyRequest::new("file_token", "comment_123", "reply_456", "docx");
//! delete_comment_reply(request, &config, None).await?;
//! ```
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/CommentAPI/delete>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
};

use serde::{Deserialize, Serialize};

use crate::common::api_endpoints::DriveApi;

/// 删除回复请求。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteCommentReplyRequest {
    /// 文件 token。
    pub file_token: String,

    /// 评论 ID。
    pub comment_id: String,

    /// 回复 ID。
    pub reply_id: String,

    /// 云文档类型（必填）
    pub file_type: String,
}

impl DeleteCommentReplyRequest {
    /// 创建新的回复删除请求。
    pub fn new(
        file_token: impl Into<String>,

        comment_id: impl Into<String>,

        reply_id: impl Into<String>,

        file_type: impl Into<String>,
    ) -> Self {
        Self {
            file_token: file_token.into(),

            comment_id: comment_id.into(),

            reply_id: reply_id.into(),

            file_type: file_type.into(),
        }
    }
}

/// 删除回复响应 data。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteCommentReplyResponse {}

impl ApiResponseTrait for DeleteCommentReplyResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 删除指定评论下的回复。
pub async fn delete_comment_reply(
    request: DeleteCommentReplyRequest,

    config: &Config,

    option: Option<openlark_core::req_option::RequestOption>,
) -> SDKResult<DeleteCommentReplyResponse> {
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

    if request.reply_id.trim().is_empty() {
        return Err(openlark_core::error::validation_error(
            "reply_id",
            "reply_id 不能为空",
        ));
    }

    if request.file_type.trim().is_empty() {
        return Err(openlark_core::error::validation_error(
            "file_type",
            "file_type 不能为空",
        ));
    }

    super::super::validate_comment_file_type_for_list_like(&request.file_type)?;

    // ========== 构建 API 请求 ==========

    let api_endpoint = DriveApi::DeleteCommentReply(
        request.file_token.clone(),
        request.comment_id.clone(),
        request.reply_id.clone(),
    );

    let mut api_request: ApiRequest<DeleteCommentReplyResponse> = api_endpoint.to_request();

    api_request = api_request.query("file_type", &request.file_type);

    // ========== 发送请求并返回响应 ==========
    Transport::request_typed(api_request, config, option, "删除回复").await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_delete_comment_reply_request_builder() {
        let request =
            DeleteCommentReplyRequest::new("file_token", "comment_123", "reply_456", "docx");

        assert_eq!(request.file_token, "file_token");
        assert_eq!(request.comment_id, "comment_123");
        assert_eq!(request.reply_id, "reply_456");
        assert_eq!(request.file_type, "docx");
    }

    #[test]
    fn test_delete_comment_reply_request_empty_fields() {
        let request = DeleteCommentReplyRequest::new("", "comment_123", "reply_456", "docx");
        assert!(request.file_token.is_empty());

        let request2 = DeleteCommentReplyRequest::new("token", "", "reply_456", "docx");
        assert!(request2.comment_id.is_empty());

        let request3 = DeleteCommentReplyRequest::new("token", "comment_123", "", "docx");
        assert!(request3.reply_id.is_empty());

        let request4 = DeleteCommentReplyRequest::new("token", "comment_123", "reply_456", "");
        assert!(request4.file_type.is_empty());
    }

    #[test]
    fn test_response_trait() {
        assert_eq!(
            DeleteCommentReplyResponse::data_format(),
            ResponseFormat::Data
        );
    }
}

#[cfg(test)]
mod offline_fifteenth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_delete_comment_reply_execute_and_validation() {
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path(
                "/open-apis/drive/v1/files/file_token/comments/c1/replies/r1",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        delete_comment_reply(
            DeleteCommentReplyRequest::new("file_token", "c1", "r1", "docx"),
            &config,
            Some(openlark_core::req_option::RequestOption::default()),
        )
        .await
        .expect("delete reply");
        delete_comment_reply(
            DeleteCommentReplyRequest::new("file_token", "c1", "r1", "docx"),
            &config,
            None,
        )
        .await
        .expect("delete reply plain");
        let blank = Config::builder().app_id("a").app_secret("b").build();
        for request in [
            DeleteCommentReplyRequest::new(" ", "c1", "r1", "docx"),
            DeleteCommentReplyRequest::new("file_token", " ", "r1", "docx"),
            DeleteCommentReplyRequest::new("file_token", "c1", " ", "docx"),
            DeleteCommentReplyRequest::new("file_token", "c1", "r1", " "),
        ] {
            assert!(delete_comment_reply(request, &blank, None).await.is_err());
        }
    }
}
