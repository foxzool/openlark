#![allow(clippy::empty_line_after_doc_comments)]

/// CCM Drive Explorer V2 API 模块
///
/// 云盘浏览器API实现，包含8个API：
/// - root_folder_meta: 获取我的空间（根文件夹）元数据
/// - folder_meta: 获取文件夹元数据
/// - file: 新建文件
/// - file_copy: 复制文档
/// - file_docs: 删除Doc
/// - file_spreadsheets: 删除Sheet
/// - folder_children: 获取文件夹下的文档清单
/// - folder: 新建文件夹
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    req_option::RequestOption,
    validate_required,
};
use serde::Deserialize;

use crate::common::{
    api_endpoints::{CcmDriveExplorerApiOld, DriveApi},
    api_utils::*,
};

#[derive(Debug, Clone, Deserialize)]
struct DriveListFilesData {
    files: Vec<DriveListFileItem>,
    next_page_token: Option<String>,
    has_more: bool,
}

#[derive(Debug, Clone, Deserialize)]
struct DriveListFileItem {
    token: String,
    name: String,
    r#type: String,
    created_time: Option<String>,
    modified_time: Option<String>,
}

impl ApiResponseTrait for DriveListFilesData {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// Explorer v2 模型模块。
pub mod models;

impl ApiResponseTrait for FolderMetaResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl ApiResponseTrait for CreateFileResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl ApiResponseTrait for CopyFileResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl ApiResponseTrait for GetFolderChildrenResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl ApiResponseTrait for CreateFolderResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl ApiResponseTrait for DeleteFileResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[derive(Debug, Clone)]
/// 获取根文件夹元信息请求构建器。
pub struct GetRootFolderMetaRequest {
    config: Config,
}

impl GetRootFolderMetaRequest {
    /// 创建获取根文件夹元信息请求。
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    /// 使用默认请求选项执行请求。
    pub async fn execute(self) -> SDKResult<FolderMetaResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<FolderMetaResponse> {
        let api_endpoint = CcmDriveExplorerApiOld::RootFolderMeta;
        let api_request: ApiRequest<FolderMetaResponse> = api_endpoint.to_request();
        Transport::request_typed(
            api_request,
            &self.config,
            Some(option),
            "获取根文件夹元信息",
        )
        .await
    }
}

#[derive(Debug, Clone)]
/// 获取文件夹元信息请求构建器。
pub struct GetFolderMetaRequest {
    config: Config,
    folder_token: String,
}

impl GetFolderMetaRequest {
    /// 创建获取文件夹元信息请求。
    pub fn new(config: Config, folder_token: impl Into<String>) -> Self {
        Self {
            config,
            folder_token: folder_token.into(),
        }
    }

    /// 使用默认请求选项执行请求。
    pub async fn execute(self) -> SDKResult<FolderMetaResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<FolderMetaResponse> {
        validate_required!(self.folder_token.trim(), "文件夹Token不能为空");

        let api_endpoint = CcmDriveExplorerApiOld::FolderMeta(self.folder_token);
        let api_request: ApiRequest<FolderMetaResponse> = api_endpoint.to_request();
        Transport::request_typed(api_request, &self.config, Some(option), "获取文件夹元信息").await
    }
}

#[derive(Debug, Clone)]
/// 新建文件请求构建器。
pub struct CreateFileRequest {
    config: Config,
    folder_token: String,
    params: CreateFileParams,
}

impl CreateFileRequest {
    /// 创建新建文件请求。
    pub fn new(config: Config, folder_token: impl Into<String>, params: CreateFileParams) -> Self {
        Self {
            config,
            folder_token: folder_token.into(),
            params,
        }
    }

