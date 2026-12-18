//! 获取附件
//!
//! docPath: <https://open.feishu.cn/document/task-v2/attachment/get>

use crate::common::api_endpoints::TaskApiV2;
use crate::v2::attachment::models::AttachmentInfo;
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    validate_required,
};
use std::sync::Arc;

/// 获取附件响应
#[derive(Debug, Clone, serde::Deserialize)]
pub struct GetAttachmentResponse {
    /// 附件信息
    pub attachment: AttachmentInfo,
}

/// 获取附件请求
#[derive(Debug, Clone)]
pub struct GetAttachmentRequest {
    /// 配置信息
    config: Arc<Config>,
    /// 附件 GUID
    attachment_guid: String,
    /// 用户 ID 类型
    user_id_type: Option<String>,
}

impl GetAttachmentRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>, attachment_guid: impl Into<String>) -> Self {
        Self {
            config,
            attachment_guid: attachment_guid.into(),
            user_id_type: None,
        }
    }

    /// 设置用户 ID 类型。
    pub fn user_id_type(mut self, user_id_type: impl Into<String>) -> Self {
        self.user_id_type = Some(user_id_type.into());
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<GetAttachmentResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<GetAttachmentResponse> {
        // 验证必填字段
        validate_required!(self.attachment_guid.trim(), "附件GUID不能为空");

        let api_endpoint = TaskApiV2::AttachmentGet(self.attachment_guid.clone());
        let mut request = ApiRequest::<GetAttachmentResponse>::get(api_endpoint.to_url());
        if let Some(user_id_type) = &self.user_id_type {
            request = request.query("user_id_type", user_id_type);
        }

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "获取附件",
        )
        .await
    }
}

impl ApiResponseTrait for GetAttachmentResponse {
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
    fn test_get_attachment_request() {
        let config = openlark_core::config::Config::builder()
            .app_id("test")
            .app_secret("test")
            .build();

        let request = GetAttachmentRequest::new(Arc::new(config), "attachment_123");

        assert_eq!(request.attachment_guid, "attachment_123");
    }

    #[test]
    fn test_attachment_get_api_v2_url() {
        let endpoint = TaskApiV2::AttachmentGet("attachment_123".to_string());
        assert_eq!(
            endpoint.to_url(),
            "/open-apis/task/v2/attachments/attachment_123"
        );
    }
}

#[cfg(test)]
mod offline_twenty_fourth_unit {
    use super::*;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_attachment_get_execute_and_validation() {
        let config = Arc::new(
            Config::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .build(),
        );
        assert!(
            GetAttachmentRequest::new(config, "  ")
                .execute()
                .await
                .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path_regex(r"^/open-apis/task/v2/attachments/att1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "attachment": { "guid": "att1", "name": "a.txt" } }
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
        GetAttachmentRequest::new(config.clone(), "att1")
            .user_id_type("open_id")
            .execute()
            .await
            .expect("get");
        GetAttachmentRequest::new(config, "att1")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("get options");
        assert_eq!(GetAttachmentResponse::data_format(), ResponseFormat::Data);
    }
}
