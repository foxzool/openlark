//! 获取全文评论
//!
//! 获取指定云文档的单条全文评论详情。
//!
//! ## 功能说明
//! - 根据 file_token 和 comment_id 获取单条评论的详细信息
//! - 支持多种文档类型
//!
//! ## 字段说明
//! - `file_token`: 文件 token，标识文档
//! - `comment_id`: 评论 ID，标识要获取的评论
//! - `file_type`: 文件类型，如 docx、sheet、bitable、wiki 等
//! - `user_id_type`: 用户 ID 类型，默认为 open_id
//!
//! ## 使用示例
//! ```ignore
//! let request = GetCommentRequest::new("file_token", "comment_123", "docx");
//! let comment = get_comment(request, &config, None).await?;
//! ```
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/CommentAPI/get>

use openlark_core::{SDKResult, api::ApiRequest, config::Config, http::Transport};

use serde::{Deserialize, Serialize};

use crate::common::api_endpoints::DriveApi;

use super::models::Comment;

/// 获取全文评论请求。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetCommentRequest {
    /// 文件 token
    pub file_token: String,

    /// 评论 ID
    pub comment_id: String,

    /// 文件类型（必填）
    pub file_type: String,

    /// 用户 ID 类型（默认 open_id）

    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id_type: Option<String>,
}

impl GetCommentRequest {
    /// 创建新的全文评论查询请求。
    pub fn new(
        file_token: impl Into<String>,

        comment_id: impl Into<String>,

        file_type: impl Into<String>,
    ) -> Self {
        Self {
            file_token: file_token.into(),

            comment_id: comment_id.into(),

            file_type: file_type.into(),

            user_id_type: None,
        }
    }

    /// 设置用户 ID 类型。
    pub fn user_id_type(mut self, user_id_type: impl Into<String>) -> Self {
        self.user_id_type = Some(user_id_type.into());

        self
    }
}

/// 获取全文评论响应 data。
pub type GetCommentResponse = Comment;

/// 获取全文评论
pub async fn get_comment(
    request: GetCommentRequest,

    config: &Config,

    option: Option<openlark_core::req_option::RequestOption>,
) -> SDKResult<GetCommentResponse> {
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

    super::validate_comment_file_type_for_get(&request.file_type)?;

    // ========== 构建 API 请求 ==========

    let api_endpoint = DriveApi::GetComment(request.file_token.clone(), request.comment_id.clone());

    let mut api_request: ApiRequest<GetCommentResponse> = api_endpoint.to_request();

    api_request = api_request.query("file_type", &request.file_type);

    if let Some(user_id_type) = &request.user_id_type {
        api_request = api_request.query("user_id_type", user_id_type);
    }

    // ========== 发送请求并返回响应 ==========
    Transport::request_typed(api_request, config, option, "获取全文评论").await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_comment_request_builder() {
        let request = GetCommentRequest::new("file_token", "comment_123", "docx");

        assert_eq!(request.file_token, "file_token");
        assert_eq!(request.comment_id, "comment_123");
        assert_eq!(request.file_type, "docx");
    }

    #[test]
    fn test_get_comment_request_with_user_id_type() {
        let request =
            GetCommentRequest::new("file_token", "comment_123", "docx").user_id_type("union_id");

        assert_eq!(request.user_id_type, Some("union_id".to_string()));
    }

    #[test]
    fn test_get_comment_request_empty_fields() {
        let request = GetCommentRequest::new("", "comment_123", "docx");
        assert!(request.file_token.is_empty());

        let request2 = GetCommentRequest::new("token", "", "docx");
        assert!(request2.comment_id.is_empty());

        let request3 = GetCommentRequest::new("token", "comment_123", "");
        assert!(request3.file_type.is_empty());
    }
}

#[cfg(test)]
mod offline_twentieth_unit {
    use super::*;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_drive_comment_get_execute_and_validation() {
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .build();
        assert!(
            get_comment(GetCommentRequest::new("", "c1", "docx"), &config, None)
                .await
                .is_err()
        );
        assert!(
            get_comment(GetCommentRequest::new("tok", "", "docx"), &config, None)
                .await
                .is_err()
        );
        assert!(
            get_comment(GetCommentRequest::new("tok", "c1", ""), &config, None)
                .await
                .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path_regex(r"^/open-apis/drive/v1/files/tok/comments/c1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "comment_id": "c1" }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        get_comment(
            GetCommentRequest::new("tok", "c1", "docx").user_id_type("open_id"),
            &config,
            Some(openlark_core::req_option::RequestOption::default()),
        )
        .await
        .expect("get comment");
    }
}

#[cfg(test)]
mod unit85_comment_get_without_user_id_type {
    use super::*;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit85_comment_get_without_user_id_type() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path_regex(
                r"^/open-apis/drive/v1/files/tok085/comments/c085",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": { "comment_id": "c085", "user_id": "ou_085" }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let comment = get_comment(
            GetCommentRequest::new("tok085", "c085", "docx"),
            &config,
            Some(openlark_core::req_option::RequestOption::default()),
        )
        .await
        .expect("comment get without user_id_type");
        assert_eq!(comment.comment_id.as_deref(), Some("c085"));
        assert_eq!(comment.user_id.as_deref(), Some("ou_085"));
        let received = server.received_requests().await.unwrap_or_default();
        let query = received[0].url.query().unwrap_or("");
        assert!(query.contains("file_type=docx"), "{query}");
        assert!(!query.contains("user_id_type="), "{query}");
    }
}
