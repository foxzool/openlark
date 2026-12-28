//! 查询 AI 用量日志
//!
//! 该接口用于按指定时间范围，分页查询当前租户的 AI 用量日志，帮助你了解 AI 用量的发生时间、
//! 使用主体、使用场景、消耗的额度类型及使用量等信息。
//!
//! docPath: <https://open.feishu.cn/document/uAjLw4CM/ukTMukTMukTM/reference/admin-v1/ai_usage_log/query_list>
//!
//! 权限点 `admin:list_ai_usage_log:read`。Authorization **仅** `tenant_access_token`。
//!
//! 频控：10 次/秒。90 天滚动窗口（`date_start` 须在当前时间之前 90 天内）、分页游标与
//! `locale` 枚举交由服务端校验；本 SDK 仅做静态界限校验。

use crate::common::{
    api_utils::serialize_params, constants::endpoints::ADMIN_V1_AI_USAGE_LOG_QUERY_LIST,
};
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    constants::AccessTokenType,
    error::validation_error,
    http::Transport,
    req_option::RequestOption,
};
use serde::{Deserialize, Serialize};

/// `date_start` / `date_end` 的取值上界（官方数据校验规则：`0` ～ `9999999999`，单位秒）。
const MAX_DATE: i64 = 9_999_999_999;

/// `page_size` 的取值上界（官方：不传默认 100，最大 500，超过 500 接口报错）。
const MAX_PAGE_SIZE: u32 = 500;

/// 查询 AI 用量日志请求 Builder
#[derive(Debug, Clone)]
pub struct QueryListAiUsageLogRequestBuilder {
    config: Config,
    date_start: Option<i64>,
    date_end: Option<i64>,
    page_size: Option<u32>,
    page_token: Option<String>,
    locale: Option<String>,
}

impl QueryListAiUsageLogRequestBuilder {
    /// 创建新的 Builder
    pub fn new(config: Config) -> Self {
        Self {
            config,
            date_start: None,
            date_end: None,
            page_size: None,
            page_token: None,
            locale: None,
        }
    }

    /// 设置查询开始时间，Unix 时间戳，单位：秒；须在当前时间之前的 90 天内。
    pub fn date_start(mut self, date_start: i64) -> Self {
        self.date_start = Some(date_start);
        self
    }

    /// 设置查询结束时间，Unix 时间戳，单位：秒；须大于或等于 `date_start`，两者相等时仅查询该时刻数据。
    pub fn date_end(mut self, date_end: i64) -> Self {
        self.date_end = Some(date_end);
        self
    }

    /// 设置分页查询数量，取值 `1` ～ `500`；不传时服务端默认 100。
    pub fn page_size(mut self, page_size: u32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 设置分页标记；首次请求不传，后续请求使用上一页响应返回的 `page_token`。
    pub fn page_token(mut self, page_token: impl Into<String>) -> Self {
        self.page_token = Some(page_token.into());
        self
    }

    /// 设置返回内容的语言标识：`zh-CN`（默认）、`en-US`、`ja-JP`。
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<QueryListAiUsageLogResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求
    ///
    /// 静态校验：`date_start` / `date_end` 必填且满足
    /// `0 <= date_start <= date_end <= 9_999_999_999`（等值合法）；显式 `page_size` 须在 `1..=500`。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<QueryListAiUsageLogResponse> {
        let date_start = self
            .date_start
            .ok_or_else(|| validation_error("date_start", "date_start 不能为空"))?;
        let date_end = self
            .date_end
            .ok_or_else(|| validation_error("date_end", "date_end 不能为空"))?;
        if !(0..=MAX_DATE).contains(&date_start) {
            return Err(validation_error(
                "date_start",
                format!("date_start 须在 0 ～ {MAX_DATE} 之间"),
            ));
        }
        if !(0..=MAX_DATE).contains(&date_end) {
            return Err(validation_error(
                "date_end",
                format!("date_end 须在 0 ～ {MAX_DATE} 之间"),
            ));
        }
        if date_start > date_end {
            return Err(validation_error(
                "date_end",
                "date_end 须大于或等于 date_start",
            ));
        }
        if let Some(page_size) = self.page_size
            && !(1..=MAX_PAGE_SIZE).contains(&page_size)
        {
            return Err(validation_error(
                "page_size",
                format!("page_size 须在 1 ～ {MAX_PAGE_SIZE} 之间"),
            ));
        }

        let request = QueryListAiUsageLogBody {
            date_start,
            date_end,
            page_size: self.page_size,
            page_token: self.page_token,
            locale: self.locale,
        };

        let req: ApiRequest<QueryListAiUsageLogResponse> =
            ApiRequest::post(ADMIN_V1_AI_USAGE_LOG_QUERY_LIST)
                .body(serialize_params(&request, "查询AI用量日志")?)
                .with_supported_access_token_types(vec![AccessTokenType::Tenant]);
        Transport::request_typed(req, &self.config, Some(option), "查询AI用量日志").await
    }
}

