//! 获取租户序列列表
//!
//! docPath: <https://open.feishu.cn/document/server-docs/contact-v3/job_family/list>

use openlark_core::{SDKResult, api::ApiRequest, config::Config, http::Transport};

use crate::{
    contact::contact::v3::job_family::models::ListJobFamiliesResponse,
    endpoints::CONTACT_V3_JOB_FAMILIES,
};

/// 获取租户序列列表请求
///
/// 用于分页查询租户下的职级序列列表。
///
/// # 字段说明
///
/// - `config`: 配置信息
/// - `page_size`: 分页大小，可选，默认 10，范围 1~50
/// - `page_token`: 分页标记，可选
/// - `name`: 序列名称，可选，精确匹配
///
/// # 示例
///
/// ```rust,ignore
/// let request = ListJobFamiliesRequest::new(config)
///     .page_size(50)
///     .name("技术序列")
///     .execute().await?;
/// ```
pub struct ListJobFamiliesRequest {
    /// 配置信息。
    config: Config,
    /// 分页大小。
    page_size: Option<i32>,
    /// 分页标记。
    page_token: Option<String>,
    /// 序列名称。
    name: Option<String>,
}

impl ListJobFamiliesRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            page_size: None,
            page_token: None,
            name: None,
        }
    }

    /// 分页大小（查询参数，可选，默认 10，范围 1~50）
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 分页标记（查询参数，可选）
    pub fn page_token(mut self, page_token: impl Into<String>) -> Self {
        self.page_token = Some(page_token.into());
        self
    }

    /// 序列名称（查询参数，可选，精确匹配）
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/server-docs/contact-v3/job_family/list>
    pub async fn execute(self) -> SDKResult<ListJobFamiliesResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<ListJobFamiliesResponse> {
        let mut req: ApiRequest<ListJobFamiliesResponse> = ApiRequest::get(CONTACT_V3_JOB_FAMILIES);

        if let Some(page_size) = self.page_size {
            req = req.query("page_size", page_size.to_string());
        }
        if let Some(page_token) = self.page_token {
            req = req.query("page_token", page_token);
        }
        if let Some(name) = self.name {
            req = req.query("name", name);
        }
        Transport::request_typed(req, &self.config, Some(option), "获取租户序列列表").await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_list_job_families_request_builder() {
        let config = Config::default();
        let request = ListJobFamiliesRequest::new(config).page_size(50);
        assert_eq!(request.page_size, Some(50));
    }

    #[test]
    fn test_list_job_families_request_default_values() {
        let config = Config::default();
        let request = ListJobFamiliesRequest::new(config);
        assert!(request.page_size.is_none());
        assert!(request.page_token.is_none());
        assert!(request.name.is_none());
    }

    #[test]
    fn test_list_job_families_request_with_optional_params() {
        let config = Config::default();
        let request = ListJobFamiliesRequest::new(config)
            .page_size(30)
            .page_token("token123")
            .name("技术序列");
        assert_eq!(request.page_size, Some(30));
        assert_eq!(request.page_token, Some("token123".to_string()));
        assert_eq!(request.name, Some("技术序列".to_string()));
    }

    #[test]
    fn test_list_job_families_request_chaining() {
        let config = Config::default();
        let request = ListJobFamiliesRequest::new(config)
            .name("产品序列")
            .page_size(20);
        assert_eq!(request.name, Some("产品序列".to_string()));
        assert_eq!(request.page_size, Some(20));
    }
}

#[cfg(test)]
mod offline_thirty_third_unit {
    use super::*;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_job_family_list() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path_regex(r"^/open-apis/contact/v3/job_families"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "items": [], "has_more": false }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        ListJobFamiliesRequest::new(config.clone())
            .page_size(10)
            .page_token("tok")
            .name("序列")
            .execute()
            .await
            .expect("list");
        ListJobFamiliesRequest::new(config)
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
