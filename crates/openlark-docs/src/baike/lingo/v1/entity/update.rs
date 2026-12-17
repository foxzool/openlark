//! 更新免审词条
//!
//! docPath: <https://open.feishu.cn/document/lingo-v1/entity/update>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    req_option::RequestOption,
    validate_required,
};
use serde::{Deserialize, Serialize};

use crate::baike::lingo::v1::models::{Entity, EntityBody, UserIdType};
use crate::common::api_endpoints::LingoApiV1;

/// 更新免审词条响应（data）
#[derive(Debug, Clone, Serialize, Deserialize)]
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
    body: EntityBody,
    user_id_type: Option<UserIdType>,
}

impl UpdateEntityRequest {
    /// 创建新的实例。
    pub fn new(config: Config, entity_id: impl Into<String>, body: EntityBody) -> Self {
        Self {
            config,
            entity_id: entity_id.into(),
            body,
            user_id_type: None,
        }
    }

    /// 用户 ID 类型（query: user_id_type）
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
        validate_required!(self.body.main_keys, "main_keys 不能为空");
        if self
            .body
            .description
            .as_deref()
            .unwrap_or_default()
            .is_empty()
            && self
                .body
                .rich_text
                .as_deref()
                .unwrap_or_default()
                .is_empty()
        {
            return Err(openlark_core::error::CoreError::validation_msg(
                "description 与 rich_text 至少填写一个",
            ));
        }

        // ===== 序列化请求体 =====
        let body = serde_json::to_value(&self.body).map_err(|e| {
            openlark_core::error::serialization_error("序列化更新免审词条请求体失败", Some(e))
        })?;

        // ===== 构建请求 =====
        let mut api_request: ApiRequest<UpdateEntityResp> =
            LingoApiV1::EntityUpdate(self.entity_id)
                .to_request()
                .body(body);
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
    use crate::baike::lingo::v1::models::{DisplayStatus, Term, UserIdType};

    #[test]
    fn test_update_lingo_entity_request_builder() {
        let config = Config::default();
        let body = EntityBody {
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
            UpdateEntityRequest::new(config, "entity_123", body).user_id_type(UserIdType::OpenId);

        assert_eq!(request.entity_id, "entity_123");
        assert_eq!(request.body.main_keys.len(), 1);
        assert!(request.user_id_type.is_some());
    }

    #[test]
    fn test_update_lingo_entity_request_with_rich_text() {
        let config = Config::default();
        let body = EntityBody {
            main_keys: vec![Term {
                key: "rich_key".to_string(),
                display_status: DisplayStatus {
                    allow_highlight: true,
                    allow_search: true,
                },
            }],
            rich_text: Some("<p>富文本内容</p>".to_string()),
            ..Default::default()
        };
        let request = UpdateEntityRequest::new(config, "entity_456", body);

        assert_eq!(request.entity_id, "entity_456");
        assert!(request.body.rich_text.is_some());
    }

    #[tokio::test]
    async fn test_update_lingo_entity_request_validation() {
        let config = Config::default();

        // 测试 entity_id 为空
        let body = EntityBody {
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
        let request = UpdateEntityRequest::new(config.clone(), "", body);
        assert!(
            request
                .execute_with_options(RequestOption::default())
                .await
                .is_err()
        );

        // 测试 main_keys 为空
        let body2 = EntityBody {
            ..Default::default()
        };
        let request2 = UpdateEntityRequest::new(config.clone(), "entity_123", body2);
        assert!(
            request2
                .execute_with_options(RequestOption::default())
                .await
                .is_err()
        );

        // 测试 description 和 rich_text 都为空
        let body3 = EntityBody {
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
        let request3 = UpdateEntityRequest::new(config, "entity_123", body3);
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
}

#[cfg(test)]
mod offline_thirty_ninth_unit {
    use super::*;
    use crate::baike::lingo::v1::models::{DisplayStatus, Term, UserIdType};
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn body() -> EntityBody {
        EntityBody {
            main_keys: vec![Term {
                key: "词".to_string(),
                display_status: DisplayStatus {
                    allow_highlight: true,
                    allow_search: true,
                },
            }],
            description: Some("释义".to_string()),
            ..Default::default()
        }
    }

    #[tokio::test]
    async fn offline_lingo_entity_update() {
        let server = MockServer::start().await;
        Mock::given(method("PUT"))
            .and(path("/open-apis/lingo/v1/entities/ent1"))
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
        UpdateEntityRequest::new(config.clone(), "ent1", body())
            .user_id_type(UserIdType::OpenId)
            .execute()
            .await
            .expect("update");
        UpdateEntityRequest::new(config, "ent1", body())
            .user_id_type(UserIdType::OpenId)
            .execute_with_options(RequestOption::default())
            .await
            .expect("options");
    }

    #[tokio::test]
    async fn unit53_update_entity_user_id_type_query() {
        let server = MockServer::start().await;
        Mock::given(method("PUT"))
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
        let _ = UpdateEntityRequest::new(config, "ent53", body())
            .user_id_type(UserIdType::UserId)
            .execute()
            .await;
    }

    #[tokio::test]
    async fn unit87_update_entity_without_user_id_type() {
        let server = MockServer::start().await;
        Mock::given(method("PUT"))
            .and(path("/open-apis/lingo/v1/entities/ent87"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "entity": null }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let response = UpdateEntityRequest::new(config, "ent87", body())
            .execute()
            .await
            .expect("update without user id type");
        assert!(response.entity.is_none());
    }
}
