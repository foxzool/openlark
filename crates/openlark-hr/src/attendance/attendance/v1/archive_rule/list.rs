//! 查询所有归档规则
//!
//! docPath: <https://open.feishu.cn/document/server-docs/attendance-v1/archive_rule/list>

use crate::common::shared_models::I18nMap;
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
};
use serde::{Deserialize, Serialize};

/// 查询所有归档规则请求
#[derive(Debug, Clone)]
pub struct ListRequest {
    /// 分页大小（可选，默认 50，最大 100）
    page_size: Option<i32>,
    /// 分页标记（可选）
    page_token: Option<String>,
    /// 配置信息
    config: Config,
}

impl ListRequest {
    /// 创建请求
    pub fn new(config: Config) -> Self {
        Self {
            page_size: None,
            page_token: None,
            config,
        }
    }

    /// 设置分页大小（可选，默认 50，最大 100）
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 设置分页标记（可选）
    pub fn page_token(mut self, page_token: String) -> Self {
        self.page_token = Some(page_token);
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<ListResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带自定义选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<ListResponse> {
        use crate::common::api_endpoints::AttendanceApiV1;

        // 1. 构建端点
        let api_endpoint = AttendanceApiV1::ArchiveRuleList;
        let mut request = ApiRequest::<ListResponse>::get(api_endpoint.to_url());

        // 2. 添加查询参数（可选）
        if let Some(page_size) = self.page_size {
            request = request.query("page_size", page_size.to_string());
        }
        if let Some(ref page_token) = self.page_token {
            request = request.query("page_token", page_token);
        }

        // 3. 发送请求
        Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "查询所有归档规则响应数据为空",
        )
        .await
    }
}

/// 查询所有归档规则响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ListResponse {
    /// 归档规则列表
    pub items: Vec<ArchiveRule>,
    /// 是否有更多数据
    pub has_more: bool,
    /// 分页标记，用于获取下一页数据
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
}

/// 归档规则（官方 `archive_report_meta`）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ArchiveRule {
    /// 归档报表规则 ID，可用于查询归档报表表头
    pub archive_rule_id: String,
    /// 归档报表名称（i18n_map）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archive_rule_name: Option<I18nMap>,
    /// 引用报表 ID（暂时无用）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub report_id: Option<String>,
    /// 引用报表名称（i18n_map）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub report_name: Option<I18nMap>,
}

impl ApiResponseTrait for ListResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;
    use openlark_core::config::Config;
    use openlark_core::testing::prelude::TestConfigBuilder;

    #[test]
    fn test_list_request_builder_new() {
        let request = ListRequest::new(TestConfigBuilder::new().build()).page_size(1);
        let _ = request;
    }
    /// 端到端：Builder→execute→Transport→mock→assert 响应解析 + 实际请求形状。
    #[tokio::test]
    async fn test_attendance_v1_archive_rule_list_returns_data_on_success() {
        use serde_json::json;
        use wiremock::MockServer;
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, ResponseTemplate};

        let server = MockServer::start().await;
        // 官方响应示例形状：data.items[]（report_id/report_name/archive_rule_id/archive_rule_name）
        let data_body: serde_json::Value = serde_json::from_str(
            r#"{"items": [{"report_id": "7341290237441605652", "report_name": {"zh": "1", "en": "alice", "ja": "1"}, "archive_rule_id": "7341290237441605652", "archive_rule_name": {"zh": "1", "en": "alice", "ja": "1"}}], "page_token": "xxx", "has_more": true}"#,
        )
        .unwrap();
        Mock::given(method("GET"))
            .and(path("/open-apis/attendance/v1/archive_rule"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": data_body
            })))
            .mount(&server)
            .await;

        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();

        let data = ListRequest::new(config)
            .execute()
            .await
            .expect("attendance_v1_archive_rule_list 应成功");

        assert_eq!(data.items.len(), 1);
        assert_eq!(data.items[0].archive_rule_id, "7341290237441605652");
        assert_eq!(
            data.items[0]
                .archive_rule_name
                .as_ref()
                .and_then(|n| n.zh.as_deref()),
            Some("1")
        );
        assert_eq!(
            data.items[0]
                .report_name
                .as_ref()
                .and_then(|n| n.en.as_deref()),
            Some("alice")
        );
        assert!(data.has_more);

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(
            received[0].url.path(),
            "/open-apis/attendance/v1/archive_rule"
        );
    }
}

#[cfg(test)]
mod offline_fifty_second_reachable {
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
    async fn unit52_archive_rule_page_token() {
        let server = MockServer::start().await;
        mock_any(&server).await;
        let _ = ListRequest::new(cfg(server.uri()))
            .page_size(20)
            .page_token("tok52".into())
            .execute()
            .await;
    }
}
