//! 批量查询员工薪资档案
//!
//! docPath: <https://open.feishu.cn/document/server-docs/compensation-v1/archive/query>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required_list,
};
use serde::{Deserialize, Serialize};

/// 批量查询员工薪资档案请求
#[derive(Debug, Clone)]
pub struct QueryRequest {
    /// 用户 ID 列表（必填，与入参 user_id_type 类型一致，最少 1 个、最大 100 个）
    user_id_list: Vec<String>,
    /// 档案 Tid 列表（可选，最多 100 个）
    tid_list: Option<Vec<String>>,
    /// 生效开始时间（可选，格式 YYYY-MM-DD）
    effective_start_date: Option<String>,
    /// 生效结束时间（可选，格式 YYYY-MM-DD）
    effective_end_date: Option<String>,
    /// 分页大小（查询参数，官方必填，取值范围 1～500，默认 100）
    page_size: Option<i32>,
    /// 分页标记（查询参数，可选）
    page_token: Option<String>,
    /// 用户 ID 类型（查询参数：open_id/union_id/user_id/people_corehr_id，默认 open_id）
    user_id_type: Option<String>,
    /// 配置信息
    config: Config,
}

impl QueryRequest {
    /// 创建请求
    pub fn new(config: Config, user_id_list: Vec<String>) -> Self {
        Self {
            user_id_list,
            tid_list: None,
            effective_start_date: None,
            effective_end_date: None,
            page_size: None,
            page_token: None,
            user_id_type: None,
            config,
        }
    }

    /// 设置档案 Tid 列表（可选，最多 100 个）
    pub fn tid_list(mut self, tid_list: Vec<String>) -> Self {
        self.tid_list = Some(tid_list);
        self
    }

    /// 设置生效开始时间（可选，格式 YYYY-MM-DD）
    pub fn effective_start_date(mut self, effective_start_date: String) -> Self {
        self.effective_start_date = Some(effective_start_date);
        self
    }

    /// 设置生效结束时间（可选，格式 YYYY-MM-DD）
    pub fn effective_end_date(mut self, effective_end_date: String) -> Self {
        self.effective_end_date = Some(effective_end_date);
        self
    }

    /// 设置分页大小（官方必填，取值范围 1～500）
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 设置分页标记（可选）
    pub fn page_token(mut self, page_token: String) -> Self {
        self.page_token = Some(page_token);
        self
    }

    /// 设置用户 ID 类型（open_id/union_id/user_id/people_corehr_id，默认 open_id）
    pub fn user_id_type(mut self, user_id_type: String) -> Self {
        self.user_id_type = Some(user_id_type);
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<QueryResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带自定义选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<QueryResponse> {
        use crate::common::api_endpoints::CompensationApiV1;

        // 1. 验证必填字段
        validate_required_list!(
            self.user_id_list,
            100,
            "user_id_list 不能为空且不能超过 100 个"
        );

        // 2. 构建端点与查询参数
        let api_endpoint = CompensationApiV1::ArchiveQuery;
        let mut request = ApiRequest::<QueryResponse>::post(api_endpoint.to_url());
        if let Some(page_size) = self.page_size {
            request = request.query("page_size", page_size.to_string());
        }
        if let Some(ref page_token) = self.page_token {
            request = request.query("page_token", page_token);
        }
        if let Some(ref user_id_type) = self.user_id_type {
            request = request.query("user_id_type", user_id_type);
        }

        // 3. 构建请求体
        let request_body = QueryRequestBody {
            user_id_list: self.user_id_list,
            tid_list: self.tid_list,
            effective_start_date: self.effective_start_date,
            effective_end_date: self.effective_end_date,
        };
        let request_body_json = serde_json::to_value(&request_body).map_err(|e| {
            openlark_core::error::validation_error(
                "构建请求体失败",
                format!("序列化请求体失败: {e}"),
            )
        })?;
        let request = request.body(request_body_json);

        // 4. 发送请求
        Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "批量查询员工薪资档案响应数据为空",
        )
        .await
    }
}

/// 批量查询员工薪资档案请求体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryRequestBody {
    /// 用户 ID 列表，与入参 user_id_type 类型一致（1～100 个）
    pub user_id_list: Vec<String>,
    /// 档案 Tid 列表（1～100 个）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tid_list: Option<Vec<String>>,
    /// 生效开始时间，格式 YYYY-MM-DD
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effective_start_date: Option<String>,
    /// 生效结束时间，格式 YYYY-MM-DD
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effective_end_date: Option<String>,
}