    /// 使用默认请求选项执行请求。
    pub async fn execute(self) -> SDKResult<CreateFileResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<CreateFileResponse> {
        validate_required!(self.folder_token.trim(), "文件夹Token不能为空");
        validate_required!(self.params.title.trim(), "文件标题不能为空");
        validate_required!(self.params.parent_type.trim(), "文件类型不能为空");

        let api_endpoint = CcmDriveExplorerApiOld::File(self.folder_token);
        let api_request: ApiRequest<CreateFileResponse> = api_endpoint
            .to_request()
            .body(serialize_params(&self.params, "新建文件")?);

        Transport::request_typed(api_request, &self.config, Some(option), "新建文件").await
    }
}

#[derive(Debug, Clone)]
/// 复制文件请求构建器。
pub struct CopyFileRequest {
    config: Config,
    file_token: String,
    params: CopyFileParams,
}

impl CopyFileRequest {
    /// 创建复制文件请求。
    pub fn new(config: Config, file_token: impl Into<String>, params: CopyFileParams) -> Self {
        Self {
            config,
            file_token: file_token.into(),
            params,
        }
    }

    /// 使用默认请求选项执行请求。
    pub async fn execute(self) -> SDKResult<CopyFileResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(self, option: RequestOption) -> SDKResult<CopyFileResponse> {
        validate_required!(self.file_token.trim(), "文件Token不能为空");
        validate_required!(self.params.folder_token.trim(), "目标文件夹Token不能为空");

        let api_endpoint = CcmDriveExplorerApiOld::FileCopy(self.file_token);
        let api_request: ApiRequest<CopyFileResponse> = api_endpoint
            .to_request()
            .body(serialize_params(&self.params, "复制文档")?);

        Transport::request_typed(api_request, &self.config, Some(option), "复制文档").await
    }
}

#[derive(Debug, Clone)]
/// 删除 Doc 请求构建器。
pub struct DeleteDocRequest {
    config: Config,
    doc_token: String,
}

impl DeleteDocRequest {
    /// 创建删除 Doc 请求。
    pub fn new(config: Config, doc_token: impl Into<String>) -> Self {
        Self {
            config,
            doc_token: doc_token.into(),
        }
    }

    /// 使用默认请求选项执行请求。
    pub async fn execute(self) -> SDKResult<DeleteFileResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<DeleteFileResponse> {
        validate_required!(self.doc_token.trim(), "文档Token不能为空");

        let api_endpoint = CcmDriveExplorerApiOld::FileDocs(self.doc_token);
        let api_request: ApiRequest<DeleteFileResponse> = api_endpoint.to_request();

        Transport::request_typed(api_request, &self.config, Some(option), "删除Doc").await
    }
}

#[derive(Debug, Clone)]
/// 删除 Sheet 请求构建器。
pub struct DeleteSheetRequest {
    config: Config,
    spreadsheet_token: String,
}

impl DeleteSheetRequest {
    /// 创建删除 Sheet 请求。
    pub fn new(config: Config, spreadsheet_token: impl Into<String>) -> Self {
        Self {
            config,
            spreadsheet_token: spreadsheet_token.into(),
        }
    }

    /// 使用默认请求选项执行请求。
    pub async fn execute(self) -> SDKResult<DeleteFileResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<DeleteFileResponse> {
        validate_required!(self.spreadsheet_token.trim(), "表格Token不能为空");

        let api_endpoint = CcmDriveExplorerApiOld::FileSpreadsheets(self.spreadsheet_token);
        let api_request: ApiRequest<DeleteFileResponse> = api_endpoint.to_request();

        Transport::request_typed(api_request, &self.config, Some(option), "删除Sheet").await
    }
}

#[derive(Debug, Clone)]
/// 获取文件夹子项列表请求构建器。
pub struct GetFolderChildrenRequest {
    config: Config,
    folder_token: String,
    params: Option<GetFolderChildrenParams>,
}

impl GetFolderChildrenRequest {
    /// 创建获取文件夹子项列表请求。
    pub fn new(
        config: Config,
        folder_token: impl Into<String>,
        params: Option<GetFolderChildrenParams>,
    ) -> Self {
        Self {
            config,
            folder_token: folder_token.into(),
            params,
        }
    }

