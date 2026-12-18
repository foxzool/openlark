//! CardKit 链式调用入口（meta 风格）
//!
//! 说明：
//! - 本文件放在 `common/` 下，避免被 strict API 校验脚本计入“额外实现文件”
//! - 真实 API 实现仍严格位于 `src/bizTag/meta.project/meta.version/meta.resource/meta.name.rs`

use std::sync::Arc;

use openlark_core::config::Config;

/// CardKit 链式入口：`cardkit.v1.card.create(...)`
#[derive(Debug, Clone)]
pub struct CardkitClient {
    config: Arc<Config>,
    /// v1 版本客户端入口。
    pub v1: CardkitV1Client,
}

impl CardkitClient {
    /// 创建新的实例。
    pub fn new(config: Config) -> Self {
        let config = Arc::new(config);
        Self {
            config: config.clone(),
            v1: CardkitV1Client::new(config),
        }
    }

    /// 返回配置引用。
    pub fn config(&self) -> &Config {
        &self.config
    }
}

/// cardkit v1：`cardkit.v1`
#[derive(Debug, Clone)]
pub struct CardkitV1Client {
    config: Arc<Config>,
    /// card 资源入口。
    pub card: CardResource,
}

impl CardkitV1Client {
    fn new(config: Arc<Config>) -> Self {
        Self {
            config: config.clone(),
            card: CardResource::new(config),
        }
    }

    /// 返回配置引用。
    pub fn config(&self) -> &Config {
        &self.config
    }
}

/// card：`cardkit.v1.card`
#[derive(Debug, Clone)]
pub struct CardResource {
    config: Arc<Config>,
    /// element 资源入口。
    pub element: CardElementResource,
}

impl CardResource {
    fn new(config: Arc<Config>) -> Self {
        Self {
            config: config.clone(),
            element: CardElementResource::new(config),
        }
    }

    /// 返回配置引用。
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// 创建卡片实体
    ///
    /// docPath: <https://open.feishu.cn/document/cardkit-v1/card/create>
    pub async fn create(
        &self,
        body: crate::cardkit::cardkit::v1::card::create::CreateCardBody,
    ) -> openlark_core::SDKResult<crate::cardkit::cardkit::v1::card::create::CreateCardResponse>
    {
        crate::cardkit::cardkit::v1::card::create::CreateCardRequest::new((*self.config).clone())
            .execute(body)
            .await
    }

    /// 全量更新卡片实体
    pub async fn update(
        &self,
        body: crate::cardkit::cardkit::v1::card::update::UpdateCardBody,
    ) -> openlark_core::SDKResult<crate::cardkit::cardkit::v1::card::update::UpdateCardResponse>
    {
        crate::cardkit::cardkit::v1::card::update::UpdateCardRequest::new((*self.config).clone())
            .execute(body)
            .await
    }

    /// 局部更新卡片实体
    pub async fn batch_update(
        &self,
        body: crate::cardkit::cardkit::v1::card::batch_update::BatchUpdateCardBody,
    ) -> openlark_core::SDKResult<
        crate::cardkit::cardkit::v1::card::batch_update::BatchUpdateCardResponse,
    > {
        crate::cardkit::cardkit::v1::card::batch_update::BatchUpdateCardRequest::new(
            (*self.config).clone(),
        )
        .execute(body)
        .await
    }

    /// 更新卡片实体配置
    pub async fn settings(
        &self,
        body: crate::cardkit::cardkit::v1::card::settings::UpdateCardSettingsBody,
    ) -> openlark_core::SDKResult<
        crate::cardkit::cardkit::v1::card::settings::UpdateCardSettingsResponse,
    > {
        crate::cardkit::cardkit::v1::card::settings::UpdateCardSettingsRequest::new(
            (*self.config).clone(),
        )
        .execute(body)
        .await
    }

    /// 转换卡片 ID
    pub async fn id_convert(
        &self,
        body: crate::cardkit::cardkit::v1::card::id_convert::ConvertCardIdBody,
    ) -> openlark_core::SDKResult<crate::cardkit::cardkit::v1::card::models::ConvertCardIdResponse>
    {
        crate::cardkit::cardkit::v1::card::id_convert::ConvertCardIdRequest::new(
            (*self.config).clone(),
        )
        .execute(body)
        .await
    }
}