/// 批量查询员工薪资档案响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryResponse {
    /// 薪资档案列表
    pub items: Vec<Archive>,
    /// 是否有更多数据
    pub has_more: bool,
    /// 分页标记
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
}

/// 薪资档案
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Archive {
    /// 员工薪资档案 ID
    pub id: String,
    /// 员工 ID，类型与查询参数 user_id_type 一致
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    /// 员工薪资档案版本 ID，薪资档案唯一标识
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tid: Option<String>,
    /// 关联薪资方案 ID（需字段权限）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan_id: Option<String>,
    /// 关联薪资方案版本 ID，薪资方案唯一标识（需字段权限）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan_tid: Option<String>,
    /// 档案币种 ID
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency_id: Option<String>,
    /// 调薪原因 ID
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change_reason_id: Option<String>,
    /// 调薪说明（需字段权限）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change_description: Option<String>,
    /// 生效时间
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effective_date: Option<String>,
    /// 失效时间
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expiration_date: Option<String>,
    /// 薪级薪等 ID（需字段权限）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub salary_level_id: Option<String>,
    /// 创建时间
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_time: Option<String>,
    /// 更新时间
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_time: Option<String>,
    /// 档案关联的薪资项（需字段权限）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archive_items: Option<Vec<ArchiveItem>>,
    /// 档案关联的薪资指标（需字段权限）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archive_indicators: Option<Vec<ArchiveIndicator>>,
}

/// 档案关联的薪资项
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ArchiveItem {
    /// 薪资项 ID
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_id: Option<String>,
    /// 档案关联薪酬项数值
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_result: Option<String>,
    /// 档案关联薪酬项转正后数值
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_result_regular: Option<String>,
}

/// 档案关联的薪资指标
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ArchiveIndicator {
    /// 薪资统计指标 ID
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub indicator_id: Option<String>,
    /// 档案关联薪资统计指标数值
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub indicator_result: Option<String>,
    /// 档案关联薪资统计指标转正后数值
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub indicator_result_regular: Option<String>,
}

impl ApiResponseTrait for QueryResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openlark_core::config::Config;

    /// 端到端：Builder→execute→Transport→mock→assert 响应解析 + 实际请求形状。
    #[tokio::test]
    async fn test_query_archives_returns_data_on_success() {
        use serde_json::json;
        use wiremock::MockServer;
        use wiremock::matchers::{body_json, method, path, query_param};
        use wiremock::{Mock, ResponseTemplate};

        let server = MockServer::start().await;
        // 官方响应示例形状：data.items[]（含 archive_items/archive_indicators）+ 分页
        let data_body: serde_json::Value = serde_json::from_str(
            r#"{"items": [{"user_id": "344325234123", "id": "32141234412", "tid": "141541351", "plan_id": "123412433", "plan_tid": "213412343", "currency_id": "324167823", "change_reason_id": "321414123", "change_description": "长期表现优异，产出高，本次给出涨幅", "effective_date": "2022-10-23", "expiration_date": "2022-10-24", "salary_level_id": "12342313", "created_time": "2024-01-01 00:00:00", "updated_time": "2024-01-01 00:00:00", "archive_items": [{"item_id": "213423144", "item_result": "15000", "item_result_regular": "18000"}], "archive_indicators": [{"indicator_id": "23141423", "indicator_result": "15000", "indicator_result_regular": "18000"}]}], "page_token": "1234452132", "has_more": true}"#,
        )
        .unwrap();
        Mock::given(method("POST"))
            .and(path("/open-apis/compensation/v1/archives/query"))
            .and(query_param("page_size", "100"))
            .and(query_param("user_id_type", "open_id"))
            .and(body_json(json!({
                "user_id_list": ["7117649868058789407"],
                "tid_list": ["141541351"],
                "effective_start_date": "2022-05-10",
                "effective_end_date": "2023-05-15"
            })))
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

        let data = QueryRequest::new(config, vec!["7117649868058789407".to_string()])
            .page_size(100)
            .user_id_type("open_id".to_string())
            .tid_list(vec!["141541351".to_string()])
            .effective_start_date("2022-05-10".to_string())
            .effective_end_date("2023-05-15".to_string())
            .execute()
            .await
            .expect("查询薪资档案应成功");

        assert!(data.has_more);
        assert_eq!(data.items.len(), 1);
        assert_eq!(data.items[0].id, "32141234412");
        assert_eq!(data.items[0].tid.as_deref(), Some("141541351"));
        assert_eq!(data.items[0].change_reason_id.as_deref(), Some("321414123"));
        assert_eq!(
            data.items[0].archive_items.as_ref().unwrap()[0]
                .item_id
                .as_deref(),
            Some("213423144")
        );
        assert_eq!(
            data.items[0].archive_indicators.as_ref().unwrap()[0]
                .indicator_result
                .as_deref(),
            Some("15000")
        );

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(
            received[0].url.path(),
            "/open-apis/compensation/v1/archives/query"
        );
    }

    /// user_id_list 为必填（1～100 个）
    #[tokio::test]
    async fn test_query_archives_validates_required_fields() {
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url("https://127.0.0.1:9")
            .enable_token_cache(false)
            .build();

        let result = QueryRequest::new(config, vec![]).execute().await;
        assert!(result.is_err());
    }
}

