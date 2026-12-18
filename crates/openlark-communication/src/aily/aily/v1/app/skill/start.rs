//! 调用技能
//!
//! docPath: <https://open.feishu.cn/document/aily-v1/app-skill/start>

use crate::endpoints::AILY_V1_SKILL_START;
use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, validate_required,
};
use serde::{Deserialize, Serialize};

/// 技能全局变量（官方 skill_global_variable）
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SkillGlobalVariable {
    /// 触发技能的消息文本；即用户在飞书机器人等渠道对话输入的内容，长度范围 0~40960 字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// 触发技能的文件信息（如 OCR 节点等所需消费的图片文件），每项长度不超过 32 字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<String>>,
    /// 渠道信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel: Option<SkillChannel>,
}

impl SkillGlobalVariable {
    /// 创建新的技能全局变量。
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置触发技能的消息文本。
    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = Some(query.into());
        self
    }

    /// 设置触发技能的文件信息。
    pub fn files(mut self, files: Vec<String>) -> Self {
        self.files = Some(files);
        self
    }

    /// 设置渠道信息。
    pub fn channel(mut self, channel: SkillChannel) -> Self {
        self.channel = Some(channel);
        self
    }
}

/// 渠道信息（官方 channel）
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SkillChannel {
    /// 自定义传入的变量（JSON 字符串），可在 Workflow 技能全局变量中消费，长度范围 0~255 字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variables: Option<String>,
}

impl SkillChannel {
    /// 创建新的渠道信息。
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置自定义传入的变量。
    pub fn variables(mut self, variables: impl Into<String>) -> Self {
        self.variables = Some(variables.into());
        self
    }
}

/// 调用技能请求体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartSkillBody {
    /// 技能输入参数。
    pub input: serde_json::Value,
    /// 技能的全局变量。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global_variable: Option<SkillGlobalVariable>,
}

impl StartSkillBody {
    /// 创建新的请求构建器。
    pub fn new(input: serde_json::Value) -> Self {
        Self {
            input,
            global_variable: None,
        }
    }

    /// 设置技能的全局变量。
    pub fn global_variable(mut self, global_variable: SkillGlobalVariable) -> Self {
        self.global_variable = Some(global_variable);
        self
    }
}

/// 调用技能请求
///
/// 用于调用指定的 Aily 技能。
///
/// # 字段说明
///
/// - `config`: 配置信息
/// - `app_id`: 应用 ID，必填
/// - `skill_id`: 技能 ID，必填
///
/// # 请求体字段
///
/// - `input`: 技能输入参数
/// - `global_variable`: 技能的全局变量（可选，含 `query`/`files`/`channel`）
///
/// # 示例
///
/// ```rust,ignore
/// let body = StartSkillBody::new(serde_json::json!({"query": "你好"}))
///     .global_variable(SkillGlobalVariable::new().query("你好"));
/// let request = StartSkillRequest::new(config)
///     .app_id("app_xxx")
///     .skill_id("skill_xxx")
///     .execute(body).await?;
/// ```
pub struct StartSkillRequest {
    config: Config,
    app_id: String,
    skill_id: String,
}

