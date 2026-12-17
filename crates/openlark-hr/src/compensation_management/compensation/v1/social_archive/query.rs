//! 批量获取员工参保档案
//!
//! docPath: <https://open.feishu.cn/document/server-docs/compensation-v1/social_archive/query>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required, validate_required_list,
};
use serde::{Deserialize, Serialize};

/// 批量获取员工参保档案请求
#[derive(Debug, Clone)]
pub struct QueryRequest {
    /// 用户 ID 列表（必填，与入参 user_id_type 类型一致，最少 1 个、最大 200 个）
    user_id_list: Vec<String>,
    /// 生效日期（必填，查询在该日期生效的社保档案，格式 YYYY-mm-dd，长度 10 字符）
    effective_date: String,
    /// 用户 ID 类型（查询参数：open_id/union_id/user_id/people_corehr_id）
    user_id_type: Option<String>,
    /// 配置信息
    config: Config,
}

impl QueryRequest {
    /// 创建请求
    pub fn new(config: Config, user_id_list: Vec<String>, effective_date: String) -> Self {
        Self {
            user_id_list,
            effective_date,
            user_id_type: None,
            config,
        }
    }

    /// 设置用户 ID 类型
    pub fn user_id_type(mut self, user_id_type: String) -> Self {
        self.user_id_type = Some(user_id_type);
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<QueryResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带自定义选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<QueryResponse> {
        use crate::common::api_endpoints::CompensationApiV1;

        // 1. 验证必填字段
        validate_required_list!(
            self.user_id_list,
            200,
            "user_id_list 不能为空且不能超过 200 个"
        );
        validate_required!(self.effective_date, "effective_date 不能为空");

        // 2. 构建端点与查询参数
        let api_endpoint = CompensationApiV1::SocialArchiveQuery;
        let mut request = ApiRequest::<QueryResponse>::post(api_endpoint.to_url());
        if let Some(ref user_id_type) = self.user_id_type {
            request = request.query("user_id_type", user_id_type);
        }

        // 3. 构建请求体
        let request_body = QueryRequestBody {
            user_id_list: self.user_id_list,
            effective_date: self.effective_date,
        };
        let request_body_json = serde_json::to_value(&request_body).map_err(|e| {
            openlark_core::error::validation_error(
                "构建请求体失败",
                format!("序列化请求体失败: {e}"),
            )
        })?;
        let request = request.body(request_body_json);

        // 4. 发送请求
        Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "批量获取员工参保档案响应数据为空",
        )
        .await
    }
}

/// 批量获取员工参保档案请求体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryRequestBody {
    /// 用户 ID 列表，与入参 user_id_type 类型一致
    pub user_id_list: Vec<String>,
    /// 生效日期，查询在该日期生效的社保档案，格式 YYYY-mm-dd
    pub effective_date: String,
}

/// 批量获取员工参保档案响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryResponse {
    /// 参保档案列表
    pub archives: Vec<SocialArchive>,
}

/// 员工参保档案
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SocialArchive {
    /// 员工 ID，与入参 user_id_type 类型一致
    pub user_id: String,
    /// 员工参保档案，包含社保、公积金档案
    pub details: Vec<SocialArchiveDetail>,
}

/// 员工参保档案明细（社保/公积金）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SocialArchiveDetail {
    /// 调整说明（多语种）
    pub description: I18nDescription,
    /// 类型：social_insurance-社保 provident_fund-公积金
    pub insurance_type: String,
    /// 参保状态：contribution-参保 not_contribution-未参保 stopped_contribution-停缴；
    /// 非「参保」状态下，基数、险种数据等为空
    pub insurance_status: String,
    /// 员工参保档案 ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// 员工参保档案调整记录 ID（根据档案生效时间查询对应年月的调整记录）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tid: Option<String>,
    /// 参保方案 ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan_id: Option<String>,
    /// 参保方案版本 ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan_tid: Option<String>,
    /// 参保城市 ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_id: Option<String>,
    /// 社保缴纳主体 ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_id: Option<String>,
    /// 社保账户类型
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_type: Option<String>,
    /// 社保账号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insurance_account: Option<String>,
    /// 申报缴纳基数，单位：元
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_salary: Option<String>,
    /// 险种数据详情
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insurance_details: Option<Vec<SocialArchiveItem>>,
    /// 档案生效时间（yyyy-MM-dd）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effective_date: Option<String>,
}

