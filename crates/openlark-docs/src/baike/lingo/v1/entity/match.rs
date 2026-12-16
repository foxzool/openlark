//! 精准搜索词条
//!
//! docPath: <https://open.feishu.cn/document/lingo-v1/entity/match>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    req_option::RequestOption,
    validate_required,
};
use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};

use crate::common::api_endpoints::LingoApiV1;

/// 匹配字段（schema: TermType）
#[derive(Debug, Clone, Copy, Serialize_repr, Deserialize_repr, PartialEq, Eq)]
#[repr(i32)]
pub enum TermType {
    /// 词条名
    MainKey = 0,
    /// 全称
    FullName = 1,
    /// 别名
    Alias = 2,
}

/// 匹配结果项（match_info）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchInfo {
    /// 词条 ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity_id: Option<String>,
    /// 匹配中的字段
    #[serde(rename = "type")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub term_type: Option<TermType>,
}

/// 精准搜索词条响应（data）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchEntityResp {
    /// 搜索结果
    #[serde(default)]
    pub results: Vec<MatchInfo>,
}

impl ApiResponseTrait for MatchEntityResp {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 精准搜索词条请求体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchEntityBody {
    /// 搜索关键词，将与词条名、别名进行精准匹配
    pub word: String,
}

/// 精准搜索词条请求
pub struct MatchEntityRequest {
    config: Config,
    repo_id: Option<String>,
    body: MatchEntityBody,
}

impl MatchEntityRequest {
    /// 创建新的实例。
    pub fn new(config: Config, word: impl Into<String>) -> Self {
        Self {
            config,
            repo_id: None,
            body: MatchEntityBody { word: word.into() },
        }
    }

    /// 词库ID（不传时默认在全员词库内搜索）
    pub fn repo_id(mut self, repo_id: impl Into<String>) -> Self {
        self.repo_id = Some(repo_id.into());
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<MatchEntityResp> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(self, option: RequestOption) -> SDKResult<MatchEntityResp> {
        validate_required!(self.body.word, "word 不能为空");

        let body = serde_json::to_value(&self.body).map_err(|e| {
            openlark_core::error::serialization_error("序列化精准搜索词条请求体失败", Some(e))
        })?;

        let mut api_request: ApiRequest<MatchEntityResp> =
            LingoApiV1::EntityMatch.to_request().body(body);
        if let Some(repo_id) = &self.repo_id {
            api_request = api_request.query("repo_id", repo_id);
        }

        Transport::request_typed(api_request, &self.config, Some(option), "精准搜索词条").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_match_entity_request_builder() {
        let config = Config::default();
        let request = MatchEntityRequest::new(config, "search_term").repo_id("repo_123");

        assert_eq!(request.body.word, "search_term");
        assert_eq!(request.repo_id, Some("repo_123".to_string()));
    }

    #[test]
    fn test_match_entity_request_minimal() {
        let config = Config::default();
        let request = MatchEntityRequest::new(config, "keyword");

        assert_eq!(request.body.word, "keyword");
        assert!(request.repo_id.is_none());
    }

    #[test]
    fn test_match_entity_request_with_string() {
        let config = Config::default();
        let word = String::from("search_word");
        let request = MatchEntityRequest::new(config, word);

        assert_eq!(request.body.word, "search_word");
    }

    #[test]
    fn test_match_entity_request_chinese() {
        let config = Config::default();
        let request = MatchEntityRequest::new(config, "中文搜索").repo_id("词库ID");

        assert_eq!(request.body.word, "中文搜索");
        assert_eq!(request.repo_id, Some("词库ID".to_string()));
    }

    #[test]
    fn test_term_type_enum() {
        assert_eq!(TermType::MainKey as i32, 0);
        assert_eq!(TermType::FullName as i32, 1);
        assert_eq!(TermType::Alias as i32, 2);
    }
}

#[cfg(test)]
mod offline_thirty_fourth_unit {
    use super::*;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_lingo_entity_match() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(MatchEntityRequest::new(config, "").execute().await.is_err());
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path_regex(r"^/open-apis/lingo/v1/entities/match"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "results": [] }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        MatchEntityRequest::new(config.clone(), "词条")
            .repo_id("repo")
            .execute()
            .await
            .expect("match");
        MatchEntityRequest::new(config, "词条")
            .execute_with_options(RequestOption::default())
            .await
            .expect("options");
    }
}