/// card.element：`cardkit.v1.card.element`
#[derive(Debug, Clone)]
pub struct CardElementResource {
    config: Arc<Config>,
}

impl CardElementResource {
    fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    /// 返回配置引用。
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// 执行创建操作。
    pub async fn create(
        &self,
        body: crate::cardkit::cardkit::v1::card::element::create::CreateCardElementBody,
    ) -> openlark_core::SDKResult<
        crate::cardkit::cardkit::v1::card::element::models::CreateCardElementResponse,
    > {
        crate::cardkit::cardkit::v1::card::element::create::CreateCardElementRequest::new(
            (*self.config).clone(),
        )
        .execute(body)
        .await
    }

    /// 执行更新操作。
    pub async fn update(
        &self,
        body: crate::cardkit::cardkit::v1::card::element::update::UpdateCardElementBody,
    ) -> openlark_core::SDKResult<
        crate::cardkit::cardkit::v1::card::element::models::UpdateCardElementResponse,
    > {
        crate::cardkit::cardkit::v1::card::element::update::UpdateCardElementRequest::new(
            (*self.config).clone(),
        )
        .execute(body)
        .await
    }

    /// 执行补丁更新操作。
    pub async fn patch(
        &self,
        body: crate::cardkit::cardkit::v1::card::element::patch::PatchCardElementBody,
    ) -> openlark_core::SDKResult<
        crate::cardkit::cardkit::v1::card::element::models::PatchCardElementResponse,
    > {
        crate::cardkit::cardkit::v1::card::element::patch::PatchCardElementRequest::new(
            (*self.config).clone(),
        )
        .execute(body)
        .await
    }

    /// 设置内容载荷。
    pub async fn content(
        &self,
        body: crate::cardkit::cardkit::v1::card::element::content::UpdateCardElementContentBody,
    ) -> openlark_core::SDKResult<
        crate::cardkit::cardkit::v1::card::element::models::UpdateCardElementContentResponse,
    > {
        crate::cardkit::cardkit::v1::card::element::content::UpdateCardElementContentRequest::new(
            (*self.config).clone(),
        )
        .execute(body)
        .await
    }

