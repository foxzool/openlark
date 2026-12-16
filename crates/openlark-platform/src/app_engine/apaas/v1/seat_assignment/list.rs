//! 查询席位分配详情
//!
//! 文档: <https://open.feishu.cn/document/apaas-v1/seat_assignment/list>
//! docPath: <https://open.feishu.cn/document/apaas-v1/seat_assignment/list>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    req_option::RequestOption,
};
use serde::{Deserialize, Serialize};

/// 查询席位分配详情 Builder
#[derive(Debug, Clone)]
pub struct SeatAssignmentListRequestBuilder {
    config: Config,
    /// 页码
    page: Option<u32>,
    /// 每页数量
    page_size: Option<u32>,
}

impl SeatAssignmentListRequestBuilder {
    /// 创建新的 Builder
    pub fn new(config: Config) -> Self {
        Self {
            config,
            page: None,
            page_size: None,
        }
    }

    /// 设置页码
    pub fn page(mut self, page: u32) -> Self {
        self.page = Some(page);
        self
    }

    /// 设置每页数量
    pub fn page_size(mut self, page_size: u32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<SeatAssignmentListResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用选项执行请求
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<SeatAssignmentListResponse> {
        let url = "/open-apis/apaas/v1/seat_assignments";

        let mut req: ApiRequest<SeatAssignmentListResponse> = ApiRequest::get(url);
        if let Some(page) = self.page {
            req = req.query("page", page.to_string());
        }
        if let Some(page_size) = self.page_size {
            req = req.query("page_size", page_size.to_string());
        }
        Transport::request_typed(req, &self.config, Some(option), "查询席位分配详情").await
    }
}

/// 席位分配信息
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SeatAssignment {
    /// 席位 ID
    #[serde(rename = "seat_id")]
    seat_id: String,
    /// 用户 ID
    #[serde(rename = "user_id")]
    user_id: String,
    /// 席位类型
    #[serde(rename = "seat_type")]
    seat_type: String,
    /// 分配时间
    #[serde(rename = "assigned_time")]
    assigned_time: i64,
    /// 到期时间
    #[serde(rename = "expire_time", skip_serializing_if = "Option::is_none")]
    expire_time: Option<i64>,
}

/// 查询席位分配详情响应
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SeatAssignmentListResponse {
    /// 席位分配列表
    #[serde(rename = "items")]
    pub items: Vec<SeatAssignment>,
    /// 是否有更多
    #[serde(rename = "has_more")]
    pub has_more: bool,
    /// 页码
    #[serde(rename = "page")]
    pub page: u32,
    /// 每页数量
    #[serde(rename = "page_size")]
    pub page_size: u32,
}

impl ApiResponseTrait for SeatAssignmentListResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 旧名兼容别名（将在 v1.0 移除）
#[deprecated(note = "renamed to SeatAssignmentListRequestBuilder, will be removed in v1.0 (#271)")]
pub type SeatAssignmentListBuilder = SeatAssignmentListRequestBuilder;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builder_basic() {
        let config = openlark_core::config::Config::builder()
            .app_id("test_app")
            .app_secret("test_secret")
            .build();
        let request = SeatAssignmentListRequestBuilder::new(config.clone())
            .page(1)
            .page_size(1);
        let _ = request;
    }
}

#[cfg(test)]
mod offline_thirty_third_unit {
    use super::*;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_seat_assignment_list() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path_regex(r"^/open-apis/apaas/v1/seat_assignments"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": { "items": [], "has_more": false, "page": 1, "page_size": 10 }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        SeatAssignmentListRequestBuilder::new(config.clone())
            .page(1)
            .page_size(10)
            .execute()
            .await
            .expect("list");
        SeatAssignmentListRequestBuilder::new(config)
            .execute_with_options(RequestOption::default())
            .await
            .expect("options");
    }
}
