//! 查询应用日志
//!
//! docPath: <https://open.feishu.cn/document/uAjLw4CM/ukTMukTMukTM/spark-v1/app/search_logs>
//!
//! 权限点 `spark:app:read`。Authorization 为 `user_access_token`。

use crate::common::{api_endpoints::SparkApiV1, api_utils::serialize_params};
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    constants::AccessTokenType,
    http::Transport,
    req_option::RequestOption,
    validate_required,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// 日志筛选条件。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SparkSearchLogsFilter {
    /// 日志级别。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub levels: Option<Vec<String>>,
    /// 日志 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log_ids: Option<Vec<String>>,
    /// Trace ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trace_ids: Option<Vec<String>>,
    /// 模块。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modules: Option<Vec<String>>,
    /// 用户 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_ids: Option<Vec<String>>,
    /// 页面路径。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pages: Option<Vec<String>>,
    /// 接口路径。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub apis: Option<Vec<String>>,
    /// 最小耗时（毫秒）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_duration_ms: Option<String>,
    /// 最大耗时（毫秒）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_duration_ms: Option<String>,
    /// 模糊搜索关键词。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyword: Option<String>,
}

/// 查询应用日志请求体。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchLogsBody {
    /// 环境（目前仅支持 `runtime`）。
    pub app_env: String,
    /// 搜索开始时间戳（纳秒）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_timestamp_ns: Option<String>,
    /// 搜索结束时间戳（纳秒）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_timestamp_ns: Option<String>,
    /// 一页大小。
    pub limit: String,
    /// 分页标记。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
    /// 筛选条件。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<SparkSearchLogsFilter>,
    /// 仅返回指定字段。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fetch_fields: Option<Vec<String>>,
}

impl SearchLogsBody {
    /// 校验请求体。
    pub fn validate(&self) -> SDKResult<()> {
        validate_required!(self.app_env, "app_env 不能为空");
        validate_required!(self.limit, "limit 不能为空");
        Ok(())
    }
}

/// 日志属性键值对。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SparkLogAttribute {
    /// 属性名。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// 属性值。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

/// 单条应用日志。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SparkLogItem {
    /// 日志 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// 日志主体。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// 日志级别。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub severity_text: Option<String>,
    /// 时间戳（纳秒）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp_ns: Option<String>,
    /// 日志属性。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attributes: Vec<SparkLogAttribute>,
    /// Span ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span_id: Option<String>,
    /// Trace ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trace_id: Option<String>,
}

/// 查询应用日志响应 `data`。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchLogsResponse {
    /// 日志列表。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub log_items: Vec<SparkLogItem>,
    /// 下一页 token。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page_token: Option<String>,
    /// 是否还有更多项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_more: Option<bool>,
}

impl ApiResponseTrait for SearchLogsResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 查询应用日志请求。
#[derive(Debug, Clone)]
pub struct SearchSparkAppLogsRequest {
    config: Arc<Config>,
    app_id: String,
}

impl SearchSparkAppLogsRequest {
    /// 创建请求构建器。
    pub fn new(config: Arc<Config>, app_id: impl Into<String>) -> Self {
        Self {
            config,
            app_id: app_id.into(),
        }
    }

    /// 执行请求。
    pub async fn execute(self, body: SearchLogsBody) -> SDKResult<SearchLogsResponse> {
        self.execute_with_options(body, RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        body: SearchLogsBody,
        option: RequestOption,
    ) -> SDKResult<SearchLogsResponse> {
        validate_required!(self.app_id, "app_id 不能为空");
        body.validate()?;

        let req: ApiRequest<SearchLogsResponse> =
            ApiRequest::post(SparkApiV1::AppsSearchLogs(self.app_id.clone()).to_url())
                .with_supported_access_token_types(vec![AccessTokenType::User])
                .body(serialize_params(&body, "查询应用日志")?);
        Transport::request_typed(req, &self.config, Some(option), "查询应用日志").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{body_json, method, path},
    };

    fn test_config(base_url: impl Into<String>) -> Arc<Config> {
        Arc::new(
            Config::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .base_url(base_url)
                .enable_token_cache(false)
                .build(),
        )
    }

    fn user_option() -> RequestOption {
        RequestOption::builder()
            .user_access_token("user-token")
            .build()
    }

    fn sample_body() -> SearchLogsBody {
        SearchLogsBody {
            app_env: "runtime".into(),
            start_timestamp_ns: Some("1781233409265000000".into()),
            end_timestamp_ns: Some("1781233409265000000".into()),
            limit: "20".into(),
            page_token: None,
            filter: Some(SparkSearchLogsFilter {
                levels: Some(vec!["INFO".into()]),
                keyword: Some("foo".into()),
                ..Default::default()
            }),
            fetch_fields: Some(vec!["module".into()]),
        }
    }

    #[test]
    fn search_logs_url() {
        assert_eq!(
            SparkApiV1::AppsSearchLogs("app_1".into()).to_url(),
            "/open-apis/spark/v1/apps/app_1/search_logs"
        );
    }

    #[tokio::test]
    async fn search_logs_rejects_empty_app_env() {
        let server = MockServer::start().await;
        let mut body = sample_body();
        body.app_env.clear();
        let result = SearchSparkAppLogsRequest::new(test_config(server.uri()), "app_1")
            .execute(body)
            .await;
        result.expect_err("空 app_env 应失败");
        assert!(
            server
                .received_requests()
                .await
                .unwrap_or_default()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn search_logs_posts_filter_and_pagination() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/spark/v1/apps/app_1/search_logs"))
            .and(body_json(json!({
                "app_env": "runtime",
                "start_timestamp_ns": "1781233409265000000",
                "end_timestamp_ns": "1781233409265000000",
                "limit": "20",
                "filter": {
                    "levels": ["INFO"],
                    "keyword": "foo"
                },
                "fetch_fields": ["module"]
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "log_items": [{
                        "id": "LOG7654111293514976789",
                        "body": "foo",
                        "severity_text": "INFO",
                        "timestamp_ns": "1781233409265000000",
                        "attributes": [{"key": "foo", "value": "bar"}],
                        "span_id": "2235bb0f7cc5bc04",
                        "trace_id": "b14cd821aa8c9775496f6a91a4e73d54"
                    }],
                    "next_page_token": "token",
                    "has_more": true
                }
            })))
            .mount(&server)
            .await;

        let resp = SearchSparkAppLogsRequest::new(test_config(server.uri()), "app_1")
            .execute_with_options(sample_body(), user_option())
            .await
            .expect("查询应用日志应成功");
        assert_eq!(
            resp.log_items[0].id.as_deref(),
            Some("LOG7654111293514976789")
        );
        assert_eq!(resp.has_more, Some(true));
    }
}
