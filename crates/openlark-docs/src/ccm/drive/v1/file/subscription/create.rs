//! 创建订阅
//!
//! 为云文档创建订阅关系，用于接收文档变更通知。
//!
//! ## 功能说明
//! - 为文档创建订阅关系
//! - 支持订阅评论更新等事件
//!
//! ## 字段说明
//! - `file_token`: 文件 token，标识要订阅的文档
//! - `subscription_id`: 订阅关系 ID（可选）
//! - `subscription_type`: 订阅类型，如 comment_update
//! - `is_subcribe`: 是否订阅（可选）
//! - `file_type`: 文档类型，支持 doc/docx/wiki
//!
//! ## 使用示例
//! ```ignore
//! let request = CreateFileSubscriptionRequest::new("file_token", "comment_update", "docx")
//!     .is_subcribe(true);
//! let subscription = create_file_subscription(request, &config, None).await?;
//! ```
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/docs-assistant/file-subscription/create>

use openlark_core::{SDKResult, api::ApiRequest, config::Config, http::Transport};

use serde::{Deserialize, Serialize};

use crate::common::{api_endpoints::DriveApi, api_utils::*};

use super::models::Subscription;

/// 创建订阅请求。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateFileSubscriptionRequest {
    /// 文件 token
    pub file_token: String,

    /// 订阅关系 ID（可选）
    pub subscription_id: Option<String>,

    /// 订阅类型（例如 comment_update）
    pub subscription_type: String,

    /// 是否订阅（可选）
    pub is_subcribe: Option<bool>,

    /// 文档类型（必填）
    pub file_type: String,
}

impl CreateFileSubscriptionRequest {
    /// 创建新的文件订阅请求。
    pub fn new(
        file_token: impl Into<String>,

        subscription_type: impl Into<String>,

        file_type: impl Into<String>,
    ) -> Self {
        Self {
            file_token: file_token.into(),

            subscription_id: None,

            subscription_type: subscription_type.into(),

            is_subcribe: None,

            file_type: file_type.into(),
        }
    }

    /// 设置订阅关系 ID。
    pub fn subscription_id(mut self, subscription_id: impl Into<String>) -> Self {
        self.subscription_id = Some(subscription_id.into());

        self
    }

    /// 设置是否订阅。
    pub fn is_subcribe(mut self, is_subcribe: bool) -> Self {
        self.is_subcribe = Some(is_subcribe);

        self
    }
}

/// 创建订阅请求体
///
/// 字段与官方文档对齐：`subscription_type`、`file_type` 必填；
/// `subscription_id`、`is_subcribe` 可选。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateFileSubscriptionRequestBody {
    /// 订阅关系 ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_id: Option<String>,
    /// 订阅类型（comment_update）
    pub subscription_type: String,
    /// 是否订阅
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_subcribe: Option<bool>,
    /// 文档类型（doc/docx/wiki）
    pub file_type: String,
}

/// 创建订阅响应 data。
pub type CreateFileSubscriptionResponse = Subscription;

/// 创建订阅
pub async fn create_file_subscription(
    request: CreateFileSubscriptionRequest,

    config: &Config,

    option: Option<openlark_core::req_option::RequestOption>,
) -> SDKResult<CreateFileSubscriptionResponse> {
    // ========== 参数校验 ==========

    if request.file_token.trim().is_empty() {
        return Err(openlark_core::error::validation_error(
            "file_token",
            "file_token 不能为空",
        ));
    }

    if request.subscription_type.trim().is_empty() {
        return Err(openlark_core::error::validation_error(
            "subscription_type",
            "subscription_type 不能为空",
        ));
    }

    match request.subscription_type.as_str() {
        "comment_update" => {}

        _ => {
            return Err(openlark_core::error::validation_error(
                "subscription_type",
                "subscription_type 仅支持 comment_update",
            ));
        }
    }

    if request.file_type.trim().is_empty() {
        return Err(openlark_core::error::validation_error(
            "file_type",
            "file_type 不能为空",
        ));
    }

    match request.file_type.as_str() {
        "doc" | "docx" | "wiki" => {}

        _ => {
            return Err(openlark_core::error::validation_error(
                "file_type",
                "file_type 仅支持 doc/docx/wiki",
            ));
        }
    }

    // ========== 构建 API 请求 ==========
    let api_endpoint = DriveApi::CreateFileSubscription(request.file_token.clone());

    let api_request: ApiRequest<CreateFileSubscriptionResponse> =
        api_endpoint.to_request().body(serialize_params(
            &CreateFileSubscriptionRequestBody {
                subscription_id: request.subscription_id,

                subscription_type: request.subscription_type,

                is_subcribe: request.is_subcribe,

                file_type: request.file_type,
            },
            "创建订阅",
        )?);

    // ========== 发送请求并返回响应 ==========
    Transport::request_typed(api_request, config, option, "创建订阅").await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_file_subscription_request_builder() {
        let request = CreateFileSubscriptionRequest::new("file_token", "comment_update", "docx");

        assert_eq!(request.file_token, "file_token");
        assert_eq!(request.subscription_type, "comment_update");
        assert_eq!(request.file_type, "docx");
        assert!(request.subscription_id.is_none());
        assert!(request.is_subcribe.is_none());
    }

    #[test]
    fn test_create_file_subscription_request_with_params() {
        let request = CreateFileSubscriptionRequest::new("file_token", "comment_update", "docx")
            .subscription_id("sub_123")
            .is_subcribe(true);

        assert_eq!(request.subscription_id, Some("sub_123".to_string()));
        assert_eq!(request.is_subcribe, Some(true));
    }

    #[test]
    fn test_create_file_subscription_request_empty_fields() {
        let request = CreateFileSubscriptionRequest::new("", "comment_update", "docx");
        assert!(request.file_token.is_empty());

        let request2 = CreateFileSubscriptionRequest::new("token", "", "docx");
        assert!(request2.subscription_type.is_empty());

        let request3 = CreateFileSubscriptionRequest::new("token", "comment_update", "");
        assert!(request3.file_type.is_empty());
    }
}

#[cfg(test)]
mod offline_ninth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_create_file_subscription_execute_and_validation() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/drive/v1/files/file_token/subscriptions"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": {
                    "subscription_id": "sub_1",
                    "subscription_type": "comment_update",
                    "is_subcribe": true,
                    "file_type": "docx"
                }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let created = create_file_subscription(
            CreateFileSubscriptionRequest::new("file_token", "comment_update", "docx")
                .subscription_id("sub_1")
                .is_subcribe(true),
            &config,
            None,
        )
        .await
        .expect("create");
        assert_eq!(created.subscription_id.as_deref(), Some("sub_1"));
        create_file_subscription(
            CreateFileSubscriptionRequest::new("file_token", "comment_update", "doc"),
            &config,
            Some(openlark_core::req_option::RequestOption::default()),
        )
        .await
        .expect("create options");
        let blank = Config::builder().app_id("a").app_secret("b").build();
        for request in [
            CreateFileSubscriptionRequest::new(" ", "comment_update", "docx"),
            CreateFileSubscriptionRequest::new("tok", " ", "docx"),
            CreateFileSubscriptionRequest::new("tok", "other", "docx"),
            CreateFileSubscriptionRequest::new("tok", "comment_update", " "),
            CreateFileSubscriptionRequest::new("tok", "comment_update", "sheet"),
        ] {
            assert!(
                create_file_subscription(request, &blank, None)
                    .await
                    .is_err()
            );
        }
    }
}
