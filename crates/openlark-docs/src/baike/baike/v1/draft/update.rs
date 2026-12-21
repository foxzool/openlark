//! 更新草稿
//!
//! docPath: <https://open.feishu.cn/document/server-docs/baike-v1/draft/update>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    req_option::RequestOption,
    validate_required,
};
use serde::{Deserialize, Serialize};

use crate::baike::baike::v1::models::{RelatedMeta, Term, UserIdType};
use crate::common::api_endpoints::BaikeApiV1;

use super::create::Draft;

/// 更新草稿请求体。
#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct UpdateDraftReq {
    /// 词条 ID（需要更新某个词条时填写）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// 词条名
    pub main_keys: Vec<Term>,
    /// 别名
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aliases: Option<Vec<Term>>,
    /// 纯文本格式词条释义（description 与 rich_text 至少有一个）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// 更多相关信息
    #[serde(skip_serializing_if = "Option::is_none")]
    pub related_meta: Option<RelatedMeta>,
    /// 富文本格式
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rich_text: Option<String>,
}

/// 更新草稿响应（data）
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UpdateDraftResp {
    /// 草稿详情。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub draft: Option<Draft>,
}

impl ApiResponseTrait for UpdateDraftResp {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 更新草稿请求
pub struct UpdateDraftRequest {
    config: Config,
    draft_id: String,
    user_id_type: Option<UserIdType>,
    req: UpdateDraftReq,
}

impl UpdateDraftRequest {
    /// 创建新的草稿更新请求。
    pub fn new(config: Config, draft_id: impl Into<String>, req: UpdateDraftReq) -> Self {
        Self {
            config,
            draft_id: draft_id.into(),
            user_id_type: None,
            req,
        }
    }

