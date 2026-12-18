//! 删除分组
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/task-v2/section/delete>

use crate::common::api_endpoints::TaskApiV2;
use crate::v2::section::models::DeleteSectionResponse;
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    validate_required,
};
use std::sync::Arc;

/// 删除分组请求
#[derive(Debug, Clone)]
pub struct DeleteSectionRequest {
    /// 配置信息
    config: Arc<Config>,
    /// 分组 GUID
    section_guid: String,
}

impl DeleteSectionRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>, section_guid: String) -> Self {
        Self {
            config,
            section_guid,
        }
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<DeleteSectionResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<DeleteSectionResponse> {
        // 验证必填字段
        validate_required!(self.section_guid.trim(), "分组GUID不能为空");

        let api_endpoint = TaskApiV2::SectionDelete(self.section_guid.clone());
        let request = ApiRequest::<DeleteSectionResponse>::delete(api_endpoint.to_url());

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "删除分组",
        )
        .await
    }
}

impl ApiResponseTrait for DeleteSectionResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use std::sync::Arc;

    use super::*;

    #[test]
    fn test_delete_section_request() {
        let config = openlark_core::config::Config::builder()
            .app_id("test")
            .app_secret("test")
            .build();

        let request = DeleteSectionRequest::new(Arc::new(config), "section_456".to_string());

        assert_eq!(request.section_guid, "section_456");
    }
}

#[cfg(test)]
mod offline_thirty_first_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_section_delete() {
        let local = Arc::new(Config::builder().app_id("ci").app_secret("ci").build());
        assert!(
            DeleteSectionRequest::new(local, " ".to_string())
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path("/open-apis/task/v2/sections/s1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "success": true, "section_guid": "s1" }
            })))
            .mount(&server)
            .await;
        let config = Arc::new(
            Config::builder()
                .app_id("ci")
                .app_secret("ci")
                .base_url(server.uri())
                .enable_token_cache(false)
                .build(),
        );
        DeleteSectionRequest::new(config.clone(), "s1".to_string())
            .execute()
            .await
            .expect("ok");
        DeleteSectionRequest::new(config, "s1".to_string())
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
