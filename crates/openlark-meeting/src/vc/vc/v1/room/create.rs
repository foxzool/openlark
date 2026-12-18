//! 创建会议室
//!
//! docPath: <https://open.feishu.cn/document/server-docs/vc-v1/room/create>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    req_option::RequestOption,
};
use serde::{Deserialize, Serialize};

use crate::common::api_endpoints::VcApiV1;

/// 创建会议室请求
#[derive(Debug, Clone)]
pub struct CreateRoomRequest {
    /// 配置信息
    config: Config,
}

/// 创建会议室响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreateRoomResponse {
    /// 会议室 ID
    pub room_id: String,
}

impl ApiResponseTrait for CreateRoomResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl CreateRoomRequest {
    /// 创建新的请求
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/server-docs/vc-v1/room/create>
    pub async fn execute(self, body: serde_json::Value) -> SDKResult<CreateRoomResponse> {
        self.execute_with_options(body, RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        body: serde_json::Value,
        option: RequestOption,
    ) -> SDKResult<CreateRoomResponse> {
        let api_endpoint = VcApiV1::RoomCreate;
        let api_request: ApiRequest<CreateRoomResponse> =
            ApiRequest::post(api_endpoint.to_url()).body(serde_json::to_vec(&body)?);

        Transport::request_typed(api_request, &self.config, Some(option), "创建会议室").await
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
        let request = CreateRoomRequest::new(config.clone());
        let _ = request;
    }
}

#[cfg(test)]
mod offline_thirty_eighth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_room_create() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/vc/v1/rooms"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "room_id": "room1" }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let body = serde_json::json!({ "name": "会议室" });
        CreateRoomRequest::new(config.clone())
            .execute(body.clone())
            .await
            .expect("create");
        CreateRoomRequest::new(config)
            .execute_with_options(body, RequestOption::default())
            .await
            .expect("options");
        assert_eq!(CreateRoomResponse::data_format(), ResponseFormat::Data);
    }
}