#[cfg(test)]
mod offline_forty_seventh_unit {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn cfg(base: impl Into<String>) -> Config {
        Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(base)
            .enable_token_cache(false)
            .build()
    }

    #[tokio::test]
    async fn archive_query_rejects_empty_list() {
        assert!(
            QueryRequest::new(Config::default(), vec![])
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/compensation/v1/archives/query"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        QueryRequest::new(cfg(server.uri()), vec!["ou_1".into()])
            .execute()
            .await
            .ok();
    }
}

#[cfg(test)]
mod offline_forty_eighth_unit {
    use super::*;

    #[tokio::test]
    async fn archive_query_reports_empty_and_oversize_user_list() {
        let empty = QueryRequest::new(Config::default(), vec![]).execute().await;
        assert!(empty.unwrap_err().to_string().contains("user_id_list"));
        let many = (0..101).map(|i| format!("u{i}")).collect();
        let over = QueryRequest::new(Config::default(), many).execute().await;
        assert!(over.unwrap_err().to_string().contains("user_id_list"));
    }
}

#[cfg(test)]
mod offline_forty_ninth_unit {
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

    #[tokio::test]
    async fn unit49_mock_execute() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let _ = QueryRequest::new(cfg(server.uri()), vec!["ou_49".into()])
            .execute()
            .await;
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

    #[tokio::test]
    async fn unit50_mock_execute() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let _ = QueryRequest::new(cfg(server.uri()), vec!["ou_50".into()])
            .execute()
            .await;
    }
}

#[cfg(test)]
mod offline_fifty_first_unit {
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

    #[tokio::test]
    async fn unit50_mock_execute() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let _ = QueryRequest::new(cfg(server.uri()), vec!["ou_50".into()])
            .execute()
            .await;
    }
}

#[cfg(test)]
mod offline_fifty_second_unit {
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

    #[tokio::test]
    async fn unit50_mock_execute() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let _ = QueryRequest::new(cfg(server.uri()), vec!["ou_50".into()])
            .execute()
            .await;
    }
}

#[cfg(test)]
mod offline_fifty_third_unit {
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

    #[tokio::test]
    async fn unit50_mock_execute() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let _ = QueryRequest::new(cfg(server.uri()), vec!["ou_50".into()])
            .execute()
            .await;
    }
}

#[cfg(test)]
mod offline_fifty_fourth_unit {
    use super::*;

    fn cfg() -> Config {
        Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url("http://127.0.0.1:9")
            .enable_token_cache(false)
            .build()
    }

    #[tokio::test]
    async fn unit54_validation_branches() {
        let empty = QueryRequest::new(cfg(), vec![])
            .execute()
            .await
            .expect_err("empty users");
        assert!(!empty.to_string().is_empty());
        let over = QueryRequest::new(cfg(), (0..101).map(|i| format!("u{i}")).collect())
            .execute()
            .await
            .expect_err("over users");
        assert!(!over.to_string().is_empty());
    }
}

#[cfg(test)]
mod offline_seventy_sixth_unit {
    use super::*;
    use openlark_core::config::Config;
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit76_archive_query_sends_page_token() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/compensation/v1/archives/query"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "items": [{
                        "user_id": "u76",
                        "id": "archive76",
                        "tid": "tid76"
                    }],
                    "page_token": "next76",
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
        let data = QueryRequest::new(config, vec!["u76".to_string()])
            .page_size(10)
            .page_token("tok76".to_string())
            .execute()
            .await
            .expect("archive query");
        assert!(!data.has_more);
        assert_eq!(data.items.len(), 1);
        assert_eq!(data.items[0].id, "archive76");
        assert_eq!(data.page_token.as_deref(), Some("next76"));

        let received = server.received_requests().await.unwrap_or_default();
        let query = received
            .first()
            .and_then(|request| request.url.query())
            .unwrap_or("");
        assert!(query.contains("page_token=tok76"), "{query}");
    }
}
