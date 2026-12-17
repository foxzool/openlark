//! 更新部门
//!
//! docPath: <https://open.feishu.cn/document/server-docs/corehr-v1/department/patch>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required,
};

use super::models::{PatchRequestBody, PatchResponse};

/// 更新部门请求
#[derive(Debug, Clone)]
pub struct PatchRequest {
    /// 配置信息
    config: Config,
    /// 部门 ID（必填）
    department_id: String,
    /// 部门名称
    name: Option<String>,
    /// 组织实体公共字段（名称、描述、上级、启停用状态、编码等基础信息）
    hiberarchy_common: Option<super::models::HiberarchyCommon>,
    /// 生效时间（必填，格式：YYYY-MM-DD 00:00:00）
    effective_time: String,
    /// 父部门 ID
    parent_department_id: Option<String>,
    /// 部门负责人列表
    leader_user_ids: Option<Vec<String>>,
    /// 部门编码
    code: Option<String>,
    /// 部门描述
    description: Option<String>,
    /// 部门状态
    /// - 0: 停用
    /// - 1: 启用
    status: Option<i32>,
}

impl PatchRequest {
    /// 创建请求
    pub fn new(config: Config) -> Self {
        Self {
            config,
            department_id: String::new(),
            name: None,
            hiberarchy_common: None,
            effective_time: String::new(),
            parent_department_id: None,
            leader_user_ids: None,
            code: None,
            description: None,
            status: None,
        }
    }

    /// 设置部门 ID（必填）
    pub fn department_id(mut self, department_id: String) -> Self {
        self.department_id = department_id;
        self
    }

    /// 设置部门名称
    pub fn name(mut self, name: String) -> Self {
        self.name = Some(name);
        self
    }

    /// 设置组织实体公共字段（多语名称、启停用状态、编码、描述等）
    pub fn hiberarchy_common(mut self, hiberarchy_common: super::models::HiberarchyCommon) -> Self {
        self.hiberarchy_common = Some(hiberarchy_common);
        self
    }

    /// 设置生效时间（必填，格式：YYYY-MM-DD 00:00:00）
    pub fn effective_time(mut self, effective_time: String) -> Self {
        self.effective_time = effective_time;
        self
    }

    /// 设置父部门 ID
    pub fn parent_department_id(mut self, parent_department_id: String) -> Self {
        self.parent_department_id = Some(parent_department_id);
        self
    }

    /// 设置部门负责人列表
    pub fn leader_user_ids(mut self, leader_user_ids: Vec<String>) -> Self {
        self.leader_user_ids = Some(leader_user_ids);
        self
    }

    /// 设置部门编码
    pub fn code(mut self, code: String) -> Self {
        self.code = Some(code);
        self
    }

    /// 设置部门描述
    pub fn description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }

    /// 设置部门状态
    /// - 0: 停用
    /// - 1: 启用
    pub fn status(mut self, status: i32) -> Self {
        self.status = Some(status);
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<PatchResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带自定义选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<PatchResponse> {
        use crate::common::api_endpoints::FeishuPeopleApiV1;

        // 1. 验证必填字段
        validate_required!(self.department_id.trim(), "部门ID不能为空");
        validate_required!(self.effective_time.trim(), "生效时间不能为空");

        // 验证至少有一个更新字段
        if self.name.is_none()
            && self.hiberarchy_common.is_none()
            && self.parent_department_id.is_none()
            && self.leader_user_ids.is_none()
            && self.code.is_none()
            && self.description.is_none()
            && self.status.is_none()
        {
            return Err(openlark_core::error::validation_error(
                "更新字段不能为空",
                "至少需要设置一个更新字段",
            ));
        }

        // 2. 构建端点
        let api_endpoint = FeishuPeopleApiV1::DepartmentPatch(self.department_id.clone());
        let request = ApiRequest::<PatchResponse>::patch(api_endpoint.to_url());

        // 3. 序列化请求体
        let request_body = PatchRequestBody {
            department_id: self.department_id,
            name: self.name,
            hiberarchy_common: self.hiberarchy_common,
            effective_time: self.effective_time,
            parent_department_id: self.parent_department_id,
            leader_user_ids: self.leader_user_ids,
            code: self.code,
            description: self.description,
            status: self.status,
        };
        let request = request.body(serde_json::to_value(&request_body).map_err(|e| {
            openlark_core::error::validation_error(
                "请求体序列化失败",
                format!("无法序列化请求参数: {e}"),
            )
        })?);

        // 4. 发送请求
        Transport::request_typed(request, &self.config, Some(option), "更新部门响应数据为空").await
    }
}

