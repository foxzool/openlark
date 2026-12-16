//! 获取词库列表
//!
//! docPath: <https://open.feishu.cn/document/lingo-v1/repo/list>
//! doc: <https://open.feishu.cn/document/uAjLw4CM/ukTMukTMukTM/lingo-v1/repo/list>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    req_option::RequestOption,
};
use serde::{Deserialize, Serialize};

use crate::baike::lingo::v1::models::Repo;
use crate::common::api_endpoints::LingoApiV1;

/// 获取词库列表响应（data）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListRepoResp {
    /// 词库列表
    #[serde(default)]
    pub items: Vec<Repo>,
}

impl ApiResponseTrait for ListRepoResp {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 获取词库列表请求
pub struct ListRepoRequest {
    config: Config,
}

impl ListRepoRequest {
    /// 创建新的实例。
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<ListRepoResp> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(self, option: RequestOption) -> SDKResult<ListRepoResp> {
        let api_request: ApiRequest<ListRepoResp> = LingoApiV1::RepoList.to_request();

        Transport::request_typed(api_request, &self.config, Some(option), "获取词库列表").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_list_repo_request_builder() {
        let config = Config::builder()
            .app_id("test_app")
            .app_secret("test_secret")
            .build();
        let request = ListRepoRequest::new(config);

        // 验证 request 被成功创建且配置正确
        assert_eq!(request.config.app_id(), "test_app");
    }

    #[test]
    fn test_list_repo_request_new() {
        let config = Config::builder()
            .app_id("test_app")
            .app_secret("test_secret")
            .build();
        let request = ListRepoRequest::new(config);

        // 验证 request 被成功创建且配置正确
        assert_eq!(request.config.app_id(), "test_app");
        assert_eq!(request.config.app_secret(), "test_secret");
    }
}

#[cfg(test)]
mod offline_forty_fourth_unit {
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
    async fn offline_lingo_repo_list_remaining() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/lingo/v1/repos"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "items": [] }
            })))
            .mount(&server)
            .await;

        assert_eq!(ListRepoResp::data_format(), ResponseFormat::Data);
        ListRepoRequest::new(offline_mock_config(server.uri()))
            .execute()
            .await
            .expect("list");
        ListRepoRequest::new(offline_mock_config(server.uri()))
            .execute_with_options(RequestOption::default())
            .await
            .expect("options");
    }
}