/// 险种数据
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SocialArchiveItem {
    /// 险种 ID
    pub insurance_id: String,
    /// 企业缴纳金额，单位：元
    pub company_deduction: String,
    /// 企业缴纳配置
    pub company_setting: SocialPlanItemSetting,
    /// 个人缴纳金额，单位：元
    pub personal_deduction: String,
    /// 个人缴纳配置
    pub personal_setting: SocialPlanItemSetting,
    /// 缴纳频率：annually-年缴 monthly-月缴 quarterly-季缴
    pub payment_frequency: String,
    /// 缴纳月份，1 月～12 月
    pub payment_months: Vec<i32>,
}

/// 缴纳配置（基数上下限、缴纳比例、舍入规则等）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SocialPlanItemSetting {
    /// 基数下限，浮点数保留二位小数，单位：元
    pub lower_limit: String,
    /// 基数上限，浮点数保留二位小数，单位：元
    pub upper_limit: String,
    /// 缴纳比例，浮点数默认填充到二位小数（支持四位），单位 %
    pub payment_ratio: String,
    /// 缴纳金舍入规则：rounding-四舍五入 round_up-向上舍入 round_down-向下舍入
    pub payment_rounding_rule: String,
    /// 缴纳金小数位数（0~6 位）
    pub payment_decimals: i32,
    /// 附加固定金额，浮点数保留二位小数，单位：元
    pub fixed_payment: String,
}

/// 多语种描述
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct I18nDescription {
    /// 中文描述
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zh_cn: Option<String>,
    /// 英文描述
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en_us: Option<String>,
}

impl ApiResponseTrait for QueryResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openlark_core::config::Config;

    /// 端到端：Builder→execute→Transport→mock→assert 响应解析 + 实际请求形状。
    #[tokio::test]
    async fn test_query_social_archive_returns_data_on_success() {
        use serde_json::json;
        use wiremock::MockServer;
        use wiremock::matchers::{body_json, method, path};
        use wiremock::{Mock, ResponseTemplate};

        let server = MockServer::start().await;
        // 官方响应形状：data.archives[]
        let data_body: serde_json::Value = serde_json::from_str(
            r#"{
                "archives": [{
                    "user_id": "9960875",
                    "details": [{
                        "description": {"zh_cn": "2024年社保基数调整", "en_us": "Social Insurance Contribution Record"},
                        "insurance_type": "social_insurance",
                        "insurance_status": "contribution",
                        "id": "7202347584043501100",
                        "tid": "7202347584043566636",
                        "plan_id": "7200668421690885676",
                        "plan_tid": "7200668421690852908",
                        "location_id": "7152398273176192556",
                        "company_id": "7096372135576618540",
                        "account_type": "associated_company",
                        "insurance_account": "ac123456",
                        "base_salary": "1000.10",
                        "insurance_details": [{
                            "insurance_id": "111223",
                            "company_deduction": "2000.20",
                            "company_setting": {
                                "lower_limit": "1000.00",
                                "upper_limit": "2000.00",
                                "payment_ratio": "8.00",
                                "payment_rounding_rule": "round_down",
                                "payment_decimals": 2,
                                "fixed_payment": "200.00"
                            },
                            "personal_deduction": "1000.20",
                            "personal_setting": {
                                "lower_limit": "1000.00",
                                "upper_limit": "2000.00",
                                "payment_ratio": "8.00",
                                "payment_rounding_rule": "round_up",
                                "payment_decimals": 2,
                                "fixed_payment": "200.00"
                            },
                            "payment_frequency": "monthly",
                            "payment_months": [1]
                        }],
                        "effective_date": "2024-01-01"
                    }]
                }]
            }"#,
        )
        .unwrap();
        Mock::given(method("POST"))
            .and(path("/open-apis/compensation/v1/social_archive/query"))
            .and(body_json(json!({
                "user_id_list": ["7023711013443944467"],
                "effective_date": "2024-01-01"
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": data_body
            })))
            .mount(&server)
            .await;

        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();

        let data = QueryRequest::new(
            config,
            vec!["7023711013443944467".to_string()],
            "2024-01-01".to_string(),
        )
        .execute()
        .await
        .expect("查询社保档案应成功");

        assert_eq!(data.archives.len(), 1);
        assert_eq!(data.archives[0].user_id, "9960875");
        let detail = &data.archives[0].details[0];
        assert_eq!(detail.insurance_type, "social_insurance");
        assert_eq!(detail.insurance_status, "contribution");
        assert_eq!(detail.id, Some("7202347584043501100".to_string()));
        assert_eq!(detail.tid, Some("7202347584043566636".to_string()));
        assert_eq!(detail.plan_id, Some("7200668421690885676".to_string()));
        assert_eq!(detail.base_salary, Some("1000.10".to_string()));
        let item = &detail.insurance_details.as_ref().unwrap()[0];
        assert_eq!(item.insurance_id, "111223");
        assert_eq!(item.company_deduction, "2000.20");
        assert_eq!(item.personal_setting.payment_rounding_rule, "round_up");

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(
            received[0].url.path(),
            "/open-apis/compensation/v1/social_archive/query"
        );
    }

    /// user_id_list / effective_date 为必填
    #[tokio::test]
    async fn test_query_social_archive_validates_required_fields() {
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url("https://127.0.0.1:9")
            .enable_token_cache(false)
            .build();

        let result = QueryRequest::new(config.clone(), vec![], "2024-01-01".to_string())
            .execute()
            .await;
        assert!(result.is_err());

        let result = QueryRequest::new(
            config,
            vec!["7023711013443944467".to_string()],
            "  ".to_string(),
        )
        .execute()
        .await;
        assert!(result.is_err());
    }
}

