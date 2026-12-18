//! 上传附件
//!
//! docPath: <https://open.feishu.cn/document/task-v2/attachment/upload>

use crate::common::{api_endpoints::TaskApiV2, api_utils::*};
use crate::v2::attachment::models::UploadAttachmentResponse;
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    validate_required,
};
use std::sync::Arc;

/// 上传附件请求
#[derive(Debug, Clone)]
pub struct UploadAttachmentRequest {
    /// 配置信息
    config: Arc<Config>,
    /// 任务 GUID
    task_guid: String,
    /// 文件路径
    file_path: String,
    /// 文件名
    file_name: Option<String>,
    /// 资源类型
    resource_type: String,
    /// 用户 ID 类型
    user_id_type: Option<String>,
}

impl UploadAttachmentRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>, task_guid: String, file_path: String) -> Self {
        Self {
            config,
            task_guid,
            file_path,
            file_name: None,
            resource_type: "task".to_string(),
            user_id_type: None,
        }
    }

    /// 设置文件名（可选，默认使用文件路径的文件名）
    pub fn file_name(mut self, file_name: impl Into<String>) -> Self {
        self.file_name = Some(file_name.into());
        self
    }

    /// 设置资源类型。
    pub fn resource_type(mut self, resource_type: impl Into<String>) -> Self {
        self.resource_type = resource_type.into();
        self
    }

    /// 设置用户 ID 类型。
    pub fn user_id_type(mut self, user_id_type: impl Into<String>) -> Self {
        self.user_id_type = Some(user_id_type.into());
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<UploadAttachmentResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<UploadAttachmentResponse> {
        // 验证必填字段
        validate_required!(self.task_guid.trim(), "任务GUID不能为空");
        validate_required!(self.file_path.trim(), "文件路径不能为空");

        validate_required!(self.resource_type.trim(), "资源类型不能为空");

        let api_endpoint = TaskApiV2::AttachmentUpload;

        // 读取文件内容
        let file_content = std::fs::read(&self.file_path).map_err(|e| {
            openlark_core::error::validation_error(
                "读取文件失败",
                format!("无法读取文件 {}: {}", self.file_path, e).as_str(),
            )
        })?;

        // 使用文件名（如果提供）或从路径中提取
        let filename = self.file_name.unwrap_or_else(|| {
            std::path::Path::new(&self.file_path)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("attachment")
                .to_string()
        });

        let form = serde_json::json!({
            "resource_type": self.resource_type,
            "resource_id": self.task_guid,
            "__file_name": filename,
        });

        let mut request = ApiRequest::<UploadAttachmentResponse>::post(api_endpoint.to_url());
        request = request.body(serialize_params(&form, "上传附件")?);
        request = request.file_content(file_content);
        if let Some(user_id_type) = &self.user_id_type {
            request = request.query("user_id_type", user_id_type);
        }

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "上传附件",
        )
        .await
    }
}

impl ApiResponseTrait for UploadAttachmentResponse {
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
    fn test_upload_attachment_request() {
        let config = openlark_core::config::Config::builder()
            .app_id("test")
            .app_secret("test")
            .build();

        let request = UploadAttachmentRequest::new(
            Arc::new(config),
            "task_123".to_string(),
            "/path/to/file.pdf".to_string(),
        );

        assert_eq!(request.task_guid, "task_123");
        assert_eq!(request.file_path, "/path/to/file.pdf");
    }
}

#[cfg(test)]
mod offline_seventh_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_upload_attachment_execute_and_validation() {
        let dir = std::env::temp_dir();
        let file_path = dir.join("openlark-seventh-upload.txt");
        std::fs::write(&file_path, b"hello").expect("write temp file");
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/task/v2/attachments/upload"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "items": [] }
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
        UploadAttachmentRequest::new(
            config.clone(),
            "task_1".into(),
            file_path.to_string_lossy().into_owned(),
        )
        .file_name("note.txt")
        .resource_type("task")
        .user_id_type("open_id")
        .execute()
        .await
        .expect("upload");
        UploadAttachmentRequest::new(
            config,
            "task_1".into(),
            file_path.to_string_lossy().into_owned(),
        )
        .execute_with_options(openlark_core::req_option::RequestOption::default())
        .await
        .expect("upload options");
        let blank = Arc::new(Config::builder().app_id("a").app_secret("b").build());
        assert!(
            UploadAttachmentRequest::new(blank.clone(), " ".into(), "x".into())
                .execute()
                .await
                .is_err()
        );
        assert!(
            UploadAttachmentRequest::new(blank.clone(), "task".into(), " ".into())
                .execute()
                .await
                .is_err()
        );
        assert!(
            UploadAttachmentRequest::new(blank.clone(), "task".into(), "missing.txt".into())
                .resource_type(" ")
                .execute()
                .await
                .is_err()
        );
        assert!(
            UploadAttachmentRequest::new(blank, "task".into(), "/no/such/file".into())
                .execute()
                .await
                .is_err()
        );
        assert_eq!(
            UploadAttachmentResponse::data_format(),
            ResponseFormat::Data
        );
        let _ = std::fs::remove_file(file_path);
    }
}