impl StartSkillRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            app_id: String::new(),
            skill_id: String::new(),
        }
    }

    /// 应用 ID（路径参数）
    pub fn app_id(mut self, app_id: impl Into<String>) -> Self {
        self.app_id = app_id.into();
        self
    }

    /// 技能 ID（路径参数）
    pub fn skill_id(mut self, skill_id: impl Into<String>) -> Self {
        self.skill_id = skill_id.into();
        self
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/aily-v1/app-skill/start>
    pub async fn execute(self, body: StartSkillBody) -> SDKResult<serde_json::Value> {
        self.execute_with_options(body, openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    /// 使用指定请求选项执行请求。
    /// 使用指定请求选项执行请求。
    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        body: StartSkillBody,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<serde_json::Value> {
        // === 必填字段验证 ===
        validate_required!(self.app_id, "app_id 不能为空");
        validate_required!(self.skill_id, "skill_id 不能为空");

        let url = AILY_V1_SKILL_START
            .replace("{app_id}", &self.app_id)
            .replace("{skill_id}", &self.skill_id);
        let req: ApiRequest<StartSkillBody> = ApiRequest::post(&url).json_body(&body);

        Transport::request_typed(req, &self.config, Some(option), "调用技能").await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_start_skill_request_builder() {
        let config = Config::default();
        let request = StartSkillRequest::new(config)
            .app_id("app_xxx")
            .skill_id("skill_xxx");
        assert_eq!(request.app_id, "app_xxx");
        assert_eq!(request.skill_id, "skill_xxx");
    }

    #[test]
    fn test_start_skill_body_builder() {
        let input = serde_json::json!({"query": "测试"});
        let body = StartSkillBody::new(input);
        assert_eq!(body.input["query"], "测试");
        assert!(body.global_variable.is_none());
    }

    #[test]
    fn test_start_skill_body_with_global_variable() {
        // 官方请求示例形状：{"global_variable":{"query":"你好"}}
        let body = StartSkillBody::new(serde_json::json!({}))
            .global_variable(SkillGlobalVariable::new().query("你好"));
        let json = serde_json::to_value(&body).unwrap();
        assert_eq!(json["global_variable"]["query"], "你好");
        assert!(json["global_variable"].get("files").is_none());
        assert!(json["global_variable"].get("channel").is_none());
    }

    #[test]
    fn test_skill_global_variable_full_shape() {
        let gv = SkillGlobalVariable::new()
            .query("你好")
            .files(vec!["file_4d9nu1ev3a2rq".to_string()])
            .channel(SkillChannel::new().variables("{\"custom_key\": \"custom_value\"}"));
        let json = serde_json::to_value(&gv).unwrap();
        assert_eq!(json["query"], "你好");
        assert_eq!(json["files"][0], "file_4d9nu1ev3a2rq");
        assert_eq!(
            json["channel"]["variables"],
            "{\"custom_key\": \"custom_value\"}"
        );
    }

    #[test]
    fn test_start_skill_request_default_values() {
        let config = Config::default();
        let request = StartSkillRequest::new(config);
        assert_eq!(request.app_id, "");
        assert_eq!(request.skill_id, "");
    }

    #[test]
    fn test_start_skill_request_chaining() {
        let config = Config::default();
        let request = StartSkillRequest::new(config)
            .app_id("app_123")
            .skill_id("skill_456");
        assert_eq!(request.app_id, "app_123");
        assert_eq!(request.skill_id, "skill_456");
    }

    #[test]
    fn test_start_skill_body_with_complex_input() {
        let input = serde_json::json!({
            "query": "问题",
            "context": ["上下文1", "上下文2"]
        });
        let body = StartSkillBody::new(input);
        assert!(body.input["query"].is_string());
    }

    #[test]
    fn test_start_skill_request_url_construction() {
        use crate::endpoints::aily::AILY_V1_SKILL_START;
        let url = AILY_V1_SKILL_START
            .replace("{app_id}", "app_1")
            .replace("{skill_id}", "skill_1");
        assert_eq!(url, "/open-apis/aily/v1/apps/app_1/skills/skill_1/start");
        assert!(
            !url.contains("{"),
            "URL should not contain unreplaced placeholders"
        );
    }
}

#[cfg(test)]
mod offline_thirty_seventh_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_skill_start() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        let body = StartSkillBody::new(serde_json::json!({ "query": "hi" }));
        assert!(
            StartSkillRequest::new(config)
                .execute(body.clone())
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/aily/v1/apps/app1/skills/skill1/start"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "input": { "query": "hi" } }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        StartSkillRequest::new(config.clone())
            .app_id("app1")
            .skill_id("skill1")
            .execute(body.clone())
            .await
            .expect("start");
        StartSkillRequest::new(config)
            .app_id("app1")
            .skill_id("skill1")
            .execute_with_options(body, openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