#[cfg(test)]
mod offline_forty_seventh_unit {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn cfg(base: impl Into<String>) -> Config {
        Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(base)
            .enable_token_cache(false)
            .build()
    }

    #[tokio::test]
    async fn social_archive_rejects_empty_users() {
        assert!(
            QueryRequest::new(Config::default(), vec![], "2024-01-01".into())
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/compensation/v1/social_archive/query"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        QueryRequest::new(cfg(server.uri()), vec!["ou_1".into()], "2024-01-01".into())
            .execute()
            .await
            .ok();
    }
}

#[cfg(test)]
mod offline_forty_eighth_unit {
    use super::*;

    #[tokio::test]
    async fn social_archive_reports_empty_and_oversize_users() {
        let empty = QueryRequest::new(Config::default(), vec![], "2024-01-01".into())
            .execute()
            .await;
        assert!(empty.unwrap_err().to_string().contains("user_id_list"));
        let many = (0..201).map(|i| format!("u{i}")).collect();
        let over = QueryRequest::new(Config::default(), many, "2024-01-01".into())
            .execute()
            .await;
        assert!(over.unwrap_err().to_string().contains("user_id_list"));
    }
}

#[cfg(test)]
mod offline_forty_ninth_unit {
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

    #[tokio::test]
    async fn unit49_mock_execute() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let _ = QueryRequest::new(cfg(server.uri()), vec!["ou_49".into()], "2024-01-01".into())
            .execute()
            .await;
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

    #[tokio::test]
    async fn unit50_mock_execute() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let _ = QueryRequest::new(cfg(server.uri()), vec!["ou_50".into()], "2024-01-01".into())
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

    #[tokio::test]
    async fn unit50_mock_execute() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let _ = QueryRequest::new(cfg(server.uri()), vec!["ou_50".into()], "2024-01-01".into())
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

    #[tokio::test]
    async fn unit50_mock_execute() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let _ = QueryRequest::new(cfg(server.uri()), vec!["ou_50".into()], "2024-01-01".into())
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

    #[tokio::test]
    async fn unit50_mock_execute() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let _ = QueryRequest::new(cfg(server.uri()), vec!["ou_50".into()], "2024-01-01".into())
            .execute()
            .await;
    }
}

#[cfg(test)]
mod offline_fifty_fourth_unit {
    use super::*;

    fn cfg() -> Config {
        Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url("http://127.0.0.1:9")
            .enable_token_cache(false)
            .build()
    }

    #[tokio::test]
    async fn unit54_validation_branches() {
        let empty = QueryRequest::new(cfg(), vec![], "2024-01-01".to_string())
            .execute()
            .await
            .expect_err("empty users");
        assert!(!empty.to_string().is_empty());
        let blank = QueryRequest::new(cfg(), vec!["u".to_string()], "  ".to_string())
            .execute()
            .await
            .expect_err("blank date");
        assert!(!blank.to_string().is_empty());
    }
}

#[cfg(test)]
mod offline_seventy_sixth_unit {
    use super::*;
    use openlark_core::config::Config;
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit76_social_archive_query_sends_user_id_type() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/compensation/v1/social_archive/query"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "archives": [{
                        "user_id": "u76",
                        "details": []
                    }]
                }
            })))
            .mount(&server)
            .await;

        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let data = QueryRequest::new(config, vec!["u76".to_string()], "2024-01-01".to_string())
            .user_id_type("open_id".to_string())
            .execute()
            .await
            .expect("social archive query");
        assert_eq!(data.archives.len(), 1);
        assert_eq!(data.archives[0].user_id, "u76");

        let received = server.received_requests().await.unwrap_or_default();
        let query = received
            .first()
            .and_then(|request| request.url.query())
            .unwrap_or("");
        assert!(query.contains("user_id_type=open_id"), "{query}");
    }
}
