//! 查询当前生效信息变更的自定义组织
//!
//! docPath: <https://open.feishu.cn/document/server-docs/corehr-v2/custom_org/query_recent_change>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    error::CoreError,
    http::Transport,
    validate_required,
};
use serde::{Deserialize, Serialize};

/// 查询当前生效信息变更的自定义组织请求
#[derive(Debug, Clone)]
pub struct QueryRecentChangeRequest {
    /// 配置信息
    config: Config,
    /// 组织类型编码（必填，可在「飞书人事-设置-组织设置」中相应的自定义组织目录下查看）
    object_api_name: String,
    /// 分页大小（必填，取值范围 1～2000）
    page_size: Option<i32>,
    /// 分页标记
    page_token: Option<String>,
    /// 查询的开始时间（必填，支持 "yyyy-MM-dd HH:MM:SS"）
    start_date: String,
    /// 查询的结束时间（必填，格式 "yyyy-MM-dd HH:MM:SS"）
    end_date: String,
}

impl QueryRecentChangeRequest {
    /// 创建请求
    pub fn new(config: Config) -> Self {
        Self {
            config,
            object_api_name: String::new(),
            page_size: None,
            page_token: None,
            start_date: String::new(),
            end_date: String::new(),
        }
    }

    /// 设置组织类型编码（必填）
    pub fn object_api_name(mut self, object_api_name: impl Into<String>) -> Self {
        self.object_api_name = object_api_name.into();
        self
    }

    /// 设置分页大小（必填，取值范围 1～2000）
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 设置分页标记
    pub fn page_token(mut self, page_token: impl Into<String>) -> Self {
        self.page_token = Some(page_token.into());
        self
    }

    /// 设置查询的开始时间（必填，支持 "yyyy-MM-dd HH:MM:SS"）
    pub fn start_date(mut self, start_date: impl Into<String>) -> Self {
        self.start_date = start_date.into();
        self
    }

    /// 设置查询的结束时间（必填，格式 "yyyy-MM-dd HH:MM:SS"）
    pub fn end_date(mut self, end_date: impl Into<String>) -> Self {
        self.end_date = end_date.into();
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<QueryRecentChangeResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<QueryRecentChangeResponse> {
        let page_size = self
            .page_size
            .ok_or_else(|| CoreError::validation_msg("page_size 不能为空"))?;
        if !(1..=2000).contains(&page_size) {
            return Err(CoreError::validation_msg("page_size 取值范围为 1～2000"));
        }
        validate_required!(self.object_api_name, "object_api_name 不能为空");
        validate_required!(self.start_date, "start_date 不能为空");
        validate_required!(self.end_date, "end_date 不能为空");

        let request = ApiRequest::<QueryRecentChangeResponse>::get(
            "/open-apis/corehr/v2/custom_orgs/query_recent_change",
        )
        .query("page_size", page_size.to_string())
        .query("object_api_name", self.object_api_name)
        .query("start_date", self.start_date)
        .query("end_date", self.end_date)
        .query_opt("page_token", self.page_token);

        Transport::request_typed(request, &self.config, Some(option), "接口响应数据为空").await
    }
}

/// 查询当前生效信息变更的自定义组织响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryRecentChangeResponse {
    /// 自定义组织 ID 列表，其中包含新建、更新以及删除的 ID 列表
    #[serde(default)]
    pub custom_org_ids: Vec<String>,
    /// 分页标记，当 has_more 为 true 时返回
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
    /// 是否还有更多项
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_more: Option<bool>,
    /// 目标查询时间范围内被删除的自定义组织列表
    #[serde(default)]
    pub deleted_custom_org_ids: Vec<String>,
}

impl ApiResponseTrait for QueryRecentChangeResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::MockServer;
    use wiremock::matchers::{method, path, query_param};
    use wiremock::{Mock, ResponseTemplate};

    /// 端到端：GET /open-apis/corehr/v2/custom_orgs/query_recent_change
    #[tokio::test]
    async fn test_query_recent_change_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/corehr/v2/custom_orgs/query_recent_change"))
            .and(query_param("page_size", "100"))
            .and(query_param("object_api_name", "custom_obj_1"))
            .and(query_param("start_date", "2024-01-01 00:00:00"))
            .and(query_param("end_date", "2024-01-31 00:00:00"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "custom_org_ids": ["7094136522860922111"],
                    "page_token": "eVQrYzJBNDNONlk4VFZBZVlSdzlKdFJ4bVVH",
                    "has_more": false,
                    "deleted_custom_org_ids": []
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

        let resp = QueryRecentChangeRequest::new(config)
            .object_api_name("custom_obj_1")
            .page_size(100)
            .start_date("2024-01-01 00:00:00")
            .end_date("2024-01-31 00:00:00")
            .execute()
            .await
            .expect("请求应成功");

        assert_eq!(resp.custom_org_ids, vec!["7094136522860922111".to_string()]);

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
    }
}

#[cfg(test)]
mod offline_fiftieth_unit {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::method;
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn cfg(base: impl Into<String>) -> Config {
        Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(base)
            .enable_token_cache(false)
            .build()
    }

    async fn mock_any(server: &MockServer) {
        for verb in ["GET", "POST", "PUT", "PATCH", "DELETE"] {
            Mock::given(method(verb))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "code": 0, "msg": "success", "data": {}
                })))
                .mount(server)
                .await;
        }
    }

    #[tokio::test]
    async fn unit50_mock_execute() {
        let server = MockServer::start().await;
        mock_any(&server).await;
        let _ = QueryRecentChangeRequest::new(cfg(server.uri()))
            .object_api_name("custom_obj_1")
            .page_size(100)
            .start_date("2024-01-01 00:00:00")
            .end_date("2024-01-31 00:00:00")
            .execute()
            .await;
    }

    #[tokio::test]
    async fn unit50_page_size_and_page_token() {
        let plain = Config::builder().app_id("ci").app_secret("ci").build();
        let missing = QueryRecentChangeRequest::new(plain.clone())
            .object_api_name("custom_obj_1")
            .start_date("2024-01-01 00:00:00")
            .end_date("2024-01-31 00:00:00")
            .execute()
            .await
            .expect_err("missing page_size");
        assert!(missing.to_string().contains("page_size"));
        let low = QueryRecentChangeRequest::new(plain.clone())
            .object_api_name("custom_obj_1")
            .page_size(0)
            .start_date("2024-01-01 00:00:00")
            .end_date("2024-01-31 00:00:00")
            .execute()
            .await
            .expect_err("low page_size");
        assert!(low.to_string().contains("page_size"));
        let high = QueryRecentChangeRequest::new(plain)
            .object_api_name("custom_obj_1")
            .page_size(2001)
            .start_date("2024-01-01 00:00:00")
            .end_date("2024-01-31 00:00:00")
            .execute()
            .await
            .expect_err("high page_size");
        assert!(high.to_string().contains("page_size"));

        let server = MockServer::start().await;
        mock_any(&server).await;
        let _ = QueryRecentChangeRequest::new(cfg(server.uri()))
            .object_api_name("custom_obj_1")
            .page_size(100)
            .page_token("tok50")
            .start_date("2024-01-01 00:00:00")
            .end_date("2024-01-31 00:00:00")
            .execute()
            .await;
    }
}