    /// 使用默认请求选项执行请求。
    pub async fn execute(self) -> SDKResult<GetFolderChildrenResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<GetFolderChildrenResponse> {
        validate_required!(self.folder_token.trim(), "文件夹Token不能为空");

        let mut api_request: ApiRequest<DriveListFilesData> = DriveApi::ListFiles
            .to_request()
            .query("folder_token", self.folder_token);

        if let Some(params) = self.params {
            api_request =
                api_request.query_opt("page_size", params.page_size.map(|v| v.to_string()));
            api_request = api_request.query_opt("page_token", params.page_token);
            if let Some(doc_type) = params.doc_type {
                api_request = api_request.query("type", doc_type);
            }
        }

        let data: DriveListFilesData =
            Transport::request_typed(api_request, &self.config, Some(option), "获取文件夹子项")
                .await?;

        let items = data
            .files
            .into_iter()
            .map(|item| {
                let doc_type = item.r#type;
                let is_folder = doc_type == "folder";
                FileItem {
                    file_token: item.token,
                    title: item.name,
                    doc_type,
                    is_folder,
                    create_time: item
                        .created_time
                        .as_deref()
                        .unwrap_or("0")
                        .parse::<i64>()
                        .unwrap_or(0),
                    update_time: item
                        .modified_time
                        .as_deref()
                        .unwrap_or("0")
                        .parse::<i64>()
                        .unwrap_or(0),
                }
            })
            .collect::<Vec<_>>();

        Ok(GetFolderChildrenResponse {
            data: Some(FolderChildrenData {
                items,
                has_more: data.has_more,
                page_token: data.next_page_token,
            }),
        })
    }
}

#[derive(Debug, Clone)]
/// 新建文件夹请求构建器。
pub struct CreateFolderRequest {
    config: Config,
    folder_token: String,
    params: CreateFolderParams,
}

impl CreateFolderRequest {
    /// 创建新建文件夹请求。
    pub fn new(
        config: Config,
        folder_token: impl Into<String>,
        params: CreateFolderParams,
    ) -> Self {
        Self {
            config,
            folder_token: folder_token.into(),
            params,
        }
    }