    /// 设置用户 ID 类型（query: user_id_type）
    pub fn user_id_type(mut self, user_id_type: UserIdType) -> Self {
        self.user_id_type = Some(user_id_type);
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<UpdateDraftResp> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(self, option: RequestOption) -> SDKResult<UpdateDraftResp> {
        // ===== 参数校验 =====
        validate_required!(self.draft_id, "draft_id 不能为空");
        validate_required!(self.req.main_keys, "main_keys 不能为空");
        if self.req.main_keys.len() > 1 {
            return Err(openlark_core::error::validation_error(
                "main_keys",
                "main_keys 最大长度为 1",
            ));
        }
        for (idx, term) in self.req.main_keys.iter().enumerate() {
            if term.key.trim().is_empty() {
                return Err(openlark_core::error::validation_error(
                    &format!("main_keys[{idx}].key"),
                    "key 不能为空",
                ));
            }
        }
        if let Some(aliases) = &self.req.aliases {
            for (idx, term) in aliases.iter().enumerate() {
                if term.key.trim().is_empty() {
                    return Err(openlark_core::error::validation_error(
                        &format!("aliases[{idx}].key"),
                        "key 不能为空",
                    ));
                }
            }
        }
        if self
            .req
            .description
            .as_deref()
            .unwrap_or_default()
            .is_empty()
            && self.req.rich_text.as_deref().unwrap_or_default().is_empty()
        {
            return Err(openlark_core::error::CoreError::validation_msg(
                "description 与 rich_text 至少填写一个",
            ));
        }

        // ===== 构建请求 =====
        // 使用 catalog 提供 method + path + auth（#443）
        let mut api_request: ApiRequest<UpdateDraftResp> = BaikeApiV1::DraftUpdate(self.draft_id)
            .to_request()
            .body(serde_json::to_value(&self.req)?);
        if let Some(user_id_type) = &self.user_id_type {
            api_request = api_request.query("user_id_type", user_id_type.as_str());
        }

        // ===== 发送请求并返回结果 =====
        Transport::request_typed(api_request, &self.config, Some(option), "更新草稿").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::baike::baike::v1::models::{DisplayStatus, Term, UserIdType};

    #[test]
    fn test_update_draft_request_builder() {
        let config = Config::default();
        let req = UpdateDraftReq {
            main_keys: vec![Term {
                key: "update_key".to_string(),
                display_status: DisplayStatus {
                    allow_highlight: true,
                    allow_search: true,
                },
            }],
            description: Some("更新描述".to_string()),
            ..Default::default()
        };
        let request =
            UpdateDraftRequest::new(config, "draft_123", req).user_id_type(UserIdType::OpenId);

        assert_eq!(request.draft_id, "draft_123");
        assert_eq!(request.req.main_keys.len(), 1);
        assert!(request.user_id_type.is_some());
    }

    #[test]
    fn test_update_draft_request_with_entity_id() {
        let config = Config::default();
        let req = UpdateDraftReq {
            id: Some("entity_456".to_string()),
            main_keys: vec![Term {
                key: "entity_key".to_string(),
                display_status: DisplayStatus {
                    allow_highlight: true,
                    allow_search: true,
                },
            }],
            rich_text: Some("<p>富文本内容</p>".to_string()),
            ..Default::default()
        };
        let request = UpdateDraftRequest::new(config, "draft_789", req);

        assert_eq!(request.req.id, Some("entity_456".to_string()));
    }

    #[tokio::test]
    async fn test_update_draft_request_validation() {
        let config = Config::default();

        // 测试 draft_id 为空
        let req = UpdateDraftReq {
            main_keys: vec![Term {
                key: "测试词条".to_string(),
                display_status: DisplayStatus {
                    allow_highlight: true,
                    allow_search: true,
                },
            }],
            description: Some("描述".to_string()),
            ..Default::default()
        };
        let request = UpdateDraftRequest::new(config.clone(), "", req);
        assert!(
            request
                .execute_with_options(RequestOption::default())
                .await
                .is_err()
        );

        // 测试 main_keys 为空
        let req2 = UpdateDraftReq {
            main_keys: vec![],
            ..Default::default()
        };
        let request2 = UpdateDraftRequest::new(config.clone(), "draft_123", req2);
        assert!(
            request2
                .execute_with_options(RequestOption::default())
                .await
                .is_err()
        );

        // 测试 description 和 rich_text 都为空
        let req3 = UpdateDraftReq {
            main_keys: vec![Term {
                key: "测试词条".to_string(),
                display_status: DisplayStatus {
                    allow_highlight: true,
                    allow_search: true,
                },
            }],
            description: None,
            rich_text: None,
            ..Default::default()
        };
        let request3 = UpdateDraftRequest::new(config, "draft_123", req3);
        assert!(
            request3
                .execute_with_options(RequestOption::default())
                .await
                .is_err()
        );
    }

    #[test]
    fn test_response_trait() {
        assert_eq!(UpdateDraftResp::data_format(), ResponseFormat::Data);
    }

    #[test]
    fn test_update_draft_req_default() {
        let req = UpdateDraftReq::default();
        assert!(req.main_keys.is_empty());
        assert!(req.aliases.is_none());
        assert!(req.description.is_none());
        assert!(req.rich_text.is_none());
    }
}

#[cfg(test)]
mod offline_twenty_eighth_unit {
    use super::*;
    use crate::baike::baike::v1::models::DisplayStatus;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn req() -> UpdateDraftReq {
        UpdateDraftReq {
            id: None,
            main_keys: vec![Term {
                key: "词条".into(),
                display_status: DisplayStatus {
                    allow_highlight: true,
                    allow_search: true,
                },
            }],
            aliases: None,
            description: Some("释义".into()),
            related_meta: None,
            rich_text: None,
        }
    }

    #[tokio::test]
    async fn offline_baike_draft_update() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(
            UpdateDraftRequest::new(config.clone(), " ", req())
                .execute()
                .await
                .is_err()
        );
        assert!(
            UpdateDraftRequest::new(config.clone(), "d1", UpdateDraftReq::default())
                .execute()
                .await
                .is_err()
        );
        let mut blank = req();
        blank.main_keys[0].key = " ".into();
        assert!(
            UpdateDraftRequest::new(config.clone(), "d1", blank)
                .execute()
                .await
                .is_err()
        );
        let mut no_text = req();
        no_text.description = None;
        assert!(
            UpdateDraftRequest::new(config, "d1", no_text)
                .execute()
                .await
                .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("PUT"))
            .and(path_regex(r"^/open-apis/baike/v1/drafts/d1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        UpdateDraftRequest::new(config.clone(), "d1", req())
            .user_id_type(UserIdType::OpenId)
            .execute()
            .await
            .expect("update");
        UpdateDraftRequest::new(config, "d1", req())
            .execute_with_options(RequestOption::default())
            .await
            .expect("options");
    }
}

#[cfg(test)]
mod offline_forty_fifth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn offline_mock_config(base: String) -> Config {
        Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(base)
            .enable_token_cache(false)
            .build()
    }

    use crate::baike::baike::v1::models::DisplayStatus;

    fn term(key: &str) -> Term {
        Term {
            key: key.into(),
            display_status: DisplayStatus {
                allow_highlight: true,
                allow_search: true,
            },
        }
    }

    fn req() -> UpdateDraftReq {
        UpdateDraftReq {
            main_keys: vec![term("词条")],
            description: Some("释义".into()),
            ..Default::default()
        }
    }

    #[tokio::test]
    async fn offline_baike_draft_update_remaining() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        let mut too_many = req();
        too_many.main_keys.push(term("别名"));
        assert!(
            UpdateDraftRequest::new(config.clone(), "d45", too_many)
                .execute()
                .await
                .is_err()
        );
        let mut blank_alias = req();
        blank_alias.aliases = Some(vec![term(" ")]);
        assert!(
            UpdateDraftRequest::new(config, "d45", blank_alias)
                .execute()
                .await
                .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("PUT"))
            .and(path("/open-apis/baike/v1/drafts/d45"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;

        let mut with_alias = req();
        with_alias.aliases = Some(vec![term("别名")]);
        UpdateDraftRequest::new(offline_mock_config(server.uri()), "d45", with_alias)
            .execute_with_options(RequestOption::default())
            .await
            .expect("alias");
    }
}