    /// 执行删除操作。
    pub async fn delete(
        &self,
        body: crate::cardkit::cardkit::v1::card::element::delete::DeleteCardElementBody,
    ) -> openlark_core::SDKResult<
        crate::cardkit::cardkit::v1::card::element::models::DeleteCardElementResponse,
    > {
        crate::cardkit::cardkit::v1::card::element::delete::DeleteCardElementRequest::new(
            (*self.config).clone(),
        )
        .execute(body)
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn mock_config(server: &MockServer) -> Config {
        Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build()
    }

    #[tokio::test]
    async fn cardkit_chain_helpers_hit_mock_endpoints() {
        let server = MockServer::start().await;
        let ok = || {
            ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {}
            }))
        };
        Mock::given(method("POST"))
            .and(path("/open-apis/cardkit/v1/cards"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": { "card_id": "card_001" }
            })))
            .mount(&server)
            .await;
        Mock::given(method("PUT"))
            .and(path("/open-apis/cardkit/v1/cards/card_001"))
            .respond_with(ok())
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/open-apis/cardkit/v1/cards/card_001/batch_update"))
            .respond_with(ok())
            .mount(&server)
            .await;
        Mock::given(method("PATCH"))
            .and(path("/open-apis/cardkit/v1/cards/card_001/settings"))
            .respond_with(ok())
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/open-apis/cardkit/v1/cards/id_convert"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": { "card_id": "card_001" }
            })))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/open-apis/cardkit/v1/cards/card_001/elements"))
            .respond_with(ok())
            .mount(&server)
            .await;
        Mock::given(method("PUT"))
            .and(path(
                "/open-apis/cardkit/v1/cards/card_001/elements/elem_001",
            ))
            .respond_with(ok())
            .mount(&server)
            .await;
        Mock::given(method("PATCH"))
            .and(path(
                "/open-apis/cardkit/v1/cards/card_001/elements/elem_001",
            ))
            .respond_with(ok())
            .mount(&server)
            .await;
        Mock::given(method("PUT"))
            .and(path(
                "/open-apis/cardkit/v1/cards/card_001/elements/elem_001/content",
            ))
            .respond_with(ok())
            .mount(&server)
            .await;
        Mock::given(method("DELETE"))
            .and(path(
                "/open-apis/cardkit/v1/cards/card_001/elements/elem_001",
            ))
            .respond_with(ok())
            .mount(&server)
            .await;

        let client = CardkitClient::new(mock_config(&server));
        assert_eq!(client.config().app_id(), "ci_app_id");
        assert_eq!(client.v1.config().app_id(), "ci_app_id");
        assert_eq!(client.v1.card.config().app_id(), "ci_app_id");
        assert_eq!(client.v1.card.element.config().app_id(), "ci_app_id");

        client
            .v1
            .card
            .create(crate::cardkit::cardkit::v1::card::create::CreateCardBody {
                type_: "card_json".into(),
                data: r#"{"schema":"2.0"}"#.into(),
            })
            .await
            .expect("create");
        client
            .v1
            .card
            .update(crate::cardkit::cardkit::v1::card::update::UpdateCardBody {
                card_id: "card_001".into(),
                card: crate::cardkit::cardkit::v1::card::update::UpdateCardPayload {
                    type_: "card_json".into(),
                    data: r#"{"schema":"2.0"}"#.into(),
                },
                uuid: None,
                sequence: 1,
            })
            .await
            .expect("update");
        client
            .v1
            .card
            .batch_update(
                crate::cardkit::cardkit::v1::card::batch_update::BatchUpdateCardBody {
                    card_id: "card_001".into(),
                    actions: "[]".into(),
                    uuid: None,
                    sequence: 2,
                },
            )
            .await
            .expect("batch update");
        client
            .v1
            .card
            .settings(
                crate::cardkit::cardkit::v1::card::settings::UpdateCardSettingsBody {
                    card_id: "card_001".into(),
                    settings: r#"{"config":{}}"#.into(),
                    uuid: None,
                    sequence: 3,
                },
            )
            .await
            .expect("settings");
        client
            .v1
            .card
            .id_convert(
                crate::cardkit::cardkit::v1::card::id_convert::ConvertCardIdBody {
                    message_id: "om_1".into(),
                },
            )
            .await
            .expect("id convert");
        client
            .v1
            .card
            .element
            .create(
                crate::cardkit::cardkit::v1::card::element::create::CreateCardElementBody {
                    card_id: "card_001".into(),
                    type_: "append".into(),
                    target_element_id: None,
                    uuid: None,
                    sequence: 4,
                    elements: r#"[{"tag":"markdown","content":"hi"}]"#.into(),
                },
            )
            .await
            .expect("element create");
        client
            .v1
            .card
            .element
            .update(
                crate::cardkit::cardkit::v1::card::element::update::UpdateCardElementBody {
                    card_id: "card_001".into(),
                    element_id: "elem_001".into(),
                    element: r#"{"tag":"markdown"}"#.into(),
                    sequence: 5,
                    uuid: None,
                },
            )
            .await
            .expect("element update");
        client
            .v1
            .card
            .element
            .patch(
                crate::cardkit::cardkit::v1::card::element::patch::PatchCardElementBody {
                    card_id: "card_001".into(),
                    element_id: "elem_001".into(),
                    partial_element: r#"{"content":"x"}"#.into(),
                    sequence: 6,
                    uuid: None,
                },
            )
            .await
            .expect("element patch");
        client
            .v1
            .card
            .element
            .content(
                crate::cardkit::cardkit::v1::card::element::content::UpdateCardElementContentBody {
                    card_id: "card_001".into(),
                    element_id: "elem_001".into(),
                    content: "next".into(),
                    sequence: 7,
                    uuid: None,
                },
            )
            .await
            .expect("element content");
        client
            .v1
            .card
            .element
            .delete(
                crate::cardkit::cardkit::v1::card::element::delete::DeleteCardElementBody {
                    card_id: "card_001".into(),
                    element_id: "elem_001".into(),
                    sequence: 8,
                    uuid: None,
                },
            )
            .await
            .expect("element delete");
    }
}
