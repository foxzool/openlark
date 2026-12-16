//! 创建知识空间
//!
//! 此接口用于创建知识空间。
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/wiki-v2/space/create>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required,
};
use serde::{Deserialize, Serialize};

use super::super::models::WikiSpace;
use crate::common::{api_endpoints::WikiApiV2, api_utils::*};

/// 创建知识空间请求（流式 Builder 模式）
///
/// 用于创建新的知识空间。
pub struct CreateWikiSpaceRequest {
    config: Config,
    /// 知识空间名称
    name: String,
    /// 知识空间描述
    description: Option<String>,
    /// 是否开启知识库分享（可选）
    ///
    /// 官方字段 `open_sharing`：开启后知识库可被组织外用户访问。
    open_sharing: Option<String>,
}

/// 创建知识空间请求体（内部使用）
#[derive(Debug, Clone, Serialize, Deserialize)]
struct CreateWikiSpaceRequestBody {
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    open_sharing: Option<String>,
}

/// 创建知识空间响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateWikiSpaceResponse {
    /// 知识空间信息
    pub space: Option<WikiSpace>,
}

impl ApiResponseTrait for CreateWikiSpaceResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl CreateWikiSpaceRequest {
    /// 创建创建知识空间请求
    pub fn new(config: Config) -> Self {
        Self {
            config,
            name: String::new(),
            description: None,
            open_sharing: None,
        }
    }

    /// 设置知识空间名称
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    /// 设置知识空间描述
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// 设置是否开启知识库分享（官方字段 `open_sharing`）
    pub fn open_sharing(mut self, open_sharing: impl Into<String>) -> Self {
        self.open_sharing = Some(open_sharing.into());
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<CreateWikiSpaceResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<CreateWikiSpaceResponse> {
        // ===== 参数校验 =====
        validate_required!(self.name, "知识空间名称不能为空");

        // ===== 构建请求 =====
        let api_endpoint = WikiApiV2::SpaceCreate;

        let request_body = CreateWikiSpaceRequestBody {
            name: self.name,
            description: self.description,
            open_sharing: self.open_sharing,
        };

        let api_request: ApiRequest<CreateWikiSpaceResponse> = api_endpoint
            .to_request()
            .body(serialize_params(&request_body, "创建知识空间")?);

        // ===== 发送请求 =====
        Transport::request_typed(api_request, &self.config, Some(option), "创建知识空间").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 测试构建器模式 - 创建知识空间
    #[test]
    fn test_create_wiki_space_builder() {
        let config = Config::default();
        let request = CreateWikiSpaceRequest::new(config)
            .name("测试知识库")
            .description("这是一个测试知识库");

        assert_eq!(request.name, "测试知识库");
        assert_eq!(request.description, Some("这是一个测试知识库".to_string()));
    }

    /// 测试只有名称的创建请求
    #[test]
    fn test_create_wiki_space_name_only() {
        let config = Config::default();
        let request = CreateWikiSpaceRequest::new(config).name("简单知识库");

        assert_eq!(request.name, "简单知识库");
        assert!(request.description.is_none());
    }

    /// 测试响应数据结构
    #[test]
    fn test_create_wiki_space_response() {
        let response = CreateWikiSpaceResponse { space: None };

        assert!(response.space.is_none());
    }

    /// 测试响应trait实现
    #[test]
    fn test_response_trait() {
        assert_eq!(CreateWikiSpaceResponse::data_format(), ResponseFormat::Data);
    }

    /// 测试空描述场景
    #[test]
    fn test_empty_description() {
        let config = Config::default();
        let request = CreateWikiSpaceRequest::new(config)
            .name("知识库")
            .description("");

        assert_eq!(request.description, Some("".to_string()));
    }

    /// 测试长描述
    #[test]
    fn test_long_description() {
        let config = Config::default();
        let long_desc = "这是一个很长的描述，".repeat(10);
        let request = CreateWikiSpaceRequest::new(config)
            .name("知识库")
            .description(&long_desc);

        assert_eq!(request.description.unwrap().len(), long_desc.len());
    }
}

#[cfg(test)]
mod offline_twenty_ninth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_wiki_space_create() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(CreateWikiSpaceRequest::new(config).execute().await.is_err());
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/wiki/v2/spaces"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        CreateWikiSpaceRequest::new(config.clone())
            .name("知识库")
            .description("描述")
            .open_sharing("open")
            .execute()
            .await
            .expect("create");
        CreateWikiSpaceRequest::new(config)
            .name("知识库")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
