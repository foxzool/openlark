//! 更新免审词条
//!
//! docPath: <https://open.feishu.cn/document/server-docs/baike-v1/entity/update>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    req_option::RequestOption,
    validate_required,
};
use serde::{Deserialize, Serialize};

use crate::baike::baike::v1::models::{Entity, OuterInfo, RelatedMeta, Term, UserIdType};
use crate::common::api_endpoints::BaikeApiV1;

/// 更新免审词条请求体
#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct UpdateEntityReq {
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
    /// 外部系统关联数据
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outer_info: Option<OuterInfo>,
    /// 富文本格式
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rich_text: Option<String>,
}

/// 更新免审词条响应（data）
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UpdateEntityResp {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 更新后的词条实体信息
    pub entity: Option<Entity>,
}

impl ApiResponseTrait for UpdateEntityResp {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 更新免审词条请求
pub struct UpdateEntityRequest {
    config: Config,
    entity_id: String,
    user_id_type: Option<UserIdType>,
    req: UpdateEntityReq,
}

impl UpdateEntityRequest {
    /// 创建新的实例。
    pub fn new(config: Config, entity_id: impl Into<String>, req: UpdateEntityReq) -> Self {
        Self {
            config,
            entity_id: entity_id.into(),
            user_id_type: None,
            req,
        }
    }