    /// 使用默认请求选项执行请求。
    pub async fn execute(self) -> SDKResult<CreateFolderResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<CreateFolderResponse> {
        validate_required!(self.folder_token.trim(), "父文件夹Token不能为空");
        validate_required!(self.params.title.trim(), "文件夹标题不能为空");

        let api_endpoint = CcmDriveExplorerApiOld::Folder(self.folder_token);
        let api_request: ApiRequest<CreateFolderResponse> = api_endpoint
            .to_request()
            .body(serialize_params(&self.params, "新建文件夹")?);

        Transport::request_typed(api_request, &self.config, Some(option), "新建文件夹").await
    }
}

/// 获取我的空间（根文件夹）元数据
///
/// 获取 "我的空间" 的元信息。
/// docPath: /document/server-docs/docs/drive-v1/folder/get-root-folder-meta
pub use models::{
    CopyFileParams, CopyFileResponse, CopyResult, CreateFileParams, CreateFileResponse,
    CreateFolderParams, CreateFolderResponse, DeleteFileResponse, DeleteResult, FileInfo, FileItem,
    FolderChildrenData, FolderMeta, FolderMetaResponse, GetFolderChildrenParams,
    GetFolderChildrenResponse, NewFolderInfo, UserInfo,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::test_utils::tenant_test_transport;
    use serde_json::json;
    use wiremock::matchers::{header, method, path};
    use wiremock::{Mock, ResponseTemplate};

    #[tokio::test]
    async fn get_root_folder_meta_uses_catalog_request_semantics() {
        let (server, config, option) = tenant_test_transport().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/drive/explorer/v2/root_folder/meta"))
            .and(header("Authorization", "Bearer test-tenant-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "data": {
                        "folder_token": "root_token",
                        "title": "我的空间",
                        "folder_type": "root",
                        "create_time": 1,
                        "update_time": 2,
                        "owner": null
                    }
                }
            })))
            .mount(&server)
            .await;

        let response = GetRootFolderMetaRequest::new(config)
            .execute_with_options(option)
            .await
            .expect("获取根文件夹元信息应成功");

        assert_eq!(
            response.data.expect("响应应包含根文件夹").folder_token,
            "root_token"
        );
    }

    fn folder_meta_body() -> serde_json::Value {
        json!({
            "code": 0,
            "msg": "success",
            "data": {
                "data": {
                    "folder_token": "folder_token",
                    "title": "资料",
                    "folder_type": "folder",
                    "create_time": 1,
                    "update_time": 2,
                    "owner": null
                }
            }
        })
    }

    #[tokio::test]
    async fn explorer_v2_execute_covers_remaining_requests() {
        let (server, config, option) = tenant_test_transport().await;
        Mock::given(method("GET"))
            .and(path(
                "/open-apis/drive/explorer/v2/folder/folder_token/meta",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(folder_meta_body()))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/open-apis/drive/explorer/v2/file/folder_token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": { "data": { "file_token": "file_1", "title": "doc", "doc_type": "docx", "create_time": 1 } }
            })))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/open-apis/drive/explorer/v2/file/copy/files/file_1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": { "data": { "file_token": "file_2", "title": "copy" } }
            })))
            .mount(&server)
            .await;
        Mock::given(method("DELETE"))
            .and(path("/open-apis/drive/explorer/v2/file/docs/doc_1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": { "data": { "success": true, "error": null } }
            })))
            .mount(&server)
            .await;
        Mock::given(method("DELETE"))
            .and(path("/open-apis/drive/explorer/v2/file/spreadsheets/sht_1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": { "data": { "success": true, "error": null } }
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/open-apis/drive/v1/files"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "files": [{ "token": "file_1", "name": "Alpha", "type": "folder", "created_time": "1", "modified_time": "2" }],
                    "has_more": false,
                    "next_page_token": null
                }
            })))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/open-apis/drive/explorer/v2/folder/folder_token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": { "data": { "folder_token": "new_folder", "title": "子目录", "create_time": 1 } }
            })))
            .mount(&server)
            .await;

        GetFolderMetaRequest::new(config.clone(), "folder_token")
            .execute()
            .await
            .expect("folder meta");
        CreateFileRequest::new(
            config.clone(),
            "folder_token",
            CreateFileParams {
                title: "doc".into(),
                parent_type: "docx".into(),
                file_extension: None,
            },
        )
        .execute()
        .await
        .expect("create file");
        CopyFileRequest::new(
            config.clone(),
            "file_1",
            CopyFileParams {
                folder_token: "folder_token".into(),
                name: Some("copy".into()),
            },
        )
        .execute()
        .await
        .expect("copy");
        DeleteDocRequest::new(config.clone(), "doc_1")
            .execute()
            .await
            .expect("delete doc");
        DeleteSheetRequest::new(config.clone(), "sht_1")
            .execute()
            .await
            .expect("delete sheet");
        GetFolderChildrenRequest::new(
            config.clone(),
            "folder_token",
            Some(GetFolderChildrenParams {
                page_size: Some(20),
                page_token: None,
                doc_type: Some("folder".into()),
            }),
        )
        .execute()
        .await
        .expect("children");
        CreateFolderRequest::new(
            config,
            "folder_token",
            CreateFolderParams {
                title: "子目录".into(),
            },
        )
        .execute_with_options(option)
        .await
        .expect("create folder");

        assert_eq!(FolderMetaResponse::data_format(), ResponseFormat::Data);
        assert_eq!(CreateFileResponse::data_format(), ResponseFormat::Data);
        assert_eq!(CopyFileResponse::data_format(), ResponseFormat::Data);
        assert_eq!(
            GetFolderChildrenResponse::data_format(),
            ResponseFormat::Data
        );
        assert_eq!(CreateFolderResponse::data_format(), ResponseFormat::Data);
        assert_eq!(DeleteFileResponse::data_format(), ResponseFormat::Data);
    }

    #[tokio::test]
    async fn explorer_v2_rejects_blank_tokens() {
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .build();
        assert!(
            GetFolderMetaRequest::new(config.clone(), "  ")
                .execute()
                .await
                .is_err()
        );
        assert!(
            CreateFileRequest::new(
                config.clone(),
                "folder",
                CreateFileParams {
                    title: " ".into(),
                    parent_type: "docx".into(),
                    file_extension: None,
                },
            )
            .execute()
            .await
            .is_err()
        );
    }
}

