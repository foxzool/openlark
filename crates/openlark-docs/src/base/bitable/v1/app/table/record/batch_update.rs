//! Bitable 更新多条记录
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/bitable-v1/app-table-record/batch_update>

use openlark_core::{
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    error::SDKResult,
    http::Transport,
    validate_required, validate_required_list,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::models::Record;

/// 批量更新记录请求
///
/// 用于批量更新多维表格数据表中的记录。
///
/// # 字段说明
///
/// - `app_token`: 多维表格的 app_token，不能为空
/// - `table_id`: 数据表的 table_id，不能为空
/// - `user_id_type`: 用户 ID 类型
/// - `ignore_consistency_check`: 是否忽略一致性检查
/// - `records`: 要更新的记录列表，最多 500 条，不能为空
///
/// # 示例
///
/// ```rust,ignore
/// use openlark_core::config::Config;
/// use openlark_docs::base::bitable::v1::app::table::record::{BatchUpdateRecordRequest, UpdateRecordItem};
/// use serde_json::json;
///
/// let config = Config::builder().app_id("app_id").app_secret("app_secret").build();
/// let record = UpdateRecordItem {
///     record_id: "record_id".to_string(),
///     fields: json!({"field_name": "new_value"}),
/// };
/// let request = BatchUpdateRecordRequest::new(config)
///     .app_token("app_token")
///     .table_id("table_id")
///     .records(vec![record]);
/// let response = request.execute().await?;
/// ```
#[derive(Debug, Clone)]
pub struct BatchUpdateRecordRequest {
    config: Config,
    app_token: String,
    table_id: String,
    user_id_type: Option<String>,
    ignore_consistency_check: Option<bool>,
    records: Vec<UpdateRecordItem>,
}

impl BatchUpdateRecordRequest {
    /// 创建新的实例。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            app_token: String::new(),
            table_id: String::new(),
            user_id_type: None,
            ignore_consistency_check: None,
            records: Vec::new(),
        }
    }

    /// 设置 `app_token`。
    pub fn app_token(mut self, app_token: String) -> Self {
        self.app_token = app_token;
        self
    }

    /// 设置 `table_id`。
    pub fn table_id(mut self, table_id: String) -> Self {
        self.table_id = table_id;
        self
    }

    /// 设置 `user_id_type`。
    pub fn user_id_type(mut self, user_id_type: String) -> Self {
        self.user_id_type = Some(user_id_type);
        self
    }

    /// 设置 `ignore_consistency_check`。
    pub fn ignore_consistency_check(mut self, ignore_consistency_check: bool) -> Self {
        self.ignore_consistency_check = Some(ignore_consistency_check);
        self
    }

    /// 设置 `records`。
    pub fn records(mut self, records: Vec<UpdateRecordItem>) -> Self {
        self.records = records;
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<BatchUpdateRecordResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<BatchUpdateRecordResponse> {
        // === 必填字段验证 ===
        validate_required!(self.app_token.trim(), "app_token");
        validate_required!(self.table_id.trim(), "table_id");
        validate_required_list!(self.records, 1000, "records 不能为空且单次最多 1000 条");

        use crate::common::api_endpoints::BitableApiV1;
        let api_endpoint =
            BitableApiV1::RecordBatchUpdate(self.app_token.clone(), self.table_id.clone());

        // #424: POST via catalog for batch update
        let mut api_request: ApiRequest<BatchUpdateRecordResponse> = api_endpoint
            .to_request()
            .body(serde_json::to_vec(&BatchUpdateRecordRequestBody {
                records: self.records,
            })?);

        api_request = api_request.query_opt("user_id_type", self.user_id_type);
        api_request = api_request.query_opt(
            "ignore_consistency_check",
            self.ignore_consistency_check.map(|v| v.to_string()),
        );

        Transport::request_typed(
            api_request,
            &self.config,
            Some(option),
            "Bitable 更新多条记录",
        )
        .await
    }
}

/// 更新记录条目
///
/// 表示单条记录的更新信息。
///
/// # 字段说明
///
/// - `record_id`: 记录 ID，指定要更新的记录
/// - `fields`: 要更新的字段和值的键值对
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpdateRecordItem {
    /// 记录 ID
    pub record_id: String,
    /// 更新的字段
    pub fields: Value,
}

/// 批量更新记录请求体。
#[derive(Serialize)]
pub struct BatchUpdateRecordRequestBody {
    /// 要更新的记录列表
    pub records: Vec<UpdateRecordItem>,
}

/// 批量更新记录响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BatchUpdateRecordResponse {
    /// 更新后的记录列表
    pub records: Vec<Record>,
}

impl ApiResponseTrait for BatchUpdateRecordResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_batch_update_record_request_builder() {
        let config = Config::default();
        let record = UpdateRecordItem {
            record_id: "record_id".to_string(),
            fields: json!({"field_name": "new_value"}),
        };
        let request = BatchUpdateRecordRequest::new(config)
            .app_token("app_token".to_string())
            .table_id("table_id".to_string())
            .records(vec![record]);

