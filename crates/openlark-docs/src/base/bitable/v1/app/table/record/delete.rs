//! Bitable 删除记录
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/bitable-v1/app-table-record/delete>

use openlark_core::{
    api::{ApiResponseTrait, ResponseFormat},
    config::Config,
    error::SDKResult,
    http::Transport,
    validate_required,
};
use serde::{Deserialize, Serialize};

/// 删除记录请求
///
/// 用于删除多维表格中的单条记录。
///
/// # 字段说明
///
/// - `app_token`: 多维表格的 app token，不能为空
/// - `table_id`: 表格的 ID，不能为空
/// - `record_id`: 记录的 ID，不能为空
///
/// # 示例
///
/// ```rust,ignore
/// use openlark_core::config::Config;
/// use openlark_docs::base::bitable::v1::app::table::record::DeleteRecordRequest;
///
/// let config = Config::builder().app_id("app_id").app_secret("app_secret").build();
/// let request = DeleteRecordRequest::new(config)
///     .app_token("app_token".to_string())
///     .table_id("table_id".to_string())
///     .record_id("record_id".to_string());
/// let response = request.execute().await?;
/// println!("记录已删除: {}", response.deleted);
/// ```
#[derive(Debug, Clone)]
pub struct DeleteRecordRequest {
    config: Config,
    app_token: String,
    table_id: String,
    record_id: String,
    /// 是否忽略一致性读写检查
    ignore_consistency_check: Option<bool>,
}

impl DeleteRecordRequest {
    /// 创建新的记录删除请求。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            app_token: String::new(),
            table_id: String::new(),
            record_id: String::new(),
            ignore_consistency_check: None,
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

    /// 设置记录 ID。
    pub fn record_id(mut self, record_id: String) -> Self {
        self.record_id = record_id;
        self
    }

    /// 是否忽略一致性读写检查
    pub fn ignore_consistency_check(mut self, ignore_consistency_check: bool) -> Self {
        self.ignore_consistency_check = Some(ignore_consistency_check);
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<DeleteRecordResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<DeleteRecordResponse> {
        // === 必填字段验证 ===
        validate_required!(self.app_token.trim(), "app_token 不能为空");
        validate_required!(self.table_id.trim(), "table_id 不能为空");
        validate_required!(self.record_id.trim(), "record_id 不能为空");

        use crate::common::api_endpoints::BitableApiV1;

        let api_endpoint =
            BitableApiV1::RecordDelete(self.app_token, self.table_id, self.record_id);
        // #424: method 来自 catalog，保持 path+method+auth locality
        let mut request = api_endpoint.to_request::<DeleteRecordResponse>();

        if let Some(ignore_consistency_check) = self.ignore_consistency_check {
            request = request.query(
                "ignore_consistency_check",
                &ignore_consistency_check.to_string(),
            );
        }

        Transport::request_typed(request, &self.config, Some(option), "删除记录").await
    }
}

/// 删除记录响应。
///
/// 表示记录是否成功删除以及被删除记录的ID。
///
/// # 示例
/// ```json
/// {
///   "deleted": true,
///   "record_id": "recxxxxxxxxxxxx"
/// }
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeleteRecordResponse {
    /// 是否成功删除
    ///
    /// - `true`: 删除成功
    /// - `false`: 删除失败（通常不会出现，失败会抛出异常）
    pub deleted: bool,
    /// 删除的记录 ID
    ///
    /// 被删除记录的唯一标识符
    pub record_id: String,
}

impl ApiResponseTrait for DeleteRecordResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_delete_record_request_builder() {
        let config = Config::default();
        let request = DeleteRecordRequest::new(config)
            .app_token("app_token".to_string())
            .table_id("table_id".to_string())
            .record_id("record_id".to_string());

        assert_eq!(request.app_token, "app_token");
        assert_eq!(request.table_id, "table_id");
        assert_eq!(request.record_id, "record_id");
    }

    #[test]
    fn test_delete_record_with_empty_app_token() {
        let config = Config::default();
        let request = DeleteRecordRequest::new(config)
            .app_token("".to_string())
            .table_id("table_id".to_string())
            .record_id("record_id".to_string());
        assert_eq!(request.app_token, "");
        // 空 app_token 应在 execute_with_options 时被校验拦截
    }

    #[test]
    fn test_delete_record_with_empty_table_id() {
        let config = Config::default();
        let request = DeleteRecordRequest::new(config)
            .app_token("app_token".to_string())
            .table_id("".to_string())
            .record_id("record_id".to_string());
        assert_eq!(request.table_id, "");
        // 空 table_id 应在 execute_with_options 时被校验拦截
    }

    #[test]
    fn test_delete_record_with_empty_record_id() {
        let config = Config::default();
        let request = DeleteRecordRequest::new(config)
            .app_token("app_token".to_string())
            .table_id("table_id".to_string())
            .record_id("".to_string());
        assert_eq!(request.record_id, "");
        // 空 record_id 应在 execute_with_options 时被校验拦截
    }

    #[test]
    fn test_delete_record_request_builder_build() {
        let config = Config::default();
        let request = DeleteRecordRequest::new(config)
            .app_token("app_token".to_string())
            .table_id("table_id".to_string())
            .record_id("record_id".to_string());

        assert_eq!(request.app_token, "app_token");
        assert_eq!(request.table_id, "table_id");
        assert_eq!(request.record_id, "record_id");
    }

    #[test]
    fn test_delete_record_ignore_consistency_check() {
        let config = Config::default();
        let request = DeleteRecordRequest::new(config)
            .app_token("app_token".to_string())
            .table_id("table_id".to_string())
            .record_id("record_id".to_string())
            .ignore_consistency_check(true);

        assert_eq!(request.ignore_consistency_check, Some(true));
    }

    #[test]
    fn test_delete_record_response() {
        let response = DeleteRecordResponse {
            deleted: true,
            record_id: "rec123".to_string(),
        };
        assert!(response.deleted);
        assert_eq!(response.record_id, "rec123");
    }

    #[test]
    fn test_response_trait() {
        assert_eq!(DeleteRecordResponse::data_format(), ResponseFormat::Data);
    }

    #[test]
    fn test_delete_uses_delete_method_from_catalog() {
        // 验证迁移后叶子使用 catalog 的 method（#424）
        let ep = crate::common::api_endpoints::BitableApiV1::RecordDelete(
            "app".into(),
            "tbl".into(),
            "rec".into(),
        );
        let req: openlark_core::api::ApiRequest<DeleteRecordResponse> = ep.to_request();
        assert_eq!(req.method(), &openlark_core::api::HttpMethod::Delete);
        assert!(ep.to_url().contains("/records/rec"));
    }
}

#[cfg(test)]
mod offline_thirty_second_unit {
    use super::*;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_bitable_record_delete() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(DeleteRecordRequest::new(config).execute().await.is_err());
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path_regex(
                r"^/open-apis/bitable/v1/apps/app/tables/tbl/records/rec",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "deleted": true, "record_id": "rec" }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        DeleteRecordRequest::new(config.clone())
            .app_token("app".into())
            .table_id("tbl".into())
            .record_id("rec".into())
            .ignore_consistency_check(true)
            .execute()
            .await
            .expect("delete");
        DeleteRecordRequest::new(config)
            .app_token("app".into())
            .table_id("tbl".into())
            .record_id("rec".into())
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
