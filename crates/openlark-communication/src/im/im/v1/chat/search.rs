//! 搜索对用户或机器人可见的群列表
//!
//! docPath: <https://open.feishu.cn/document/server-docs/group/chat/search>

use openlark_core::{SDKResult, api::ApiRequest, config::Config, http::Transport};

use crate::{endpoints::IM_V1_CHATS, im::v1::message::models::UserIdType};

/// 搜索对用户或机器人可见的群列表请求
///
/// 用于根据关键词搜索用户或机器人可见的群聊列表。
///
/// # 字段说明
///
/// - `config`: 配置信息
/// - `user_id_type`: 用户 ID 类型（可选，默认 open_id）
/// - `query`: 搜索关键词（可选）
/// - `page_token`: 分页标记（可选）
/// - `page_size`: 分页大小（可选，默认 20，最大 100）
///
/// # 示例
///
/// ```rust,ignore
/// use openlark_core::config::Config;
/// use openlark_communication::im::v1::chat::SearchChatsRequest;
/// use openlark_communication::im::v1::message::models::UserIdType;
///
/// let config = Config::builder().app_id("app_id").app_secret("app_secret").build();
/// let request = SearchChatsRequest::new(config)
///     .query("项目群")
///     .user_id_type(UserIdType::OpenId)
///     .page_size(20);
/// let response = request.execute().await?;
/// ```
pub struct SearchChatsRequest {
    config: Config,
    user_id_type: Option<UserIdType>,
    query: Option<String>,
    page_token: Option<String>,
    page_size: Option<i32>,
}

impl SearchChatsRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            user_id_type: None,
            query: None,
            page_token: None,
            page_size: None,
        }
    }

    /// 用户 ID 类型（查询参数，可选，默认 open_id）
    pub fn user_id_type(mut self, user_id_type: UserIdType) -> Self {
        self.user_id_type = Some(user_id_type);
        self
    }

    /// 关键词（查询参数，可选）
    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = Some(query.into());
        self
    }

    /// 分页标记（查询参数，可选）
    pub fn page_token(mut self, page_token: impl Into<String>) -> Self {
        self.page_token = Some(page_token.into());
        self
    }

    /// 分页大小（查询参数，可选，默认 20，最大 100）
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/server-docs/group/chat/search>
    pub async fn execute(self) -> SDKResult<serde_json::Value> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<serde_json::Value> {
        let mut req: ApiRequest<serde_json::Value> =
            ApiRequest::get(format!("{IM_V1_CHATS}/search"));

        if let Some(user_id_type) = self.user_id_type {
            req = req.query("user_id_type", user_id_type.as_str());
        }
        if let Some(query) = self.query {
            req = req.query("query", query);
        }
        if let Some(page_token) = self.page_token {
            req = req.query("page_token", page_token);
        }
        if let Some(page_size) = self.page_size {
            req = req.query("page_size", page_size.to_string());
        }
        Transport::request_typed(
            req,
            &self.config,
            Some(option),
            "搜索对用户或机器人可见的群列表",
        )
        .await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_search_chats_request_builder() {
        let config = Config::default();
        let request = SearchChatsRequest::new(config);
        assert_eq!(request.query, None);
        assert_eq!(request.user_id_type, None);
    }

    #[test]
    fn test_search_chats_request_with_query() {
        let config = Config::default();
        let request = SearchChatsRequest::new(config).query("测试群");
        assert_eq!(request.query, Some("测试群".to_string()));
    }

    #[test]
    fn test_search_chats_request_with_user_id_type() {
        let config = Config::default();
        let request = SearchChatsRequest::new(config)
            .query("项目群")
            .user_id_type(UserIdType::OpenId);
        assert_eq!(request.user_id_type, Some(UserIdType::OpenId));
    }

    #[test]
    fn test_search_chats_request_with_page_size() {
        let config = Config::default();
        let request = SearchChatsRequest::new(config).page_size(50);
        assert_eq!(request.page_size, Some(50));
    }

    #[test]
    fn test_search_chats_request_with_page_token() {
        let config = Config::default();
        let request = SearchChatsRequest::new(config).page_token("token789");
        assert_eq!(request.page_token, Some("token789".to_string()));
    }

    #[test]
    fn test_search_chats_request_with_all_options() {
        let config = Config::default();
        let request = SearchChatsRequest::new(config)
            .query("开发群")
            .user_id_type(UserIdType::UnionId)
            .page_size(100)
            .page_token("token999");
        assert_eq!(request.query, Some("开发群".to_string()));
        assert_eq!(request.user_id_type, Some(UserIdType::UnionId));
        assert_eq!(request.page_size, Some(100));
        assert_eq!(request.page_token, Some("token999".to_string()));
    }
}

#[cfg(test)]
mod unit82_chat_search_without_optional_query {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit82_chat_search_without_optional_query() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/im/v1/chats/search"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "items": [{ "chat_id": "oc_082", "name": "无筛选群" }],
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
        let resp = SearchChatsRequest::new(config)
            .execute()
            .await
            .expect("chat search without optional query");
        assert_eq!(resp["items"][0]["chat_id"], "oc_082");
        assert_eq!(resp["items"][0]["name"], "无筛选群");
        assert_eq!(resp["has_more"], false);
        let received = server.received_requests().await.unwrap_or_default();
        let query = received[0].url.query().unwrap_or("");
        assert!(!query.contains("user_id_type="), "{query}");
        assert!(!query.contains("query="), "{query}");
        assert!(!query.contains("page_token="), "{query}");
        assert!(!query.contains("page_size="), "{query}");
    }
}
