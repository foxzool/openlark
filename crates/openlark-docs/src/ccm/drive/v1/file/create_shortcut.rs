//! 创建文件快捷方式
//!
//! 创建文件快捷方式，用于访问云空间的文件。
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/drive-v1/file/create_shortcut>

use openlark_core::{
    SDKResult,
    api::{ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required,
};
use serde::{Deserialize, Serialize};

use crate::common::{api_endpoints::DriveApi, api_utils::*};

/// 创建文件快捷方式请求体
///
/// 字段与官方文档对齐：`parent_token`、`refer_entity` 必填。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateFileShortcutRequestBody {
    /// 目标父文件夹的 token
    pub parent_token: String,
    /// 源文件的信息
    pub refer_entity: ReferEntity,
}

/// 创建文件快捷方式响应（data）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateFileShortcutResponse {
    /// 快捷方式
    pub succ_shortcut_node: ShortcutNode,
}

/// 快捷方式文件信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortcutNode {
    /// 文件的 token
    pub token: String,
    /// 文件名
    pub name: String,
    /// 文件类型，可选值参照请求体的 refer_type
    #[serde(rename = "type")]
    pub r#type: String,
    /// 父文件夹的 token
    pub parent_token: String,
    /// 访问链接
    pub url: String,
    /// 快捷方式的源文件信息
    pub shortcut_info: CreateShortcutInfo,
    /// 文件创建时间
    pub created_time: String,
    /// 文件最近修改时间
    pub modified_time: String,
    /// 文件所有者
    pub owner_id: String,
}

/// 快捷方式的源文件信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateShortcutInfo {
    /// 快捷方式对应的源文件类型，可选值参照请求体的 refer_type
    pub target_type: String,
    /// 快捷方式指向的源文件 token
    pub target_token: String,
}

impl ApiResponseTrait for CreateFileShortcutResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 创建文件快捷方式请求
#[derive(Debug, Clone, Serialize)]
pub struct CreateFileShortcutRequest {
    #[serde(skip)]
    config: Config,
    /// 用户 ID 类型（默认 open_id）
    #[serde(skip)]
    pub user_id_type: Option<String>,
    /// 目标父文件夹的 token
    pub parent_token: String,
    /// 源文件的信息
    pub refer_entity: ReferEntity,
}

/// 源文件的信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferEntity {
    /// 源文件的 token
    pub refer_token: String,
    /// 源文件的类型
    pub refer_type: String,
}

impl CreateFileShortcutRequest {
    /// 创建新的请求实例
    pub fn new(
        config: Config,
        parent_token: impl Into<String>,
        refer_token: impl Into<String>,
        refer_type: impl Into<String>,
    ) -> Self {
        Self {
            config,
            user_id_type: None,
            parent_token: parent_token.into(),
            refer_entity: ReferEntity {
                refer_token: refer_token.into(),
                refer_type: refer_type.into(),
            },
        }
    }

    /// 设置 `user_id_type`。
    pub fn user_id_type(mut self, user_id_type: impl Into<String>) -> Self {
        self.user_id_type = Some(user_id_type.into());
        self
    }

    /// 执行创建文件快捷方式操作
    pub async fn execute(self) -> SDKResult<CreateFileShortcutResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<CreateFileShortcutResponse> {
        validate_required!(self.parent_token, "parent_token 不能为空");
        if self.refer_entity.refer_token.is_empty() {
            return Err(openlark_core::error::validation_error(
                "refer_entity.refer_token",
                "refer_token 不能为空",
            ));
        }
        if self.refer_entity.refer_type.is_empty() {
            return Err(openlark_core::error::validation_error(
                "refer_entity.refer_type",
                "refer_type 不能为空",
            ));
        }
        match self.refer_entity.refer_type.as_str() {
            "file" | "docx" | "bitable" | "doc" | "sheet" | "mindnote" | "slides" => {}
            _ => {
                return Err(openlark_core::error::validation_error(
                    "refer_entity.refer_type",
                    "refer_type 仅支持 file/docx/bitable/doc/sheet/mindnote/slides",
                ));
            }
        }
        if let Some(user_id_type) = &self.user_id_type {
            match user_id_type.as_str() {
                "open_id" | "union_id" | "user_id" => {}
                _ => {
                    return Err(openlark_core::error::validation_error(
                        "user_id_type",
                        "user_id_type 仅支持 open_id/union_id/user_id",
                    ));
                }
            }
        }

        let api_endpoint = DriveApi::CreateShortcut;
        let mut request = api_endpoint.to_request::<CreateFileShortcutResponse>();

        if let Some(user_id_type) = &self.user_id_type {
            request = request.query("user_id_type", user_id_type);
        }

        request = request.body(serialize_params(
            &CreateFileShortcutRequestBody {
                parent_token: self.parent_token,
                refer_entity: self.refer_entity,
            },
            "创建文件快捷方式",
        )?);

        Transport::request_typed(request, &self.config, Some(option), "创建文件快捷方式").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_file_shortcut_request() {
        let config = Config::default();
        let request = CreateFileShortcutRequest::new(config, "fld_xxx", "dox_xxx", "docx")
            .user_id_type("open_id");

        assert_eq!(request.parent_token, "fld_xxx");
        assert_eq!(request.refer_entity.refer_token, "dox_xxx");
        assert_eq!(request.refer_entity.refer_type, "docx");
        assert_eq!(request.user_id_type, Some("open_id".to_string()));
    }

    #[test]
    fn test_response_trait_implementation() {
        assert_eq!(
            CreateFileShortcutResponse::data_format(),
            ResponseFormat::Data
        );
    }
}

#[cfg(test)]
mod offline_eleventh_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_create_file_shortcut_execute_and_validation() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/drive/v1/files/create_shortcut"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": {
                    "succ_shortcut_node": {
                        "token": "sc",
                        "name": "快捷",
                        "type": "docx",
                        "parent_token": "fld",
                        "url": "https://example.com",
                        "shortcut_info": { "target_type": "docx", "target_token": "dox" },
                        "created_time": "1",
                        "modified_time": "2",
                        "owner_id": "ou"
                    }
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
        CreateFileShortcutRequest::new(config.clone(), "fld", "dox", "docx")
            .user_id_type("open_id")
            .execute()
            .await
            .expect("shortcut");
        CreateFileShortcutRequest::new(config, "fld", "dox", "docx")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("shortcut options");
        let blank = Config::builder().app_id("a").app_secret("b").build();
        for request in [
            CreateFileShortcutRequest::new(blank.clone(), "", "dox", "docx"),
            CreateFileShortcutRequest::new(blank.clone(), "fld", "", "docx"),
            CreateFileShortcutRequest::new(blank.clone(), "fld", "dox", ""),
            CreateFileShortcutRequest::new(blank.clone(), "fld", "dox", "wiki"),
            CreateFileShortcutRequest::new(blank, "fld", "dox", "docx").user_id_type("chat_id"),
        ] {
            assert!(request.execute().await.is_err());
        }
    }
}
