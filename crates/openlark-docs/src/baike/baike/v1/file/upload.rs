//! 上传图片
//!
//! docPath: <https://open.feishu.cn/document/server-docs/baike-v1/file/upload>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    req_option::RequestOption,
    validate_required,
};
use serde::{Deserialize, Serialize};

/// 上传图片响应（data）
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UploadFileResponse {
    /// 文件 token。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_token: Option<String>,
}

impl ApiResponseTrait for UploadFileResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 上传图片请求
pub struct UploadFileRequest {
    config: Config,
    /// 文件名。
    name: String,
    /// 文件二进制内容。
    file: Vec<u8>,
}

impl UploadFileRequest {
    /// 创建上传图片请求
    ///
    /// `name`：表单字段 `name`，同时会用于 multipart 的文件名（内部字段 `file_name`）。
    pub fn new(config: Config, name: impl Into<String>, file: Vec<u8>) -> Self {
        Self {
            config,
            name: name.into(),
            file,
        }
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<UploadFileResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<UploadFileResponse> {
        use crate::common::api_endpoints::BaikeApiV1;

        // ===== 参数校验 =====
        validate_required!(self.name, "name 不能为空");
        validate_required!(self.file, "file 不能为空");
        let name_len = self.name.chars().count();
        if !(1..=100).contains(&name_len) {
            return Err(openlark_core::error::validation_error(
                "name",
                "name 长度必须在 1~100 字符之间",
            ));
        }
        // 文档：图片格式仅支持 icon、bmp、gif、png、jpeg、webp
        // `rsplit('.').next()` 对无点文件名仍返回 Some(整串)，须先显式检查扩展名分隔符。
        if !self.name.contains('.') {
            return Err(openlark_core::error::validation_error(
                "name",
                "name 必须包含文件扩展名",
            ));
        }
        let ext = self
            .name
            .rsplit('.')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        let allowed = ["icon", "ico", "bmp", "gif", "png", "jpeg", "jpg", "webp"];
        if !allowed.contains(&ext.as_str()) {
            return Err(openlark_core::error::validation_error(
                "name",
                "文件格式仅支持 icon/bmp/gif/png/jpeg/webp",
            ));
        }
        // 文档：大小在 3KB-10MB
        let size = self.file.len();
        if size < 3 * 1024 || size > 10 * 1024 * 1024 {
            return Err(openlark_core::error::validation_error(
                "file",
                "file 大小必须在 3KB~10MB 之间",
            ));
        }

        // multipart/form-data：
        // - name：文档要求的文件名称字段
        // - file：二进制文件内容（由 core 层 MultipartBuilder 处理）
        // - __file_name：仅用于设置 multipart 的文件名（不会作为表单字段发送）
        let name = self.name;
        let body = serde_json::json!({
            "name": name,
            "__file_name": name,
        });

        // ===== 构建请求并发送 =====
        // 使用 catalog 提供 method + path + auth（#443）
        let api_request: ApiRequest<UploadFileResponse> = BaikeApiV1::FileUpload
            .to_request()
            .body(body)
            .file_content(self.file);

        Transport::request_typed(api_request, &self.config, Some(option), "上传图片").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_upload_file_request_builder() {
        let config = Config::default();
        let file_data = vec![0u8; 10 * 1024]; // 10KB
        let request = UploadFileRequest::new(config, "test.png", file_data);

        assert_eq!(request.name, "test.png");
        assert_eq!(request.file.len(), 10 * 1024);
    }

    #[test]
    fn test_upload_file_response_structure() {
        let response = UploadFileResponse {
            file_token: Some("file_token_123".to_string()),
        };

        assert_eq!(response.file_token, Some("file_token_123".to_string()));
    }

    #[test]
    fn test_response_trait() {
        assert_eq!(UploadFileResponse::data_format(), ResponseFormat::Data);
    }

    #[test]
    fn test_upload_file_valid_extensions() {
        let valid_extensions = vec![
            "test.png",
            "test.jpg",
            "test.jpeg",
            "test.gif",
            "test.webp",
            "test.bmp",
            "test.ico",
        ];
        for name in valid_extensions {
            let config = Config::default();
            let file_data = vec![0u8; 5 * 1024]; // 5KB
            let request = UploadFileRequest::new(config, name, file_data);
            assert_eq!(request.name, name);
        }
    }
}

#[cfg(test)]
mod offline_thirteenth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_baike_upload_execute_and_validation() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/baike/v1/files/upload"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "file_token": "tok" }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        UploadFileRequest::new(config.clone(), "icon.png", vec![1u8; 4 * 1024])
            .execute()
            .await
            .expect("upload");
        UploadFileRequest::new(config, "icon.png", vec![1u8; 4 * 1024])
            .execute_with_options(RequestOption::default())
            .await
            .expect("upload options");
        let blank = Config::builder().app_id("a").app_secret("b").build();
        assert!(
            UploadFileRequest::new(blank.clone(), " ", vec![1u8; 4 * 1024])
                .execute()
                .await
                .is_err()
        );
        assert!(
            UploadFileRequest::new(blank.clone(), "icon.png", Vec::new())
                .execute()
                .await
                .is_err()
        );
        assert!(
            UploadFileRequest::new(blank.clone(), "a".repeat(101) + ".png", vec![1u8; 4 * 1024])
                .execute()
                .await
                .is_err()
        );
        assert!(
            UploadFileRequest::new(blank.clone(), "note.txt", vec![1u8; 4 * 1024])
                .execute()
                .await
                .is_err()
        );
        assert!(
            UploadFileRequest::new(blank.clone(), "noext", vec![1u8; 4 * 1024])
                .execute()
                .await
                .is_err(),
            "name without extension must fail"
        );
        assert!(
            UploadFileRequest::new(blank.clone(), "icon.png", vec![1u8; 1024])
                .execute()
                .await
                .is_err()
        );
        assert!(
            UploadFileRequest::new(blank, "icon.png", vec![1u8; 10 * 1024 * 1024 + 1])
                .execute()
                .await
                .is_err(),
            "over 10MB should fail size validation"
        );
    }
}