    /// 设置 `user_id_type`。
    pub fn user_id_type(mut self, user_id_type: UserIdType) -> Self {
        self.user_id_type = Some(user_id_type);
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<UpdateEntityResp> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(self, option: RequestOption) -> SDKResult<UpdateEntityResp> {
        // ===== 参数校验 =====
        validate_required!(self.entity_id, "entity_id 不能为空");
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
        let mut api_request: ApiRequest<UpdateEntityResp> =
            BaikeApiV1::EntityUpdate(self.entity_id)
                .to_request()
                .body(serde_json::to_value(&self.req)?);
        if let Some(user_id_type) = &self.user_id_type {
            api_request = api_request.query("user_id_type", user_id_type.as_str());
        }

        // ===== 发送请求并返回结果 =====
        Transport::request_typed(api_request, &self.config, Some(option), "更新免审词条").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::baike::baike::v1::models::{DisplayStatus, Term, UserIdType};

    #[test]
    fn test_update_entity_request_builder() {
        let config = Config::default();
        let req = UpdateEntityReq {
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
            UpdateEntityRequest::new(config, "entity_123", req).user_id_type(UserIdType::OpenId);

        assert_eq!(request.entity_id, "entity_123");
        assert_eq!(request.req.main_keys.len(), 1);
        assert_eq!(request.req.description, Some("更新描述".to_string()));
        assert!(request.user_id_type.is_some());
    }

    #[test]
    fn test_update_entity_request_with_aliases() {
        let config = Config::default();
        let req = UpdateEntityReq {
            main_keys: vec![Term {
                key: "update_key".to_string(),
                display_status: DisplayStatus {
                    allow_highlight: true,
                    allow_search: true,
                },
            }],
            aliases: Some(vec![Term {
                key: "new_alias_key".to_string(),
                display_status: DisplayStatus {
                    allow_highlight: true,
                    allow_search: true,
                },
            }]),
            rich_text: Some("<p>更新富文本</p>".to_string()),
            ..Default::default()
        };
        let request = UpdateEntityRequest::new(config, "entity_456", req);

        assert!(request.req.aliases.is_some());
        assert_eq!(request.req.aliases.as_ref().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn test_update_entity_request_validation() {
        let config = Config::default();

        // 测试 entity_id 为空
        let req = UpdateEntityReq {
            main_keys: vec![Term {
                key: "test_key".to_string(),
                display_status: DisplayStatus {
                    allow_highlight: true,
                    allow_search: true,
                },
            }],
            description: Some("描述".to_string()),
            ..Default::default()
        };
        let request = UpdateEntityRequest::new(config.clone(), "", req);
        assert!(
            request
                .execute_with_options(RequestOption::default())
                .await
                .is_err()
        );

        // 测试 main_keys 为空
        let req2 = UpdateEntityReq {
            main_keys: vec![],
            ..Default::default()
        };
        let request2 = UpdateEntityRequest::new(config.clone(), "entity_123", req2);
        assert!(
            request2
                .execute_with_options(RequestOption::default())
                .await
                .is_err()
        );

        // 测试 description 和 rich_text 都为空
        let req3 = UpdateEntityReq {
            main_keys: vec![Term {
                key: "test_key".to_string(),
                display_status: DisplayStatus {
                    allow_highlight: true,
                    allow_search: true,
                },
            }],
            description: None,
            rich_text: None,
            ..Default::default()
        };
        let request3 = UpdateEntityRequest::new(config, "entity_123", req3);
        assert!(
            request3
                .execute_with_options(RequestOption::default())
                .await
                .is_err()
        );
    }

    #[test]
    fn test_response_trait() {
        assert_eq!(UpdateEntityResp::data_format(), ResponseFormat::Data);
    }

    #[test]
    fn test_update_entity_req_default() {
        let req = UpdateEntityReq::default();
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

    fn req() -> UpdateEntityReq {
        UpdateEntityReq {
            main_keys: vec![Term {
                key: "词条".into(),
                display_status: DisplayStatus {
                    allow_highlight: true,
                    allow_search: true,
                },
            }],
            aliases: Some(vec![Term {
                key: "词条".into(),
                display_status: DisplayStatus {
                    allow_highlight: true,
                    allow_search: true,
                },
            }]),
            description: Some("释义".into()),
            related_meta: None,
            outer_info: None,
            rich_text: None,
        }
    }

    #[tokio::test]
    async fn offline_baike_entity_update() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(
            UpdateEntityRequest::new(config.clone(), " ", req())
                .execute()
                .await
                .is_err()
        );
        assert!(
            UpdateEntityRequest::new(config, "e1", UpdateEntityReq::default())
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("PUT"))
            .and(path_regex(r"^/open-apis/baike/v1/entities/e1"))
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
        UpdateEntityRequest::new(config.clone(), "e1", req())
            .user_id_type(UserIdType::OpenId)
            .execute()
            .await
            .expect("update");
        UpdateEntityRequest::new(config, "e1", req())
            .execute_with_options(RequestOption::default())
            .await
            .expect("options");
    }
}

#[cfg(test)]
mod offline_forty_fourth_unit {
    use super::*;

    fn offline_plain_config() -> Config {
        Config::builder().app_id("ci").app_secret("ci").build()
    }

    fn term(key: &str) -> Term {
        Term {
            key: key.into(),
            display_status: crate::baike::baike::v1::models::DisplayStatus {
                allow_highlight: true,
                allow_search: true,
            },
        }
    }

    #[tokio::test]
    async fn offline_entity_update_remaining_validation() {
        let config = offline_plain_config();
        let two = UpdateEntityReq {
            main_keys: vec![term("a"), term("b")],
            description: Some("释义".into()),
            ..UpdateEntityReq::default()
        };
        assert!(
            UpdateEntityRequest::new(config.clone(), "e44", two)
                .execute()
                .await
                .is_err()
        );
        let blank = UpdateEntityReq {
            main_keys: vec![term("  ")],
            description: Some("释义".into()),
            ..UpdateEntityReq::default()
        };
        assert!(
            UpdateEntityRequest::new(config.clone(), "e44", blank)
                .execute()
                .await
                .is_err()
        );
        let alias = UpdateEntityReq {
            main_keys: vec![term("词条")],
            aliases: Some(vec![term(" ")]),
            description: Some("释义".into()),
            ..UpdateEntityReq::default()
        };
        assert!(
            UpdateEntityRequest::new(config, "e44", alias)
                .execute()
                .await
                .is_err()
        );
    }
}