        assert_eq!(request.app_token, "app_token");
        assert_eq!(request.table_id, "table_id");
        assert_eq!(request.records.len(), 1);
    }

    #[test]
    fn test_update_record_item() {
        let fields = json!({"name": "test", "value": 123});
        let item = UpdateRecordItem {
            record_id: "rec123".to_string(),
            fields: fields.clone(),
        };
        assert_eq!(item.record_id, "rec123");
        assert_eq!(item.fields, fields);
    }

    #[test]
    fn test_empty_app_token_validation() {
        let config = Config::default();
        let record = UpdateRecordItem {
            record_id: "record_id".to_string(),
            fields: json!({}),
        };
        let request = BatchUpdateRecordRequest::new(config)
            .app_token("".to_string())
            .table_id("table_id".to_string())
            .records(vec![record]);
        assert_eq!(request.app_token, "");
    }

    #[test]
    fn test_empty_table_id_validation() {
        let config = Config::default();
        let record = UpdateRecordItem {
            record_id: "record_id".to_string(),
            fields: json!({}),
        };
        let request = BatchUpdateRecordRequest::new(config)
            .app_token("app_token".to_string())
            .table_id("".to_string())
            .records(vec![record]);
        assert_eq!(request.table_id, "");
    }

    #[test]
    fn test_empty_records_validation() {
        let config = Config::default();
        let request = BatchUpdateRecordRequest::new(config)
            .app_token("app_token".to_string())
            .table_id("table_id".to_string())
            .records(vec![]);
        assert_eq!(request.records.len(), 0);
    }

    #[test]
    fn test_records_exceeds_limit() {
        let config = Config::default();
        let records: Vec<UpdateRecordItem> = (0..501)
            .map(|i| UpdateRecordItem {
                record_id: format!("rec{i}"),
                fields: json!({}),
            })
            .collect();
        let request = BatchUpdateRecordRequest::new(config)
            .app_token("app_token".to_string())
            .table_id("table_id".to_string())
            .records(records);
        assert_eq!(request.records.len(), 501);
    }

    #[test]
    fn test_records_at_limit() {
        let config = Config::default();
        let records: Vec<UpdateRecordItem> = (0..500)
            .map(|i| UpdateRecordItem {
                record_id: format!("rec{i}"),
                fields: json!({}),
            })
            .collect();
        let request = BatchUpdateRecordRequest::new(config)
            .app_token("app_token".to_string())
            .table_id("table_id".to_string())
            .records(records);
        assert_eq!(request.records.len(), 500);
    }

    #[test]
    fn test_response_trait() {
        assert_eq!(
            BatchUpdateRecordResponse::data_format(),
            ResponseFormat::Data
        );
    }
}

#[cfg(test)]
mod offline_sixteenth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn item() -> UpdateRecordItem {
        UpdateRecordItem {
            record_id: "rec1".to_string(),
            fields: serde_json::json!({ "name": "n" }),
        }
    }

    #[tokio::test]
    async fn offline_batch_update_execute_and_validation() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/bitable/v1/apps/app/tables/tbl/records/batch_update",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "records": [{ "record_id": "rec1", "fields": { "name": "n" } }] }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        BatchUpdateRecordRequest::new(config.clone())
            .app_token("app".to_string())
            .table_id("tbl".to_string())
            .user_id_type("open_id".to_string())
            .ignore_consistency_check(true)
            .records(vec![item()])
            .execute()
            .await
            .expect("batch update");
        BatchUpdateRecordRequest::new(config)
            .app_token("app".to_string())
            .table_id("tbl".to_string())
            .records(vec![item()])
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("batch update options");
        let blank = Config::builder().app_id("a").app_secret("b").build();
        assert!(
            BatchUpdateRecordRequest::new(blank.clone())
                .table_id("tbl".to_string())
                .records(vec![item()])
                .execute()
                .await
                .is_err()
        );
        assert!(
            BatchUpdateRecordRequest::new(blank.clone())
                .app_token("app".to_string())
                .records(vec![item()])
                .execute()
                .await
                .is_err()
        );
        assert!(
            BatchUpdateRecordRequest::new(blank.clone())
                .app_token("app".to_string())
                .table_id("tbl".to_string())
                .execute()
                .await
                .is_err()
        );
        let oversized: Vec<UpdateRecordItem> = (0..1001)
            .map(|i| UpdateRecordItem {
                record_id: format!("r{i}"),
                fields: serde_json::json!({}),
            })
            .collect();
        assert!(
            BatchUpdateRecordRequest::new(blank)
                .app_token("app".to_string())
                .table_id("tbl".to_string())
                .records(oversized)
                .execute()
                .await
                .is_err()
        );
    }
}