/// 查询 AI 用量日志请求体
#[derive(Debug, Clone, Serialize)]
pub struct QueryListAiUsageLogBody {
    /// 查询开始时间，Unix 时间戳，单位：秒；须在当前时间之前的 90 天内。
    pub date_start: i64,
    /// 查询结束时间，Unix 时间戳，单位：秒；须大于或等于 `date_start`，两者相等时仅查询该时刻数据。
    pub date_end: i64,
    /// 分页查询数量，取值 `1` ～ `500`；不传时服务端默认 100。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u32>,
    /// 分页标记；首次请求不传，后续请求使用上一页响应返回的 `page_token`。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
    /// 返回内容的语言标识：`zh-CN`（默认）、`en-US`、`ja-JP`。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
}

/// AI 用量场景分组（`scenarios` 元素）
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct AiUsageBizTypeGroup {
    /// 一级场景 ID
    pub biz_type: Option<String>,
    /// 二级场景 ID
    pub biz1_type: Option<String>,
    /// 三级场景 ID
    pub biz2_type: Option<String>,
}

/// AI 用量记录备注（`notes` / `descriptions` 元素）
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct AiUsageNote {
    /// 备注 key
    pub key_name: Option<String>,
    /// 备注值类型：`0` 未知、`1` Text、`2` Text_StarlingKey、`3` User、`4` URL
    pub key_type: Option<i32>,
    /// 备注值
    pub value: Option<String>,
}

/// 单条 AI 用量日志
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct AiUsageLogItem {
    /// 实体类型：`0` 未知、`1` 部门、`2` 用户、`3` 业务类型、`4` 用户组、`5` 所有开放平台三方应用、
    /// `6` 智能伙伴创建平台应用、`7` 飞书低代码平台应用、`8` 飞书AI智能体、`9` 文档、`10` Meego应用等
    pub entity_type: Option<i32>,
    /// 实体 ID
    pub entity_id: Option<String>,
    /// 用量记录关联的部门 ID
    pub department_id: Option<String>,
    /// 消耗时间，毫秒
    pub time: Option<i64>,
    /// 场景文本
    pub scenario_translate: Option<String>,
    /// 场景 ID 列表
    #[serde(default)]
    pub scenarios: Vec<AiUsageBizTypeGroup>,
    /// 消耗的额度类型：`1` 通用额度、`2` 会议会议纪要额度、`3` Aily额度、`4` 月度额度等
    pub feature_key: Option<i32>,
    /// 用量类型：`1` 企业付费、`2` 免费试用
    pub usage_type: Option<i32>,
    /// 使用量
    pub used_quota: Option<f64>,
    /// 用量记录备注
    pub notes: Option<AiUsageNote>,
    /// 备注列表
    #[serde(default)]
    pub descriptions: Vec<AiUsageNote>,
    /// 日志 ID
    pub id: Option<String>,
}

/// 查询 AI 用量日志响应 `data`
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct QueryListAiUsageLogResponse {
    /// 用量日志列表
    #[serde(default)]
    pub items: Vec<AiUsageLogItem>,
    /// 是否还有更多项
    pub has_more: Option<bool>,
    /// 分页标记；`has_more` 为 `true` 时同时返回，否则不返回
    pub page_token: Option<String>,
}

