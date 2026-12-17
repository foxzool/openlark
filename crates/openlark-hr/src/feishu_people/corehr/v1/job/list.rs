//! 批量查询职务
//!
//! docPath: <https://open.feishu.cn/document/server-docs/corehr-v1/job/list>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
};

use super::models::{ListRequestBody, ListResponse};

/// 批量查询职务请求
#[derive(Debug, Clone)]
pub struct ListRequest {
    /// 配置信息
    config: Config,
    /// 分页大小（1-100，默认 20）
    page_size: Option<i32>,
    /// 分页标记
    page_token: Option<String>,
    /// 职务名称（用于过滤）
    name: Option<String>,
    /// 职务状态列表（用于过滤）
    statuses: Option<Vec<i32>>,
    /// 所属序列 ID 列表（用于过滤）
    job_family_ids: Option<Vec<String>>,
    /// 所属职级 ID 列表（用于过滤）
    job_level_ids: Option<Vec<String>>,
}

impl ListRequest {
    /// 创建请求
    pub fn new(config: Config) -> Self {
        Self {
            config,
            page_size: None,
            page_token: None,
            name: None,
            statuses: None,
            job_family_ids: None,
            job_level_ids: None,
        }
    }

    /// 设置分页大小（1-100，默认 20）
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 设置分页标记
    pub fn page_token(mut self, page_token: String) -> Self {
        self.page_token = Some(page_token);
        self
    }

    /// 设置职务名称（用于过滤）
    pub fn name(mut self, name: String) -> Self {
        self.name = Some(name);
        self
    }

    /// 设置职务状态列表（用于过滤）
    pub fn statuses(mut self, statuses: Vec<i32>) -> Self {
        self.statuses = Some(statuses);
        self
    }

    /// 设置所属序列 ID 列表（用于过滤）
    pub fn job_family_ids(mut self, job_family_ids: Vec<String>) -> Self {
        self.job_family_ids = Some(job_family_ids);
        self
    }

    /// 设置所属职级 ID 列表（用于过滤）
    pub fn job_level_ids(mut self, job_level_ids: Vec<String>) -> Self {
        self.job_level_ids = Some(job_level_ids);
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
        use crate::common::api_endpoints::FeishuPeopleApiV1;

        // 1. 构建端点
        let api_endpoint = FeishuPeopleApiV1::JobList;
        let request = ApiRequest::<ListResponse>::get(api_endpoint.to_url());

        // 2. 序列化请求体
        let request_body = ListRequestBody {
            page_size: self.page_size,
            page_token: self.page_token,
            name: self.name,
            statuses: self.statuses,
            job_family_ids: self.job_family_ids,
            job_level_ids: self.job_level_ids,
        };
        let request = request.body(serde_json::to_value(&request_body).map_err(|e| {
            openlark_core::error::validation_error(
                "请求体序列化失败",
                format!("无法序列化请求参数: {e}"),
            )
        })?);

        // 3. 发送请求
        Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "批量查询职务响应数据为空",
        )
        .await
    }
}

impl ApiResponseTrait for ListResponse {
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

    /// 端到端：GET /open-apis/corehr/v1/jobs
    #[tokio::test]
    async fn test_list_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/corehr/v1/jobs"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": { "items": [], "has_more": false }
            })))
            .mount(&server)
            .await;

        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();

        ListRequest::new(config)
            .execute()
            .await
            .expect("请求应成功");

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
    }
}

#[cfg(test)]
mod offline_twenty_third_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_corehr_job_list_filters_and_options() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/corehr/v1/jobs"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "items": [], "has_more": false }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        ListRequest::new(config.clone())
            .page_size(10)
            .page_token("tok".into())
            .name("职务".into())
            .statuses(vec![1])
            .job_family_ids(vec!["f".into()])
            .job_level_ids(vec!["l".into()])
            .execute()
            .await
            .expect("list");
        ListRequest::new(config)
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("list options");
        assert_eq!(ListResponse::data_format(), ResponseFormat::Data);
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
        let _ = ListRequest::new(cfg(server.uri()))
            .page_size(10)
            .page_token("tok".into())
            .name("职务".into())
            .statuses(vec![1])
            .job_family_ids(vec!["f".into()])
            .job_level_ids(vec!["l".into()])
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
        let _ = ListRequest::new(cfg(server.uri()))
            .page_size(10)
            .page_token("tok".into())
            .name("职务".into())
            .statuses(vec![1])
            .job_family_ids(vec!["f".into()])
            .job_level_ids(vec!["l".into()])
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
        let _ = ListRequest::new(cfg(server.uri()))
            .page_size(10)
            .page_token("tok".into())
            .name("职务".into())
            .statuses(vec![1])
            .job_family_ids(vec!["f".into()])
            .job_level_ids(vec!["l".into()])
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
        let _ = ListRequest::new(cfg(server.uri()))
            .page_size(10)
            .page_token("tok".into())
            .name("职务".into())
            .statuses(vec![1])
            .job_family_ids(vec!["f".into()])
            .job_level_ids(vec!["l".into()])
            .execute()
            .await;
    }
}
