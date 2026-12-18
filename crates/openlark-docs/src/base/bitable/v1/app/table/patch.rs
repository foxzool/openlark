//! Bitable 更新数据表
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/bitable-v1/app-table/patch>
//!
//! 说明：
//! - 该接口用于更新数据表的基本信息（当前主要是更新数据表名称）。

use openlark_core::{
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    error::SDKResult,
    http::Transport,
    validate_required,
};
use serde::{Deserialize, Serialize};

/// 更新数据表请求。
#[derive(Debug, Clone)]
pub struct PatchTableRequest {
    /// 配置信息
    config: Config,
    /// 多维表格的 app_token
    app_token: String,
    /// 数据表的 table_id
    table_id: String,
    /// 表名
    name: Option<String>,
}

impl PatchTableRequest {
    /// 创建新的数据表更新请求。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            app_token: String::new(),
            table_id: String::new(),
            name: None,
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

    /// 设置表名。
    pub fn name(mut self, name: String) -> Self {
        self.name = Some(name);
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<PatchTableResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<PatchTableResponse> {
        // 参数验证
        validate_required!(self.app_token.trim(), "app_token");

        validate_required!(self.table_id.trim(), "table_id");

        let name = self
            .name
            .ok_or_else(|| openlark_core::error::validation_error("name", "数据表名称不能为空"))?;

        // 验证表名长度
        if name.trim().is_empty() {
            return Err(openlark_core::error::validation_error(
                "name",
                "数据表名称不能为空",
            ));
        }
        if name.len() > 100 {
            return Err(openlark_core::error::validation_error(
                "name",
                "数据表名称长度不能超过100个字符",
            ));
        }

        // 名称不允许包含 `/ \\ ? * : [ ]` 等特殊字符
        if name.contains('/') {
            return Err(openlark_core::error::validation_error(
                "name",
                "数据表名称不能包含 '/'",
            ));
        }
        if name.contains('\\') {
            return Err(openlark_core::error::validation_error(
                "name",
                "数据表名称不能包含 '\\\\'",
            ));
        }
        if name.contains('?') {
            return Err(openlark_core::error::validation_error(
                "name",
                "数据表名称不能包含 '?'",
            ));
        }
        if name.contains('*') {
            return Err(openlark_core::error::validation_error(
                "name",
                "数据表名称不能包含 '*'",
            ));
        }
        if name.contains(':') {
            return Err(openlark_core::error::validation_error(
                "name",
                "数据表名称不能包含 ':'",
            ));
        }
        if name.contains('[') || name.contains(']') {
            return Err(openlark_core::error::validation_error(
                "name",
                "数据表名称不能包含 '[' 或 ']'",
            ));
        }

        // 🚀 使用新的enum+builder系统生成API端点
        // 替代传统的字符串拼接方式，提供类型安全和IDE自动补全
        use crate::common::api_endpoints::BitableApiV1;
        let api_endpoint = BitableApiV1::TablePatch(self.app_token.clone(), self.table_id.clone());

        // 构建请求体
        let request_body = PatchTableRequestBody { name };

        // 创建API请求 - 使用类型安全的URL生成
        let api_request: ApiRequest<PatchTableResponse> = api_endpoint
            .to_request()
            .body(serde_json::to_vec(&request_body)?);

        // 发送请求
        Transport::request_typed(
            api_request,
            &self.config,
            Some(option),
            "Bitable 更新数据表",
        )
        .await
    }
}

/// 更新数据表请求体（内部使用）。
#[derive(Serialize)]
struct PatchTableRequestBody {
    /// 表名
    name: String,
}

/// 更新数据表响应。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PatchTableResponse {
    /// 新的数据表名称
    pub name: Option<String>,
}

impl ApiResponseTrait for PatchTableResponse {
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

    /// 端到端：PATCH .../tables/{table_id} → PatchTableResponse。
    #[tokio::test]
    async fn test_patch_table_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("PATCH"))
            .and(path("/open-apis/bitable/v1/apps/app001/tables/tbl001"))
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
        PatchTableRequest::new(config)
            .app_token("app001".into())
            .table_id("tbl001".into())
            .name("新表名".into())
            .execute()
            .await
            .expect("更新数据表应成功");
        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(
            received[0].url.path(),
            "/open-apis/bitable/v1/apps/app001/tables/tbl001"
        );
    }
}

#[cfg(test)]
mod offline_twenty_first_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn ready(name: &str) -> PatchTableRequest {
        PatchTableRequest::new(
            Config::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .build(),
        )
        .app_token("app001".to_string())
        .table_id("tbl001".to_string())
        .name(name.to_string())
    }

    #[tokio::test]
    async fn offline_bitable_table_patch_validation_and_options() {
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .build();
        assert!(PatchTableRequest::new(config).execute().await.is_err());
        assert!(
            PatchTableRequest::new(
                Config::builder()
                    .app_id("ci_app_id")
                    .app_secret("ci_app_secret")
                    .build()
            )
            .app_token("app001".to_string())
            .table_id("tbl001".to_string())
            .execute()
            .await
            .is_err()
        );
        assert!(ready("   ").execute().await.is_err());
        assert!(ready(&"n".repeat(101)).execute().await.is_err());
        for bad in ["a/b", "a\\b", "a?b", "a*b", "a:b", "a[b", "a]b"] {
            assert!(ready(bad).execute().await.is_err(), "{bad}");
        }

        let server = MockServer::start().await;
        Mock::given(method("PATCH"))
            .and(path("/open-apis/bitable/v1/apps/app001/tables/tbl001"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "name": "新表名" }
            })))
            .mount(&server)
            .await;
        PatchTableRequest::new(
            Config::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .base_url(server.uri())
                .enable_token_cache(false)
                .build(),
        )
        .app_token("app001".to_string())
        .table_id("tbl001".to_string())
        .name("新表名".to_string())
        .execute_with_options(openlark_core::req_option::RequestOption::default())
        .await
        .expect("patch options");
    }
}
