//! 获取白板主题（v1）
//! docPath:

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    validate_required,
};
use serde::Deserialize;
use std::sync::Arc;

#[derive(Debug, Clone, Deserialize)]
/// 白板主题信息。
pub struct WhiteboardTheme {
    /// 主题 ID。
    pub theme_id: String,
    /// 主题名称。
    pub name: String,
    /// 背景颜色。
    pub background_color: String,
    #[serde(default)]
    /// 主题配置。
    pub theme_config: serde_json::Value,
    /// 创建时间。
    pub create_time: i64,
    #[serde(default)]
    /// 更新时间。
    pub update_time: i64,
}

#[derive(Debug, Clone, Deserialize)]
/// 获取白板主题响应。
pub struct GetWhiteboardThemeResponseV1 {
    /// 主题详情。
    pub theme: WhiteboardTheme,
}

#[derive(Debug, Clone)]
/// 获取白板主题请求构建器。
pub struct GetWhiteboardThemeRequestV1 {
    config: Arc<Config>,
    board_id: String,
}

impl GetWhiteboardThemeRequestV1 {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>, board_id: impl Into<String>) -> Self {
        Self {
            config,
            board_id: board_id.into(),
        }
    }

    /// 使用默认请求选项执行请求。
    pub async fn execute(self) -> SDKResult<GetWhiteboardThemeResponseV1> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<GetWhiteboardThemeResponseV1> {
        validate_required!(self.board_id.trim(), "白板 ID 不能为空");

        let api_endpoint = crate::common::api_endpoints::BoardApiV1::WhiteboardTheme(self.board_id);
        let request = ApiRequest::<GetWhiteboardThemeResponseV1>::get(api_endpoint.to_url());

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "响应数据为空",
        )
        .await
    }
}

impl ApiResponseTrait for GetWhiteboardThemeResponseV1 {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {

    #[test]
    fn test_whiteboard_theme_v1_url() {
        let endpoint =
            crate::common::api_endpoints::BoardApiV1::WhiteboardTheme("test_board_id".to_string());
        assert_eq!(
            endpoint.to_url(),
            "/open-apis/board/v1/whiteboards/test_board_id/theme"
        );
    }
}

#[cfg(test)]
mod offline_twenty_fifth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_whiteboard_theme_get() {
        let config = Arc::new(Config::builder().app_id("ci").app_secret("ci").build());
        assert!(
            GetWhiteboardThemeRequestV1::new(config, "  ")
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/board/v1/whiteboards/b1/theme"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": {
                    "theme": {
                        "theme_id": "t1",
                        "name": "theme",
                        "background_color": "#fff",
                        "create_time": 1
                    }
                }
            })))
            .mount(&server)
            .await;
        let config = Arc::new(
            Config::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .base_url(server.uri())
                .enable_token_cache(false)
                .build(),
        );
        GetWhiteboardThemeRequestV1::new(config.clone(), "b1")
            .execute()
            .await
            .expect("theme");
        GetWhiteboardThemeRequestV1::new(config, "b1")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("theme options");
        assert_eq!(
            GetWhiteboardThemeResponseV1::data_format(),
            ResponseFormat::Data
        );
    }
}
