//! 获取单个审批实例详情（v4）
//!
//! docPath: <https://open.feishu.cn/document/server-docs/approval-v4/instance/get>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
};
use serde::Deserialize;
use std::sync::Arc;

/// 审批实例详情（v4）
#[derive(Debug, Clone, Deserialize)]
pub struct GetInstanceResponseV4 {
    /// 审批实例 Code
    pub instance_code: String,
    /// 审批定义 Code
    pub approval_code: String,
    /// 审批实例状态
    pub status: String,
}

/// 获取单个审批实例详情请求（v4）
#[derive(Debug, Clone)]
pub struct GetInstanceRequestV4 {
    config: Arc<Config>,
    instance_id: String,
}

impl GetInstanceRequestV4 {
    /// 创建请求实例。
    pub fn new(config: Arc<Config>, instance_id: impl Into<String>) -> Self {
        Self {
            config,
            instance_id: instance_id.into(),
        }
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<GetInstanceResponseV4> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<GetInstanceResponseV4> {
        let api_endpoint =
            crate::common::api_endpoints::ApprovalApiV4::InstanceGet(self.instance_id.clone());
        let request = ApiRequest::<GetInstanceResponseV4>::get(api_endpoint.to_url());

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "响应数据为空",
        )
        .await
    }
}

impl ApiResponseTrait for GetInstanceResponseV4 {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {

    #[test]
    fn test_instance_get_v4_url() {
        let endpoint =
            crate::common::api_endpoints::ApprovalApiV4::InstanceGet("instance_123".to_string());
        assert_eq!(
            endpoint.to_url(),
            "/open-apis/approval/v4/instances/instance_123"
        );
    }
}

#[cfg(test)]
mod offline_twenty_sixth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_approval_instance_get() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/approval/v4/instances/ins1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "instance_code": "ins1", "approval_code": "ap1", "status": "PENDING" }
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
        let resp = GetInstanceRequestV4::new(config.clone(), "ins1")
            .execute()
            .await
            .expect("get");
        assert_eq!(resp.instance_code, "ins1");
        GetInstanceRequestV4::new(config, "ins1")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
