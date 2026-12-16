//! 查询会议室列表
//!
//! docPath: <https://open.feishu.cn/document/server-docs/vc-v1/room/list>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    req_option::RequestOption,
};
use serde::{Deserialize, Serialize};

use crate::common::api_endpoints::VcApiV1;

/// 查询会议室列表请求

#[derive(Debug, Clone)]
pub struct ListRoomRequest {
    /// 配置信息
    config: Config,
    /// 查询参数
    query_params: Vec<(String, String)>,
}

/// 查询会议室列表响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ListRoomResponse {
    /// 会议室列表
    pub rooms: Vec<RoomItem>,
    /// 页码
    pub page_token: Option<String>,
    /// 是否有下一页
    pub has_more: Option<bool>,
}

/// 会议室信息
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RoomItem {
    /// 会议室 ID
    pub room_id: String,
    /// 会议室名称
    pub name: String,
    /// 会议室容量
    pub capacity: i32,
}

impl ApiResponseTrait for ListRoomResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl ListRoomRequest {
    /// 创建新的请求
    pub fn new(config: Config) -> Self {
        Self {
            config,
            query_params: Vec::new(),
        }
    }

    /// 追加查询参数
    pub fn query_param(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.query_params.push((key.into(), value.into()));
        self
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/server-docs/vc-v1/room/list>
    pub async fn execute(self) -> SDKResult<ListRoomResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(self, option: RequestOption) -> SDKResult<ListRoomResponse> {
        let api_endpoint = VcApiV1::RoomList;
        let mut api_request: ApiRequest<ListRoomResponse> = ApiRequest::get(api_endpoint.to_url());

        for (key, value) in self.query_params {
            api_request = api_request.query(key, value);
        }

        Transport::request_typed(api_request, &self.config, Some(option), "查询会议室列表").await
    }
}

/// 查询会议室列表请求构建器

#[derive(Debug, Clone)]
pub struct ListRoomRequestBuilder {
    request: ListRoomRequest,
}

impl ListRoomRequestBuilder {
    /// 创建Builder实例
    pub fn new(config: Config) -> Self {
        Self {
            request: ListRoomRequest::new(config),
        }
    }

    /// 追加查询参数
    pub fn query_param(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.request = self.request.query_param(key, value);
        self
    }

    /// 构建请求
    pub fn build(self) -> ListRoomRequest {
        self.request
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builder_basic() {
        let config = openlark_core::config::Config::builder()
            .app_id("test_app")
            .app_secret("test_secret")
            .build();
        let request = ListRoomRequest::new(config.clone())
            .query_param("key1".to_string(), "value1".to_string())
            .query_param("key2".to_string(), "value2".to_string());
        let _ = request;
    }
}

#[cfg(test)]
mod offline_twenty_eighth_unit {
    use super::*;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_room_list() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path_regex(r"^/open-apis/vc/v1/rooms"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "rooms": [], "has_more": false }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        ListRoomRequest::new(config.clone())
            .query_param("page_size", "10")
            .execute()
            .await
            .expect("list");
        ListRoomRequest::new(config)
            .execute_with_options(RequestOption::default())
            .await
            .expect("options");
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
    async fn offline_room_list_builder_remaining() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/vc/v1/rooms"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "rooms": [], "has_more": false }
            })))
            .mount(&server)
            .await;

        ListRoomRequestBuilder::new(offline_mock_config(server.uri()))
            .query_param("page_size", "10")
            .build()
            .execute()
            .await
            .expect("list");
        ListRoomRequestBuilder::new(offline_mock_config(server.uri()))
            .query_param("page_token", "tok44")
            .build()
            .execute_with_options(RequestOption::default())
            .await
            .expect("options");
    }
}
