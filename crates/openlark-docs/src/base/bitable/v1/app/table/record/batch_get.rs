//! Bitable 批量获取记录
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/bitable-v1/app-table-record/batch_get>

use openlark_core::{
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    error::SDKResult,
    http::Transport,
    validate_required,
};
use serde::{Deserialize, Serialize};

use super::models::Record;

/// 批量获取记录请求。
#[derive(Debug, Clone)]
pub struct BatchGetRecordRequest {
    config: Config,
    app_token: String,
    table_id: String,
    record_ids: Vec<String>,
    user_id_type: Option<String>,
    with_shared_url: Option<bool>,
    automatic_fields: Option<bool>,
}

impl BatchGetRecordRequest {
    /// 创建新的批量获取记录请求。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            app_token: String::new(),
            table_id: String::new(),
            record_ids: Vec::new(),
            user_id_type: None,
            with_shared_url: None,
            automatic_fields: None,
        }
    }

    /// 设置多维表格 token。
    pub fn app_token(mut self, app_token: String) -> Self {
        self.app_token = app_token;
        self
    }

    /// 设置数据表 ID。
    pub fn table_id(mut self, table_id: String) -> Self {
        self.table_id = table_id;
        self
    }

    /// 设置记录 ID 列表。
    pub fn record_ids(mut self, record_ids: Vec<String>) -> Self {
        self.record_ids = record_ids;
        self
    }

    /// 设置用户 ID 类型。
    pub fn user_id_type(mut self, user_id_type: String) -> Self {
        self.user_id_type = Some(user_id_type);
        self
    }

    /// 设置是否返回分享链接。
    pub fn with_shared_url(mut self, with_shared_url: bool) -> Self {
        self.with_shared_url = Some(with_shared_url);
        self
    }

    /// 设置是否返回自动计算字段。
    pub fn automatic_fields(mut self, automatic_fields: bool) -> Self {
        self.automatic_fields = Some(automatic_fields);
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<BatchGetRecordResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<BatchGetRecordResponse> {
        validate_required!(self.app_token.trim(), "app_token");
        validate_required!(self.table_id.trim(), "table_id");
        validate_required!(self.record_ids, "record_ids");
        if self.record_ids.len() > 100 {
            return Err(openlark_core::error::validation_error(
                "record_ids",
                "单次最多批量获取 100 条记录",
            ));
        }

        use crate::common::api_endpoints::BitableApiV1;
        let api_endpoint =
            BitableApiV1::RecordBatchGet(self.app_token.clone(), self.table_id.clone());

        // #424: batch get uses POST in catalog
        let api_request: ApiRequest<BatchGetRecordResponse> =
            api_endpoint
                .to_request()
                .body(serde_json::to_vec(&BatchGetRecordRequestBody {
                    record_ids: self.record_ids,
                    user_id_type: self.user_id_type,
                    with_shared_url: self.with_shared_url,
                    automatic_fields: self.automatic_fields,
                })?);

        Transport::request_typed(
            api_request,
            &self.config,
            Some(option),
            "Bitable 批量获取记录",
        )
        .await
    }
}

/// 批量获取记录请求体。
#[derive(Debug, Clone, Serialize)]
pub struct BatchGetRecordRequestBody {
    /// 记录 ID 列表（单次最多 100 条）
    pub record_ids: Vec<String>,
    /// 此次调用中使用的用户 id 的类型
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id_type: Option<String>,
    /// 是否返回记录的分享链接
    #[serde(skip_serializing_if = "Option::is_none")]
    pub with_shared_url: Option<bool>,
    /// 是否返回自动计算的字段
    #[serde(skip_serializing_if = "Option::is_none")]
    pub automatic_fields: Option<bool>,
}

/// 批量获取记录响应。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BatchGetRecordResponse {
    /// 成功获取到的记录列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub records: Option<Vec<Record>>,
    /// 无权限读取的记录 ID 列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forbidden_record_ids: Option<Vec<String>>,
    /// 不存在的记录 ID 列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub absent_record_ids: Option<Vec<String>>,
}

impl ApiResponseTrait for BatchGetRecordResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::MockServer;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, ResponseTemplate};

    /// 端到端：POST .../records/batch_get → BatchGetRecordResponse。
    #[tokio::test]
    async fn test_batch_get_record_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/bitable/v1/apps/app001/tables/tbl001/records/batch_get",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        BatchGetRecordRequest::new(config)
            .app_token("app001".into())
            .table_id("tbl001".into())
            .record_ids(vec!["rec001".into()])
            .execute()
            .await
            .expect("批量查询记录应成功");
        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(
            received[0].url.path(),
            "/open-apis/bitable/v1/apps/app001/tables/tbl001/records/batch_get"
        );
    }
}

#[cfg(test)]
mod offline_fortieth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_record_batch_get() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(
            BatchGetRecordRequest::new(config)
                .app_token("app001".into())
                .table_id("tbl001".into())
                .record_ids((0..101).map(|i| i.to_string()).collect())
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/bitable/v1/apps/app001/tables/tbl001/records/batch_get",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        BatchGetRecordRequest::new(config.clone())
            .app_token("app001".into())
            .table_id("tbl001".into())
            .record_ids(vec!["rec001".into()])
            .user_id_type("open_id".to_string())
            .with_shared_url(true)
            .automatic_fields(true)
            .execute()
            .await
            .expect("get");
        BatchGetRecordRequest::new(config)
            .app_token("app001".into())
            .table_id("tbl001".into())
            .record_ids(vec!["rec001".into()])
            .user_id_type("user_id".to_string())
            .with_shared_url(false)
            .automatic_fields(false)
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
