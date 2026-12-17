//! 获取入职流程列表。
//!
//! `GET /open-apis/corehr/v2/onboarding_flows`，只接受 tenant access token。
//!
//! docPath: <https://open.feishu.cn/document/uAjLw4CM/ukTMukTMukTM/corehr-v2/onboarding_flow/list>

use crate::common::api_endpoints::FeishuPeopleApiV2;
use openlark_core::SDKResult;
use openlark_core::api::{ApiRequest, ApiResponseTrait, ResponseFormat};
use openlark_core::config::Config;
use openlark_core::constants::AccessTokenType;
use openlark_core::http::Transport;
use openlark_core::req_option::RequestOption;
use serde::{Deserialize, Serialize};

/// 获取入职流程列表请求。
#[derive(Debug, Clone)]
pub struct ListOnboardingFlowRequest {
    config: Config,
    page_token: Option<String>,
    page_size: Option<i32>,
}

/// 入职流程名称的多语言文本。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct OnboardingFlowName {
    /// 中文名称。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zh_cn: Option<String>,
    /// 英文名称。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub en_us: Option<String>,
}

/// 入职流程信息。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct OnboardingFlow {
    /// 流程 ID。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// 流程名称。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<OnboardingFlowName>,
}

/// 获取入职流程列表响应数据。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct ListOnboardingFlowResponse {
    /// 入职流程信息列表。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flow_list: Option<Vec<OnboardingFlow>>,
    /// 分页标记，当 has_more 为 true 时返回。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
    /// 是否还有更多项。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_more: Option<bool>,
}

impl ApiResponseTrait for ListOnboardingFlowResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl ListOnboardingFlowRequest {
    /// 创建请求。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            page_token: None,
            page_size: None,
        }
    }

    /// 分页标记。
    pub fn page_token(mut self, page_token: impl Into<String>) -> Self {
        self.page_token = Some(page_token.into());
        self
    }

    /// 分页大小。
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<ListOnboardingFlowResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<ListOnboardingFlowResponse> {
        let request = ApiRequest::<ListOnboardingFlowResponse>::get(
            FeishuPeopleApiV2::OnboardingFlowList.to_url(),
        )
        .with_supported_access_token_types(vec![AccessTokenType::Tenant])
        .query_opt("page_token", self.page_token)
        .query_opt("page_size", self.page_size.map(|value| value.to_string()));
        Transport::request_typed(request, &self.config, Some(option), "获取入职流程列表").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{header, method, path, query_param, query_param_is_missing};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn config(server: &MockServer) -> Config {
        Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build()
    }

    #[test]
    fn endpoint_is_onboarding_flows() {
        assert_eq!(
            FeishuPeopleApiV2::OnboardingFlowList.to_url(),
            "/open-apis/corehr/v2/onboarding_flows"
        );
    }

    #[tokio::test]
    async fn list_reads_flow_list() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/corehr/v2/onboarding_flows"))
            .and(query_param("page_size", "10"))
            .and(header("Authorization", "Bearer test-tenant-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "flow_list": [{
                        "id": "628caefb0eb4ac9c806982ee",
                        "name": {"zh_cn": "默认入职流程", "en_us": "Default onboarding"}
                    }]
                }
            })))
            .expect(1)
            .mount(&server)
            .await;

        let response = ListOnboardingFlowRequest::new(config(&server))
            .page_size(10)
            .execute_with_options(
                RequestOption::builder()
                    .tenant_access_token("test-tenant-token")
                    .build(),
            )
            .await
            .expect("请求应成功");
        let flow = response
            .flow_list
            .and_then(|mut items| items.pop())
            .expect("应返回一条流程");
        assert_eq!(flow.id.as_deref(), Some("628caefb0eb4ac9c806982ee"));
        assert_eq!(
            flow.name.and_then(|name| name.zh_cn),
            Some("默认入职流程".to_string())
        );
    }
    #[tokio::test]
    async fn list_page_token_feeds_next_page() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/corehr/v2/onboarding_flows"))
            .and(query_param("page_size", "1"))
            .and(query_param("page_token", "tok2"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "flow_list": [{"id": "flow2"}],
                    "has_more": false
                }
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/open-apis/corehr/v2/onboarding_flows"))
            .and(query_param("page_size", "1"))
            .and(query_param_is_missing("page_token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "flow_list": [{"id": "flow1"}],
                    "page_token": "tok2",
                    "has_more": true
                }
            })))
            .expect(1)
            .mount(&server)
            .await;

        let option = || {
            RequestOption::builder()
                .tenant_access_token("test-tenant-token")
                .build()
        };
        let first = ListOnboardingFlowRequest::new(config(&server))
            .page_size(1)
            .execute_with_options(option())
            .await
            .expect("第一页请求应成功");
        assert_eq!(first.has_more, Some(true));
        let token = first.page_token.expect("第一页应返回新的 page_token");
        assert_eq!(token, "tok2");

        let second = ListOnboardingFlowRequest::new(config(&server))
            .page_size(1)
            .page_token(token)
            .execute_with_options(option())
            .await
            .expect("第二页请求应成功");
        assert_eq!(second.has_more, Some(false));
        assert_eq!(second.page_token, None);
        let flow = second
            .flow_list
            .and_then(|mut items| items.pop())
            .expect("第二页应返回一条流程");
        assert_eq!(flow.id.as_deref(), Some("flow2"));
    }

    #[tokio::test]
    async fn unit60_default_execute_reads_flow_list() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/corehr/v2/onboarding_flows"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "flow_list": [{"id": "flow-default"}]
                }
            })))
            .mount(&server)
            .await;
        let response = ListOnboardingFlowRequest::new(config(&server))
            .execute()
            .await
            .expect("default execute");
        let flow = response
            .flow_list
            .and_then(|mut items| items.pop())
            .expect("flow");
        assert_eq!(flow.id.as_deref(), Some("flow-default"));
    }
}
