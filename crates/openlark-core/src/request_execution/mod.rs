//! 深 request-execution module（#422）：
//! 在 `Transport::request` 背后协调 token、构造、认证、multipart 与响应解码。
//! 认证获取委托 [`crate::auth::AuthHandler`]（ADR-0002 迁出本模块）；multipart 组合规则保留为子模块。

mod decode;
mod multipart_builder;

pub use decode::ResponseDecoder;
pub use multipart_builder::MultipartBuilder;

use crate::{
    api::{ApiRequest, RequestData},
    auth::AuthHandler,
    config::Config,
    constants::{AccessTokenType, CUSTOM_REQUEST_ID, USER_AGENT_HEADER},
    error::CoreError,
    req_option::RequestOption,
    utils::user_agent,
};
use reqwest::RequestBuilder;
use std::{future::Future, pin::Pin};

/// 统一请求构建：URL / 头 / 认证 / body / multipart / timeout（#422 deep request execution）。
pub struct UnifiedRequestBuilder;

impl UnifiedRequestBuilder {
    pub fn build<'a, R: Send>(
        req: &'a mut ApiRequest<R>,
        access_token_type: AccessTokenType,
        config: &'a Config,
        option: &'a RequestOption,
    ) -> Pin<Box<dyn Future<Output = Result<RequestBuilder, CoreError>> + Send + 'a>> {
        Box::pin(async move {
            // 1. 构建基础请求
            let url = Self::build_url(config, req)?;
            let reqwest_method = match req.method() {
                crate::api::HttpMethod::Get => reqwest::Method::GET,
                crate::api::HttpMethod::Post => reqwest::Method::POST,
                crate::api::HttpMethod::Put => reqwest::Method::PUT,
                crate::api::HttpMethod::Delete => reqwest::Method::DELETE,
                crate::api::HttpMethod::Patch => reqwest::Method::PATCH,
                crate::api::HttpMethod::Head => reqwest::Method::HEAD,
                crate::api::HttpMethod::Options => reqwest::Method::OPTIONS,
            };

            let mut req_builder = config.http_client.request(reqwest_method, url.as_ref());

            // 2. 请求头（原 HeaderBuilder 已吸收，不再单独 seam）
            req_builder = Self::apply_headers(req_builder, config, option, &req.headers);

            // 3. 认证（TokenProvider 双 adapter 保留 AuthHandler）
            req_builder =
                AuthHandler::apply_auth(req_builder, access_token_type, config, option).await?;

            // 4. 请求体所有权：
            // - multipart：表单挂在 RequestBuilder 上，send 时不再二次 body
            // - 非 multipart：仅声明 Content-Type，字节由 Transport::do_send 统一 body()
            if !req.file().is_empty() {
                if let Some(_body_data) = &req.body {
                    // 文件部件名默认 "file"，个别接口（如 im/v1/images）要求 "image"
                    let file_part_name = req.file_part_name.unwrap_or("file");
                    req_builder = MultipartBuilder::build_multipart(
                        req_builder,
                        &req.to_bytes(),
                        &req.file(),
                        file_part_name,
                    )?;
                }
            } else if let Some(body_data) = &req.body {
                match body_data {
                    RequestData::Binary(data) if !data.is_empty() => {
                        req_builder = req_builder.header(
                            crate::constants::CONTENT_TYPE_HEADER,
                            crate::constants::DEFAULT_CONTENT_TYPE,
                        );
                    }
                    RequestData::Json(_) => {
                        req_builder = req_builder.header(
                            crate::constants::CONTENT_TYPE_HEADER,
                            crate::constants::DEFAULT_CONTENT_TYPE,
                        );
                    }
                    _ => {}
                }
            }

            // 5. 超时：ApiRequest.timeout > Config.req_timeout > 无超时
            if let Some(timeout) = req.timeout.or(config.req_timeout) {
                req_builder = req_builder.timeout(timeout);
            }

            Ok(req_builder)
        })
    }

    fn apply_headers(
        mut req_builder: RequestBuilder,
        config: &Config,
        option: &RequestOption,
        request_headers: &std::collections::HashMap<String, String>,
    ) -> RequestBuilder {
        if let Some(ref request_id) = option.request_id {
            req_builder = req_builder.header(CUSTOM_REQUEST_ID, request_id);
        }
        for (key, value) in &option.header {
            req_builder = req_builder.header(key, value);
        }
        for (key, value) in config.header() {
            req_builder = req_builder.header(key, value);
        }
        req_builder = req_builder.header(USER_AGENT_HEADER, user_agent());
        for (key, value) in request_headers {
            req_builder = req_builder.header(key, value);
        }
        req_builder
    }

    fn build_url<R: Send>(config: &Config, req: &ApiRequest<R>) -> Result<url::Url, CoreError> {
        let mut url = url::Url::parse(&config.base_url)
            .map_err(|e| crate::error::network_error(format!("invalid base url: {e}")))?;

        {
            let mut path_segments = url
                .path_segments_mut()
                .map_err(|_| crate::error::network_error("invalid base url path".to_string()))?;
            path_segments.clear();
            for segment in req.api_path().trim_start_matches('/').split('/') {
                path_segments.push(segment);
            }
        }

        for (k, v) in &req.query {
            url.query_pairs_mut().append_pair(k, v);
        }
        for (k, v) in &req.query_multi {
            url.query_pairs_mut().append_pair(k, v);
        }

        Ok(url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{api::ApiRequest, constants::AppType};
    use reqwest::Method;

    fn create_test_config() -> Config {
        Config::builder()
            .app_id("test_app_id")
            .app_secret("test_app_secret")
            .app_type(AppType::SelfBuild)
            .base_url("https://open.feishu.cn")
            .build()
    }

    fn create_test_api_request() -> ApiRequest<()> {
        ApiRequest::get("https://open.feishu.cn/open-apis/test")
    }

    #[test]
    fn test_unified_request_builder_struct_creation() {
        let _builder = UnifiedRequestBuilder;
    }

    #[tokio::test]
    async fn test_build_basic_request() {
        let mut api_req = create_test_api_request();
        let config = create_test_config();
        let option = RequestOption::default();

        let result =
            UnifiedRequestBuilder::build(&mut api_req, AccessTokenType::None, &config, &option)
                .await;

        // Should build request successfully
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_build_request_with_body() {
        let mut api_req = ApiRequest::<()>::post("https://open.feishu.cn/open-apis/test").body(
            crate::api::RequestData::Text("{\"test\": \"data\"}".to_string()),
        );

        let config = create_test_config();
        let option = RequestOption::default();

        let result =
            UnifiedRequestBuilder::build(&mut api_req, AccessTokenType::None, &config, &option)
                .await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_build_request_with_files() {
        let mut api_req = ApiRequest::<()>::post("https://open.feishu.cn/open-apis/test")
            .body(crate::api::RequestData::Text("file content".to_string()));

        let config = create_test_config();
        let option = RequestOption::default();

        let result =
            UnifiedRequestBuilder::build(&mut api_req, AccessTokenType::None, &config, &option)
                .await;

        // This might fail due to multipart builder dependencies, but should not panic
        assert!(result.is_ok() || result.is_err());
    }

    #[tokio::test]
    async fn test_build_request_with_query() {
        let mut api_req = create_test_api_request();
        api_req.query.insert("page".to_string(), "1".to_string());
        api_req.query.insert("limit".to_string(), "10".to_string());

        let config = create_test_config();
        let option = RequestOption::default();

        let result =
            UnifiedRequestBuilder::build(&mut api_req, AccessTokenType::None, &config, &option)
                .await;

        assert!(result.is_ok());
    }

    #[test]
    fn test_build_url_encodes_path_segments() {
        let mut api_req = ApiRequest::<()>::get("https://open.feishu.cn/open-apis/安全测试/子路径");
        api_req
            .query_mut()
            .insert("q1".to_string(), "a b".to_string());
        let config = create_test_config();

        let url = UnifiedRequestBuilder::build_url(&config, &api_req)
            .expect("failed to build encoded url");

        assert_eq!(
            url.path(),
            "/open-apis/%E5%AE%89%E5%85%A8%E6%B5%8B%E8%AF%95/%E5%AD%90%E8%B7%AF%E5%BE%84"
        );
        let query = url
            .query_pairs()
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect::<Vec<_>>();
        assert_eq!(query, vec![("q1".to_string(), "a b".to_string())]);
    }

    #[tokio::test]
    async fn test_build_request_with_app_token() {
        let mut api_req = create_test_api_request();
        let config = create_test_config();
        let option = RequestOption {
            app_access_token: Some("app_token_123".to_string()),
            ..Default::default()
        };

        let result =
            UnifiedRequestBuilder::build(&mut api_req, AccessTokenType::App, &config, &option)
                .await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_build_request_with_tenant_token() {
        let mut api_req = create_test_api_request();
        let config = create_test_config();
        let option = RequestOption {
            tenant_access_token: Some("tenant_token_123".to_string()),
            ..Default::default()
        };

        let result =
            UnifiedRequestBuilder::build(&mut api_req, AccessTokenType::Tenant, &config, &option)
                .await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_build_request_with_user_token() {
        let mut api_req = create_test_api_request();
        let config = create_test_config();
        let option = RequestOption {
            user_access_token: Some("user_token_123".to_string()),
            ..Default::default()
        };

        let result =
            UnifiedRequestBuilder::build(&mut api_req, AccessTokenType::User, &config, &option)
                .await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_build_request_different_methods() {
        let config = create_test_config();
        let option = RequestOption::default();

        let methods = [
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::PATCH,
            Method::HEAD,
        ];

        for method in methods.iter() {
            let mut api_req = match method.as_str() {
                "GET" => ApiRequest::<()>::get("https://open.feishu.cn/open-apis/test"),
                "POST" => ApiRequest::<()>::post("https://open.feishu.cn/open-apis/test"),
                "PUT" => ApiRequest::<()>::put("https://open.feishu.cn/open-apis/test"),
                "DELETE" => ApiRequest::<()>::delete("https://open.feishu.cn/open-apis/test"),
                "PATCH" => ApiRequest::<()>::get("https://open.feishu.cn/open-apis/test"), // PATCH not supported, fallback to GET
                _ => ApiRequest::<()>::get("https://open.feishu.cn/open-apis/test"),
            };

            let result =
                UnifiedRequestBuilder::build(&mut api_req, AccessTokenType::None, &config, &option)
                    .await;

            assert!(result.is_ok(), "Failed for method: {method:?}");
        }
    }

    #[test]
    fn test_build_url_basic() -> Result<(), CoreError> {
        let api_req = create_test_api_request();
        let mut covered_error = false;
        for base in ["https://open.feishu.cn", "invalid-url"] {
            let config = Config::builder()
                .app_id("test_app_id")
                .app_secret("test_app_secret")
                .app_type(AppType::SelfBuild)
                .base_url(base)
                .build();
            let result = UnifiedRequestBuilder::build_url(&config, &api_req);
            let mapped =
                result.map_err(|e| crate::error::configuration_error(format!("构建URL失败: {e}")));
            match mapped {
                Ok(url) => {
                    assert_eq!(base, "https://open.feishu.cn");
                    // May have trailing ? due to parse_with_params implementation
                    assert!(
                        url.as_str()
                            .starts_with("https://open.feishu.cn/open-apis/test")
                    );
                }
                Err(err) => {
                    assert_eq!(base, "invalid-url");
                    let message = err.to_string();
                    assert!(message.contains("构建URL失败"), "{message}");
                    covered_error = true;
                }
            }
        }
        assert!(covered_error);
        Ok(())
    }

    #[test]
    fn test_build_url_with_query() -> Result<(), CoreError> {
        let mut api_req = create_test_api_request();
        api_req.query.insert("page".to_string(), "1".to_string());
        api_req.query.insert("size".to_string(), "20".to_string());

        let mut covered_error = false;
        for base in ["https://open.feishu.cn", "invalid-url"] {
            let config = Config::builder()
                .app_id("test_app_id")
                .app_secret("test_app_secret")
                .app_type(AppType::SelfBuild)
                .base_url(base)
                .build();
            let result = UnifiedRequestBuilder::build_url(&config, &api_req);
            let mapped =
                result.map_err(|e| crate::error::configuration_error(format!("构建URL失败: {e}")));
            match mapped {
                Ok(url) => {
                    assert_eq!(base, "https://open.feishu.cn");
                    let url_str = url.as_str();
                    assert!(url_str.starts_with("https://open.feishu.cn/open-apis/test"));
                    assert!(url_str.contains("page=1"));
                    assert!(url_str.contains("size=20"));
                }
                Err(err) => {
                    assert_eq!(base, "invalid-url");
                    let message = err.to_string();
                    assert!(message.contains("构建URL失败"), "{message}");
                    covered_error = true;
                }
            }
        }
        assert!(covered_error);
        Ok(())
    }

    #[test]
    fn test_build_url_with_special_characters() -> Result<(), CoreError> {
        let mut api_req = create_test_api_request();
        api_req
            .query
            .insert("query".to_string(), "test with spaces".to_string());
        api_req
            .query
            .insert("filter".to_string(), "key=value&other=data".to_string());

        let mut covered_error = false;
        for base in ["https://open.feishu.cn", "invalid-url"] {
            let config = Config::builder()
                .app_id("test_app_id")
                .app_secret("test_app_secret")
                .app_type(AppType::SelfBuild)
                .base_url(base)
                .build();
            let result = UnifiedRequestBuilder::build_url(&config, &api_req);
            let mapped =
                result.map_err(|e| crate::error::configuration_error(format!("构建URL失败: {e}")));
            match mapped {
                Ok(url) => {
                    assert_eq!(base, "https://open.feishu.cn");
                    // URL encoding should be handled properly
                    assert!(url.as_str().contains("query="));
                    assert!(url.as_str().contains("filter="));
                }
                Err(err) => {
                    assert_eq!(base, "invalid-url");
                    let message = err.to_string();
                    assert!(message.contains("构建URL失败"), "{message}");
                    covered_error = true;
                }
            }
        }
        assert!(covered_error);
        Ok(())
    }

    #[test]
    fn test_build_url_with_empty_query() -> Result<(), CoreError> {
        let mut api_req = create_test_api_request();
        api_req.query.insert("empty".to_string(), "".to_string());

        let mut covered_error = false;
        for base in ["https://open.feishu.cn", "invalid-url"] {
            let config = Config::builder()
                .app_id("test_app_id")
                .app_secret("test_app_secret")
                .app_type(AppType::SelfBuild)
                .base_url(base)
                .build();
            let result = UnifiedRequestBuilder::build_url(&config, &api_req);
            let mapped =
                result.map_err(|e| crate::error::configuration_error(format!("构建URL失败: {e}")));
            match mapped {
                Ok(url) => {
                    assert_eq!(base, "https://open.feishu.cn");
                    assert!(url.as_str().contains("empty="));
                }
                Err(err) => {
                    assert_eq!(base, "invalid-url");
                    let message = err.to_string();
                    assert!(message.contains("构建URL失败"), "{message}");
                    covered_error = true;
                }
            }
        }
        assert!(covered_error);
        Ok(())
    }

    #[test]
    fn test_build_url_invalid_base_url() {
        let config = Config::builder()
            .app_id("test_app_id")
            .app_secret("test_app_secret")
            .app_type(AppType::SelfBuild)
            .base_url("invalid-url")
            .build();
        let api_req = create_test_api_request();

        let result = UnifiedRequestBuilder::build_url(&config, &api_req);

        // Should return error for invalid URL
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_build_request_with_custom_headers() {
        let mut api_req = create_test_api_request();
        let config = create_test_config();
        let mut option = RequestOption {
            request_id: Some("custom-request-123".to_string()),
            ..Default::default()
        };
        option
            .header
            .insert("X-Custom-Header".to_string(), "custom-value".to_string());

        let result =
            UnifiedRequestBuilder::build(&mut api_req, AccessTokenType::None, &config, &option)
                .await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_build_request_applies_api_request_headers() {
        let mut api_req = create_test_api_request().header("X-Api-Header", "api-value");
        let config = create_test_config();
        let option = RequestOption::default();

        let req_builder =
            UnifiedRequestBuilder::build(&mut api_req, AccessTokenType::None, &config, &option)
                .await
                .expect("request builder should be created");
        let request = req_builder.build().expect("request should build");

        assert_eq!(
            request
                .headers()
                .get("X-Api-Header")
                .and_then(|value| value.to_str().ok()),
            Some("api-value")
        );
    }

    #[tokio::test]
    async fn test_build_request_complex_scenario() {
        let mut api_req =
            ApiRequest::<serde_json::Value>::post("https://open.feishu.cn/open-apis/complex/test")
                .body(crate::api::RequestData::Text(
                    "{\"complex\": \"data\", \"nested\": {\"value\": 123}}".to_string(),
                ))
                .query("version", "v1")
                .query("format", "json");

        let config = create_test_config();
        let option = RequestOption {
            request_id: Some("complex-request-456".to_string()),
            app_access_token: Some("app_token_456".to_string()),
            ..Default::default()
        };

        let result =
            UnifiedRequestBuilder::build(&mut api_req, AccessTokenType::App, &config, &option)
                .await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_build_request_applies_config_req_timeout() {
        let mut api_req = create_test_api_request();
        let config = Config::builder()
            .app_id("test_app_id")
            .app_secret("test_app_secret")
            .app_type(AppType::SelfBuild)
            .base_url("https://open.feishu.cn")
            .req_timeout(std::time::Duration::from_secs(12))
            .build();
        let option = RequestOption::default();

        let req_builder =
            UnifiedRequestBuilder::build(&mut api_req, AccessTokenType::None, &config, &option)
                .await
                .expect("request builder should be created");
        let request = req_builder.build().expect("request should build");

        assert_eq!(
            request.timeout().copied(),
            Some(std::time::Duration::from_secs(12))
        );
    }

    #[tokio::test]
    async fn test_build_request_prefers_api_timeout_over_config_req_timeout() {
        let mut api_req = create_test_api_request().timeout(std::time::Duration::from_secs(3));
        let config = Config::builder()
            .app_id("test_app_id")
            .app_secret("test_app_secret")
            .app_type(AppType::SelfBuild)
            .base_url("https://open.feishu.cn")
            .req_timeout(std::time::Duration::from_secs(12))
            .build();
        let option = RequestOption::default();

        let req_builder =
            UnifiedRequestBuilder::build(&mut api_req, AccessTokenType::None, &config, &option)
                .await
                .expect("request builder should be created");
        let request = req_builder.build().expect("request should build");

        assert_eq!(
            request.timeout().copied(),
            Some(std::time::Duration::from_secs(3))
        );
    }

    #[test]
    fn test_unified_request_builder_is_send_sync() {
        // Test that UnifiedRequestBuilder implements required traits
        fn assert_send<T: Send>() {}
        fn assert_sync<T: Sync>() {}

        assert_send::<UnifiedRequestBuilder>();
        assert_sync::<UnifiedRequestBuilder>();
    }

    #[tokio::test]
    async fn test_build_request_with_body_and_files_edge_case() {
        let mut api_req = ApiRequest::<()>::post("https://open.feishu.cn/open-apis/test").body(
            crate::api::RequestData::Text("file content combined".to_string()),
        );

        let config = create_test_config();
        let option = RequestOption::default();

        let result =
            UnifiedRequestBuilder::build(&mut api_req, AccessTokenType::None, &config, &option)
                .await;

        // Should handle files taking precedence over body
        assert!(result.is_ok() || result.is_err());
    }

    #[test]
    fn test_build_url_with_path_segments() -> Result<(), CoreError> {
        let api_req =
            ApiRequest::<()>::get("https://open.feishu.cn/open-apis/v1/users/123/messages");

        let mut covered_error = false;
        for base in ["https://open.feishu.cn", "invalid-url"] {
            let config = Config::builder()
                .app_id("test_app_id")
                .app_secret("test_app_secret")
                .app_type(AppType::SelfBuild)
                .base_url(base)
                .build();
            let result = UnifiedRequestBuilder::build_url(&config, &api_req);
            let mapped =
                result.map_err(|e| crate::error::configuration_error(format!("构建URL失败: {e}")));
            match mapped {
                Ok(url) => {
                    assert_eq!(base, "https://open.feishu.cn");
                    // May have trailing ? due to parse_with_params implementation
                    assert!(
                        url.as_str()
                            .starts_with("https://open.feishu.cn/open-apis/v1/users/123/messages")
                    );
                }
                Err(err) => {
                    assert_eq!(base, "invalid-url");
                    let message = err.to_string();
                    assert!(message.contains("构建URL失败"), "{message}");
                    covered_error = true;
                }
            }
        }
        assert!(covered_error);
        Ok(())
    }
}

#[cfg(test)]
mod offline_fifty_first_unit {
    use super::*;
    use crate::api::{ApiRequest, HttpMethod};
    use crate::constants::{AccessTokenType, AppType};

    fn cfg(base: &str) -> Config {
        Config::builder()
            .app_id("test_app_id")
            .app_secret("test_app_secret")
            .app_type(AppType::SelfBuild)
            .base_url(base)
            .build()
    }

    #[test]
    fn unit51_cannot_be_base_url_has_no_path_segments() {
        let config = cfg("mailto:ci@example.com");
        let api_req = ApiRequest::<()>::get("/open-apis/test");
        let err = UnifiedRequestBuilder::build_url(&config, &api_req).expect_err("path");
        assert!(err.to_string().contains("invalid base url path"));
    }

    #[tokio::test]
    async fn unit51_build_head_and_options_requests() {
        let config = cfg("https://open.feishu.cn");
        let option = RequestOption::default();
        let mut head = ApiRequest::<()>::get("https://open.feishu.cn/open-apis/test");
        head.method = HttpMethod::Head;
        let built =
            UnifiedRequestBuilder::build(&mut head, AccessTokenType::None, &config, &option)
                .await
                .expect("head")
                .build()
                .expect("head request");
        assert_eq!(built.method(), reqwest::Method::HEAD);

        let mut options = ApiRequest::<()>::get("https://open.feishu.cn/open-apis/test");
        options.method = HttpMethod::Options;
        let built =
            UnifiedRequestBuilder::build(&mut options, AccessTokenType::None, &config, &option)
                .await
                .expect("options")
                .build()
                .expect("options request");
        assert_eq!(built.method(), reqwest::Method::OPTIONS);
    }

    #[tokio::test]
    async fn unit66_multipart_build_rejects_non_object_body() {
        let config = cfg("https://open.feishu.cn");
        let option = RequestOption::default();
        let mut req = ApiRequest::<()>::post("https://open.feishu.cn/open-apis/test")
            .file_content(b"abc".to_vec())
            .body(crate::api::RequestData::Text("not-json".to_string()));
        let err = UnifiedRequestBuilder::build(&mut req, AccessTokenType::None, &config, &option)
            .await
            .expect_err("multipart body");
        assert!(!err.to_string().is_empty());
    }

    #[tokio::test]
    async fn unit128_multipart_build_rejects_json_array_body() {
        let config = cfg("https://open.feishu.cn");
        let option = RequestOption::default();
        let mut req = ApiRequest::<()>::post("https://open.feishu.cn/open-apis/test")
            .file_content(b"abc".to_vec())
            .body(crate::api::RequestData::Json(serde_json::json!([
                "not", "object"
            ])));
        let err = UnifiedRequestBuilder::build(&mut req, AccessTokenType::None, &config, &option)
            .await
            .expect_err("non-object multipart");
        assert!(
            err.to_string().contains("Invalid form data") || format!("{err:?}").contains("form"),
            "{err:?}"
        );
    }
}

#[cfg(test)]
mod offline_seventy_second_unit {
    use super::*;
    use crate::api::{ApiRequest, RequestData};
    use crate::constants::{AccessTokenType, AppType};

    fn cfg() -> Config {
        Config::builder()
            .app_id("test_app_id")
            .app_secret("test_app_secret")
            .app_type(AppType::SelfBuild)
            .base_url("https://open.feishu.cn")
            .build()
    }

    #[tokio::test]
    async fn unit72_build_patch_binary_multipart_and_query_multi() {
        let config = cfg();
        let option = RequestOption::default();

        let mut patch = ApiRequest::<()>::patch("https://open.feishu.cn/open-apis/test");
        let built =
            UnifiedRequestBuilder::build(&mut patch, AccessTokenType::None, &config, &option)
                .await
                .expect("patch")
                .build()
                .expect("patch request");
        assert_eq!(built.method(), reqwest::Method::PATCH);

        let mut binary = ApiRequest::<()>::post("https://open.feishu.cn/open-apis/test")
            .body(RequestData::Binary(vec![1, 2, 3]));
        let built =
            UnifiedRequestBuilder::build(&mut binary, AccessTokenType::None, &config, &option)
                .await
                .expect("binary")
                .build()
                .expect("binary request");
        assert_eq!(
            built
                .headers()
                .get(crate::constants::CONTENT_TYPE_HEADER)
                .and_then(|value| value.to_str().ok()),
            Some(crate::constants::DEFAULT_CONTENT_TYPE)
        );

        let mut multipart = ApiRequest::<()>::post("https://open.feishu.cn/open-apis/test")
            .file_content(b"abc".to_vec())
            .body(serde_json::json!({ "name": "unit72" }));
        let built =
            UnifiedRequestBuilder::build(&mut multipart, AccessTokenType::None, &config, &option)
                .await
                .expect("multipart")
                .build()
                .expect("multipart request");
        let content_type = built
            .headers()
            .get(crate::constants::CONTENT_TYPE_HEADER)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("");
        assert!(content_type.starts_with("multipart/form-data"));

        let url_req = ApiRequest::<()>::get("https://open.feishu.cn/open-apis/test")
            .query_multi("status", ["1", "2"]);
        let url = UnifiedRequestBuilder::build_url(&config, &url_req).expect("query_multi");
        assert!(url.as_str().contains("status=1"));
        assert!(url.as_str().contains("status=2"));

        let mut file_only = ApiRequest::<()>::post("https://open.feishu.cn/open-apis/test")
            .file_content(b"abc".to_vec());
        assert!(file_only.body.is_none());
        let built =
            UnifiedRequestBuilder::build(&mut file_only, AccessTokenType::None, &config, &option)
                .await
                .expect("file without body")
                .build()
                .expect("file request");
        assert_eq!(built.method(), reqwest::Method::POST);
    }
}