impl ApiResponseTrait for QueryListAiUsageLogResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openlark_core::auth::{TokenProvider, TokenRequest};
    use serde_json::json;
    use std::pin::Pin;
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{body_json, header, method, path},
    };

    const API_PATH: &str = "/open-apis/admin/v1/ai_usage_log/query_list";
    const NEXT_TOKEN: &str = "eVQrYzJBNDNONlk4VFZBZVlSdzlKdFJ4bVVHVExENDNKVHoxaVdiVnViQT0=";

    /// 固定返回 tenant token 的假 TokenProvider（配合默认开缓存的 `execute()` 路径）。
    #[derive(Debug, Clone)]
    struct FakeTenantTokenProvider;

    impl TokenProvider for FakeTenantTokenProvider {
        fn get_token(
            &self,
            _request: TokenRequest,
        ) -> Pin<Box<dyn Future<Output = SDKResult<String>> + Send + '_>> {
            Box::pin(async { Ok("tenant-token".to_string()) })
        }
    }

    /// 默认开缓存 + 假 TokenProvider：`execute()` 不传 option 也能拿到 tenant token。
    fn cached_config(base_url: impl Into<String>) -> Config {
        Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(base_url)
            .enable_token_cache(true)
            .build()
            .with_token_provider(FakeTenantTokenProvider)
    }

    /// 关缓存：token 只能来自显式 option。
    fn uncached_config(base_url: impl Into<String>) -> Config {
        Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(base_url)
            .enable_token_cache(false)
            .build()
    }

    fn tenant_option() -> RequestOption {
        RequestOption::builder()
            .tenant_access_token("tenant-token")
            .build()
    }

    fn user_option() -> RequestOption {
        RequestOption::builder()
            .user_access_token("user-token")
            .build()
    }

    /// 官方响应体示例的 `data`（全 12 字段）。
    fn official_sample_data() -> serde_json::Value {
        json!({
            "items": [{
                "entity_type": 2,
                "entity_id": "1",
                "department_id": "1",
                "time": 1781528484394_i64,
                "scenario_translate": "1",
                "scenarios": [{"biz_type": "1", "biz1_type": "1", "biz2_type": "1"}],
                "feature_key": 1,
                "usage_type": 1,
                "used_quota": 1,
                "notes": {"key_name": "1", "key_type": 1, "value": "1"},
                "descriptions": [{"key_name": "1", "key_type": 1, "value": "1"}],
                "id": "123"
            }],
            "has_more": true,
            "page_token": NEXT_TOKEN
        })
    }

    async fn mount_ok(server: &MockServer, data: serde_json::Value) {
        Mock::given(method("POST"))
            .and(path(API_PATH))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({"code": 0, "msg": "success", "data": data})),
            )
            .mount(server)
            .await;
    }

    async fn received_bodies(server: &MockServer) -> Vec<serde_json::Value> {
        server
            .received_requests()
            .await
            .unwrap_or_default()
            .iter()
            .map(|req| serde_json::from_slice(&req.body).expect("request body"))
            .collect()
    }

    #[test]
    fn query_list_response_declares_data_format() {
        assert_eq!(
            QueryListAiUsageLogResponse::data_format(),
            ResponseFormat::Data
        );
        assert_eq!(
            ADMIN_V1_AI_USAGE_LOG_QUERY_LIST,
            "/open-apis/admin/v1/ai_usage_log/query_list"
        );
    }

    #[tokio::test]
    async fn tenant_bearer_request_succeeds_via_default_execute() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(API_PATH))
            .and(header("authorization", "Bearer tenant-token"))
            .and(body_json(
                json!({"date_start": 1781529947, "date_end": 1781529947}),
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(
                json!({"code": 0, "msg": "success", "data": official_sample_data()}),
            ))
            .mount(&server)
            .await;

        let resp = QueryListAiUsageLogRequestBuilder::new(cached_config(server.uri()))
            .date_start(1_781_529_947)
            .date_end(1_781_529_947)
            .execute()
            .await
            .expect("查询AI用量日志应成功");

        let item = &resp.items[0];
        assert_eq!(resp.items.len(), 1);
        assert_eq!(item.entity_type, Some(2));
        assert_eq!(item.entity_id.as_deref(), Some("1"));
        assert_eq!(item.department_id.as_deref(), Some("1"));
        assert_eq!(item.time, Some(1_781_528_484_394));
        assert_eq!(item.scenario_translate.as_deref(), Some("1"));
        assert_eq!(item.scenarios[0].biz_type.as_deref(), Some("1"));
        assert_eq!(item.scenarios[0].biz1_type.as_deref(), Some("1"));
        assert_eq!(item.scenarios[0].biz2_type.as_deref(), Some("1"));
        assert_eq!(item.feature_key, Some(1));
        assert_eq!(item.usage_type, Some(1));
        assert_eq!(item.used_quota, Some(1.0));
        let notes = item.notes.as_ref().expect("notes");
        assert_eq!(notes.key_name.as_deref(), Some("1"));
        assert_eq!(notes.key_type, Some(1));
        assert_eq!(notes.value.as_deref(), Some("1"));
        assert_eq!(item.descriptions[0].value.as_deref(), Some("1"));
        assert_eq!(item.id.as_deref(), Some("123"));
        assert_eq!(resp.has_more, Some(true));
        assert_eq!(resp.page_token.as_deref(), Some(NEXT_TOKEN));

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert!(received[0].url.query().is_none(), "不应携带 query");
    }

    #[tokio::test]
    async fn explicit_user_token_is_rejected_before_any_request() {
        let server = MockServer::start().await;
        let result = QueryListAiUsageLogRequestBuilder::new(cached_config(server.uri()))
            .date_start(1_781_529_947)
            .date_end(1_781_529_947)
            .execute_with_options(user_option())
            .await;
        assert!(result.unwrap_err().to_string().contains("tenant token"));
        assert!(
            server
                .received_requests()
                .await
                .unwrap_or_default()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn full_request_json_matches_official_example_without_query() {
        let server = MockServer::start().await;
        let expected = json!({
            "date_start": 1781529947,
            "date_end": 1781529947,
            "page_size": 100,
            "page_token": NEXT_TOKEN,
            "locale": "zh-CN"
        });
        // 同一结构，但 used_quota 取浮点 0.25（官方类型 number(float)）
        let mut data = official_sample_data();
        data["items"][0]["used_quota"] = json!(0.25);
        Mock::given(method("POST"))
            .and(path(API_PATH))
            .and(body_json(expected.clone()))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({"code": 0, "msg": "success", "data": data})),
            )
            .mount(&server)
            .await;

        let resp = QueryListAiUsageLogRequestBuilder::new(uncached_config(server.uri()))
            .date_start(1_781_529_947)
            .date_end(1_781_529_947)
            .page_size(100)
            .page_token(NEXT_TOKEN)
            .locale("zh-CN")
            .execute_with_options(tenant_option())
            .await
            .expect("查询AI用量日志应成功");
        assert_eq!(resp.items.len(), 1);
        assert_eq!(resp.items[0].used_quota, Some(0.25));
        assert_eq!(resp.has_more, Some(true));
        assert_eq!(resp.page_token.as_deref(), Some(NEXT_TOKEN));

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert!(received[0].url.query().is_none(), "不应携带 query");
        let sent: serde_json::Value =
            serde_json::from_slice(&received[0].body).expect("request body");
        assert_eq!(sent.as_object().map(|o| o.len()), Some(5));
        assert_eq!(sent, expected);
    }

    #[tokio::test]
    async fn sparse_page_tolerates_missing_and_false_has_more() {
        let server = MockServer::start().await;
        mount_ok(
            &server,
            json!({
                "items": [{
                    "scenarios": [{}],
                    "notes": {},
                    "descriptions": [{}]
                }]
            }),
        )
        .await;
        let resp = QueryListAiUsageLogRequestBuilder::new(uncached_config(server.uri()))
            .date_start(0)
            .date_end(0)
            .page_size(1)
            .execute_with_options(tenant_option())
            .await
            .expect("稀疏页应成功");
        assert_eq!(resp.items.len(), 1);
        assert_eq!(resp.items[0].scenarios.len(), 1);
        assert!(resp.items[0].notes.is_some());
        assert_eq!(resp.items[0].descriptions.len(), 1);
        assert_eq!(resp.items[0].time, None);
        assert_eq!(resp.items[0].used_quota, None);
        assert_eq!(resp.has_more, None);
        assert_eq!(resp.page_token, None);

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        let sent: serde_json::Value =
            serde_json::from_slice(&received[0].body).expect("request body");
        assert_eq!(
            sent,
            json!({"date_start": 0, "date_end": 0, "page_size": 1})
        );

        let server = MockServer::start().await;
        mount_ok(&server, json!({"items": [], "has_more": false})).await;
        let resp = QueryListAiUsageLogRequestBuilder::new(uncached_config(server.uri()))
            .date_start(0)
            .date_end(0)
            .page_size(500)
            .execute_with_options(tenant_option())
            .await
            .expect("显式 has_more=false 应成功");
        assert!(resp.items.is_empty());
        assert_eq!(resp.has_more, Some(false));
        assert_eq!(resp.page_token, None);
        let bodies = received_bodies(&server).await;
        assert_eq!(bodies[0]["page_size"], json!(500));
    }

    #[tokio::test]
    async fn business_error_1050001_is_returned() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(API_PATH))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({"code": 1050001, "msg": "param is invalid"})),
            )
            .mount(&server)
            .await;
        let err = QueryListAiUsageLogRequestBuilder::new(cached_config(server.uri()))
            .date_start(1_781_529_947)
            .date_end(1_781_529_947)
            .execute()
            .await
            .expect_err("业务错误应失败");
        assert!(err.to_string().contains("1050001"), "{err}");
        assert_eq!(
            server.received_requests().await.unwrap_or_default().len(),
            1
        );
    }

    #[tokio::test]
    async fn static_validation_errors_send_no_request() {
        let server = MockServer::start().await;
        let base_url = server.uri();
        // (用例名, 期望错误 field, builder)
        let cases: Vec<(&str, &str, QueryListAiUsageLogRequestBuilder)> = vec![
            (
                "date_start 缺失",
                "date_start",
                QueryListAiUsageLogRequestBuilder::new(uncached_config(base_url.clone()))
                    .date_end(1_781_529_947),
            ),
            (
                "date_end 缺失",
                "date_end",
                QueryListAiUsageLogRequestBuilder::new(uncached_config(base_url.clone()))
                    .date_start(1_781_529_947),
            ),
            (
                "date_start 为 -1",
                "date_start",
                QueryListAiUsageLogRequestBuilder::new(uncached_config(base_url.clone()))
                    .date_start(-1)
                    .date_end(1_781_529_947),
            ),
            (
                "date_end 为 -1",
                "date_end",
                QueryListAiUsageLogRequestBuilder::new(uncached_config(base_url.clone()))
                    .date_start(0)
                    .date_end(-1),
            ),
            (
                "date_start 超上界",
                "date_start",
                QueryListAiUsageLogRequestBuilder::new(uncached_config(base_url.clone()))
                    .date_start(10_000_000_000)
                    .date_end(10_000_000_000),
            ),
            (
                "date_end 超上界",
                "date_end",
                QueryListAiUsageLogRequestBuilder::new(uncached_config(base_url.clone()))
                    .date_start(0)
                    .date_end(10_000_000_000),
            ),
            (
                "date_start 大于 date_end",
                "date_end",
                QueryListAiUsageLogRequestBuilder::new(uncached_config(base_url.clone()))
                    .date_start(1_781_529_947)
                    .date_end(1_781_529_946),
            ),
            (
                "page_size 为 0",
                "page_size",
                QueryListAiUsageLogRequestBuilder::new(uncached_config(base_url.clone()))
                    .date_start(1_781_529_947)
                    .date_end(1_781_529_947)
                    .page_size(0),
            ),
            (
                "page_size 为 501",
                "page_size",
                QueryListAiUsageLogRequestBuilder::new(uncached_config(base_url.clone()))
                    .date_start(1_781_529_947)
                    .date_end(1_781_529_947)
                    .page_size(501),
            ),
        ];

        for (label, field, builder) in cases {
            let err = builder
                .execute_with_options(tenant_option())
                .await
                .expect_err(label);
            assert!(err.to_string().contains(field), "{label}: {err}");
            assert!(
                server
                    .received_requests()
                    .await
                    .unwrap_or_default()
                    .is_empty(),
                "{label} 不应发出请求"
            );
        }
    }

    #[tokio::test]
    async fn static_boundaries_are_allowed() {
        let server = MockServer::start().await;
        mount_ok(&server, json!({"items": []})).await;
        let base_url = server.uri();
        let builders = vec![
            QueryListAiUsageLogRequestBuilder::new(uncached_config(base_url.clone()))
                .date_start(0)
                .date_end(0),
            QueryListAiUsageLogRequestBuilder::new(uncached_config(base_url.clone()))
                .date_start(9_999_999_999)
                .date_end(9_999_999_999),
            QueryListAiUsageLogRequestBuilder::new(uncached_config(base_url.clone()))
                .date_start(0)
                .date_end(9_999_999_999)
                .page_size(1),
            QueryListAiUsageLogRequestBuilder::new(uncached_config(base_url.clone()))
                .date_start(0)
                .date_end(9_999_999_999)
                .page_size(500),
        ];
        for builder in builders {
            builder
                .execute_with_options(tenant_option())
                .await
                .expect("边界值应放行");
        }

        let bodies = received_bodies(&server).await;
        assert_eq!(bodies.len(), 4);
        assert_eq!(bodies[0], json!({"date_start": 0, "date_end": 0}));
        assert_eq!(
            bodies[1],
            json!({"date_start": 9_999_999_999_i64, "date_end": 9_999_999_999_i64})
        );
        assert_eq!(
            bodies[2],
            json!({"date_start": 0, "date_end": 9_999_999_999_i64, "page_size": 1})
        );
        assert_eq!(
            bodies[3],
            json!({"date_start": 0, "date_end": 9_999_999_999_i64, "page_size": 500})
        );
    }
}
