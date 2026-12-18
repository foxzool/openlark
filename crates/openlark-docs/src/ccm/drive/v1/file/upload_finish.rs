//! 分片上传文件-完成上传
//!
//! 上传分片全部完成后，调用该接口触发完成上传。
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/drive-v1/upload/multipart-upload-file-/upload_finish>

use openlark_core::{
    SDKResult,
    api::{ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required,
};
use serde::{Deserialize, Serialize};

use crate::common::{api_endpoints::DriveApi, api_utils::*};

/// 完成分片上传请求
///
/// 上传分片全部完成后，调用该接口触发完成上传。
///
/// # 字段说明
///
/// - `upload_id`: 上传会话ID，由预上传接口返回
/// - `block_num`: 分片数量，必须为正整数
///
/// # 示例
///
/// ```rust,ignore
/// use openlark_docs::ccm::drive::v1::file::upload_finish::UploadFinishRequest;
/// use openlark_core::Config;
///
/// let config = Config::default();
/// let request = UploadFinishRequest::new(
///     config,
///     "upload_id_xyz",
///     10 // 分成了10片
/// );
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UploadFinishBody {
    #[serde(skip)]
    config: Config,
    /// 上传会话ID
    pub upload_id: String,
    /// 分片数量
    pub block_num: i32,
}

/// 兼容别名：历史导出名保留为请求体类型。
pub type UploadFinishRequest = UploadFinishBody;

impl UploadFinishBody {
    /// 创建新的实例。
    pub fn new(config: Config, upload_id: impl Into<String>, block_num: i32) -> Self {
        Self {
            config,
            upload_id: upload_id.into(),
            block_num,
        }
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<UploadFinishResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<UploadFinishResponse> {
        // === 必填字段验证 ===
        validate_required!(self.upload_id, "upload_id 不能为空");

        // === 业务规则验证 ===
        if self.block_num <= 0 {
            return Err(openlark_core::error::validation_error(
                "block_num",
                "block_num 必须为正整数",
            ));
        }

        let api_endpoint = DriveApi::UploadFinish;
        let request = api_endpoint
            .to_request::<UploadFinishResponse>()
            .body(serialize_params(&self, "分片上传文件-完成上传")?);

        Transport::request_typed(request, &self.config, Some(option), "分片上传文件-完成上传").await
    }
}

/// 完成分片上传响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UploadFinishResponse {
    /// 文件token
    pub file_token: String,
}

impl ApiResponseTrait for UploadFinishResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openlark_core::testing::prelude::test_runtime;

    #[test]
    fn test_upload_finish_request_builder() {
        let config = Config::default();
        let request = UploadFinishRequest::new(config, "upload_id", 10);
        assert_eq!(request.upload_id, "upload_id");
        assert_eq!(request.block_num, 10);
    }

    #[test]
    fn test_empty_upload_id() {
        let config = Config::default();
        let request = UploadFinishRequest::new(config, "", 10);

        let rt = test_runtime();
        let result = rt.block_on(request.execute());

        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("upload_id"));
    }

    #[test]
    fn test_invalid_block_num_zero() {
        let config = Config::default();
        let request = UploadFinishRequest::new(config, "upload_id", 0);

        let rt = test_runtime();
        let result = rt.block_on(request.execute());

        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("block_num"));
    }

    #[test]
    fn test_invalid_block_num_negative() {
        let config = Config::default();
        let request = UploadFinishRequest::new(config, "upload_id", -1);

        let rt = test_runtime();
        let result = rt.block_on(request.execute());

        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("block_num"));
    }

    #[test]
    fn test_valid_block_num_boundary() {
        let config = Config::default();
        let request = UploadFinishRequest::new(config, "upload_id", 1);

        let _rt = test_runtime();
        // 只验证请求构建成功，不实际执行
        assert_eq!(request.block_num, 1);
    }
}

#[cfg(test)]
mod offline_forty_seventh_unit {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn cfg(base: impl Into<String>) -> Config {
        Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(base)
            .enable_token_cache(false)
            .build()
    }

    #[tokio::test]
    async fn upload_finish_execute_and_invalid_block_num() {
        assert_eq!(UploadFinishResponse::data_format(), ResponseFormat::Data);
        assert!(
            UploadFinishRequest::new(Config::default(), "up47", 0)
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/drive/v1/files/upload_finish"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": { "file_token": "ft47" }
            })))
            .mount(&server)
            .await;
        UploadFinishRequest::new(cfg(server.uri()), "up47", 2)
            .execute()
            .await
            .expect("upload finish");
    }
}