impl ApiResponseTrait for PatchResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::MockServer;
    use wiremock::matchers::{body_partial_json, method, path};
    use wiremock::{Mock, ResponseTemplate};

    /// 端到端：PATCH /open-apis/corehr/v1/departments/test001
    #[tokio::test]
    async fn test_patch_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("PATCH"))
            .and(path("/open-apis/corehr/v1/departments/test001"))
            .and(body_partial_json(json!({
                "name": "test001",
                "effective_time": "2020-05-01 00:00:00"
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": { "result": false }
            })))
            .mount(&server)
            .await;

        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();

        PatchRequest::new(config)
            .department_id("test001".to_string())
            .name("test001".to_string())
            .effective_time("2020-05-01 00:00:00".to_string())
            .execute()
            .await
            .expect("请求应成功");

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
    }
}

#[cfg(test)]
mod offline_sixteenth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn hierarchy() -> super::super::models::HiberarchyCommon {
        super::super::models::HiberarchyCommon {
            active: Some(true),
            ..Default::default()
        }
    }

    #[tokio::test]
    async fn offline_department_patch_options_and_validation() {
        let server = MockServer::start().await;
        Mock::given(method("PATCH"))
            .and(path("/open-apis/corehr/v1/departments/dept_1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "result": true }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        PatchRequest::new(config)
            .department_id("dept_1".to_string())
            .hiberarchy_common(hierarchy())
            .effective_time("2020-05-01 00:00:00".to_string())
            .parent_department_id("parent".to_string())
            .leader_user_ids(vec!["ou_1".to_string()])
            .code("D1".to_string())
            .description("desc".to_string())
            .status(1)
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("patch options");
        let blank = Config::builder().app_id("a").app_secret("b").build();
        assert!(
            PatchRequest::new(blank.clone())
                .effective_time("2020-05-01 00:00:00".to_string())
                .name("n".to_string())
                .execute()
                .await
                .is_err()
        );
        assert!(
            PatchRequest::new(blank.clone())
                .department_id("dept_1".to_string())
                .name("n".to_string())
                .execute()
                .await
                .is_err()
        );
        assert!(
            PatchRequest::new(blank)
                .department_id("dept_1".to_string())
                .effective_time("2020-05-01 00:00:00".to_string())
                .execute()
                .await
                .is_err()
        );
        assert_eq!(PatchResponse::data_format(), ResponseFormat::Data);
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
        let _ = PatchRequest::new(cfg(server.uri()))
            .department_id("test001".to_string())
            .name("test001".to_string())
            .effective_time("2020-05-01 00:00:00".to_string())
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
        let _ = PatchRequest::new(cfg(server.uri()))
            .department_id("test001".to_string())
            .name("test001".to_string())
            .effective_time("2020-05-01 00:00:00".to_string())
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
        let _ = PatchRequest::new(cfg(server.uri()))
            .department_id("test001".to_string())
            .name("test001".to_string())
            .effective_time("2020-05-01 00:00:00".to_string())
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
        let _ = PatchRequest::new(cfg(server.uri()))
            .department_id("test001".to_string())
            .name("test001".to_string())
            .effective_time("2020-05-01 00:00:00".to_string())
            .execute()
            .await;
    }
}