#[cfg(test)]
mod offline_forty_sixth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn offline_mock_config(base: String) -> Config {
        Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(base)
            .enable_token_cache(false)
            .build()
    }

    #[tokio::test]
    async fn offline_explorer_v2_remaining() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/drive/explorer/v2/root_folder/meta"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "data": {
                    "folder_token": "root46",
                    "title": "我的空间",
                    "folder_type": "root",
                    "create_time": 1,
                    "update_time": 2,
                    "owner": null
                }}
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/open-apis/drive/v1/files"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": {
                    "files": [{ "token": "file46", "name": "Alpha", "type": "folder", "created_time": "1", "modified_time": "2" }],
                    "has_more": false
                }
            })))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/open-apis/drive/explorer/v2/folder/folder46"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "data": { "folder_token": "new46", "title": "子目录", "create_time": 1 } }
            })))
            .mount(&server)
            .await;

        let config = offline_mock_config(server.uri());
        GetRootFolderMetaRequest::new(config.clone())
            .execute()
            .await
            .expect("root");
        GetFolderChildrenRequest::new(
            config.clone(),
            "folder46",
            Some(GetFolderChildrenParams {
                page_size: Some(20),
                page_token: None,
                doc_type: Some("folder".into()),
            }),
        )
        .execute()
        .await
        .expect("children");
        CreateFolderRequest::new(
            config,
            "folder46",
            CreateFolderParams {
                title: "子目录".into(),
            },
        )
        .execute()
        .await
        .expect("folder");
    }
}

#[cfg(test)]
mod unit84_folder_children_without_doc_type {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit84_folder_children_without_doc_type() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/drive/v1/files"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "files": [{
                        "token": "file084",
                        "name": "清单",
                        "type": "docx",
                        "created_time": "1",
                        "modified_time": "2"
                    }],
                    "has_more": false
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
        let without_params = GetFolderChildrenRequest::new(config.clone(), "folder084", None)
            .execute()
            .await
            .expect("folder children without params");
        let items = without_params.data.expect("children data").items;
        assert_eq!(items[0].file_token, "file084");
        assert_eq!(items[0].title, "清单");
        let without_doc_type = GetFolderChildrenRequest::new(
            config,
            "folder084",
            Some(GetFolderChildrenParams {
                page_size: Some(20),
                page_token: None,
                doc_type: None,
            }),
        )
        .execute()
        .await
        .expect("folder children without doc type");
        assert_eq!(
            without_doc_type.data.expect("children data").items[0].doc_type,
            "docx"
        );
        let received = server.received_requests().await.unwrap_or_default();
        assert!(
            received[0]
                .url
                .query()
                .unwrap_or("")
                .contains("folder_token=folder084")
        );
        assert!(!received[0].url.query().unwrap_or("").contains("type="));
        let second = received[1].url.query().unwrap_or("");
        assert!(second.contains("page_size=20"), "{second}");
        assert!(!second.contains("type="), "{second}");
    }
}
