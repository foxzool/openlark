//! 获取数据知识分类列表
//!
//! docPath: <https://open.feishu.cn/document/aily-v1/data-knowledge/data-knowledge-management/list-2>

use std::collections::HashMap;

use crate::endpoints::AILY_V1_DATA_ASSET_TAGS;
use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, validate_required,
};

/// 获取数据知识分类列表请求
///
/// 用于查询指定应用下的数据知识分类列表。
///
/// # 字段说明
///
/// - `config`: 配置信息
/// - `app_id`: 应用 ID，必填
///
/// # 查询参数
///
/// 通过 `query_param` 方法添加查询参数，如：
/// - `page_size`: 分页大小
/// - `page_token`: 分页标记
///
/// # 示例
///
/// ```rust,ignore
/// let request = ListDataAssetTagsRequest::new(config)
///     .app_id("app_xxx")
///     .query_param("page_size", "50");
/// ```
pub struct ListDataAssetTagsRequest {
    config: Config,
    app_id: String,
    query: HashMap<String, String>,
}

impl ListDataAssetTagsRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            app_id: String::new(),
            query: HashMap::new(),
        }
    }

    /// 应用 ID（路径参数）
    pub fn app_id(mut self, app_id: impl Into<String>) -> Self {
        self.app_id = app_id.into();
        self
    }

    /// 添加查询参数
    pub fn query_param(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.query.insert(key.into(), value.into());
        self
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/aily-v1/data-knowledge/data-knowledge-management/list-2>
    pub async fn execute(self) -> SDKResult<serde_json::Value> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    /// 使用指定请求选项执行请求。
    /// 使用指定请求选项执行请求。
    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<serde_json::Value> {
        // === 必填字段验证 ===
        validate_required!(self.app_id, "app_id 不能为空");

        let url = AILY_V1_DATA_ASSET_TAGS.replace("{app_id}", &self.app_id);
        let mut req: ApiRequest<serde_json::Value> = ApiRequest::get(&url);
        for (k, v) in self.query {
            req = req.query(k, v);
        }
        Transport::request_typed(req, &self.config, Some(option), "获取数据知识分类列表").await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_list_data_asset_tags_request_builder() {
        let config = Config::default();
        let request = ListDataAssetTagsRequest::new(config).app_id("app_xxx");
        assert_eq!(request.app_id, "app_xxx");
    }

    #[test]
    fn test_list_data_asset_tags_request_with_query_param() {
        let config = Config::default();
        let request = ListDataAssetTagsRequest::new(config)
            .app_id("app_xxx")
            .query_param("page_size", "50");
        assert_eq!(request.query.get("page_size"), Some(&"50".to_string()));
    }

    #[test]
    fn test_list_data_asset_tags_request_default_values() {
        let config = Config::default();
        let request = ListDataAssetTagsRequest::new(config);
        assert_eq!(request.app_id, "");
        assert!(request.query.is_empty());
    }

    #[test]
    fn test_list_data_asset_tags_request_with_multiple_params() {
        let config = Config::default();
        let request = ListDataAssetTagsRequest::new(config)
            .app_id("app_xxx")
            .query_param("page_size", "50")
            .query_param("page_token", "token123");
        assert_eq!(request.query.len(), 2);
        assert_eq!(
            request.query.get("page_token"),
            Some(&"token123".to_string())
        );
    }

    #[test]
    fn test_list_data_asset_tags_request_empty_query() {
        let request = ListDataAssetTagsRequest::new(Config::default()).app_id("test_app");
        assert!(request.query.is_empty());
    }

    #[test]
    fn test_list_data_asset_tags_request_url_construction() {
        use crate::endpoints::aily::AILY_V1_DATA_ASSET_TAGS;
        let url = AILY_V1_DATA_ASSET_TAGS.replace("{app_id}", "app_1");
        assert_eq!(url, "/open-apis/aily/v1/apps/app_1/data_asset_tags");
        assert!(
            !url.contains("{"),
            "URL should not contain unreplaced placeholders"
        );
    }
}

#[cfg(test)]
mod offline_thirty_ninth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_aily_data_asset_tag_list() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(
            ListDataAssetTagsRequest::new(config)
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/aily/v1/apps/app1/data_asset_tags"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "ok": true }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        ListDataAssetTagsRequest::new(config.clone())
            .app_id("app1")
            .query_param("page_size", "10")
            .execute()
            .await
            .expect("list");
        ListDataAssetTagsRequest::new(config)
            .app_id("app1")
            .query_param("page_token", "tok")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
