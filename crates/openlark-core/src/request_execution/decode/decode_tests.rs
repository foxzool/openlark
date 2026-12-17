//! ResponseDecoder 单元测试（精简：重量级路径由 transport_request_contract 覆盖）。

use super::*;
use crate::api::ResponseFormat;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
struct SampleData {
    id: i32,
    name: String,
}

impl ApiResponseTrait for SampleData {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
struct EmptyOk;

impl ApiResponseTrait for EmptyOk {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }

    fn empty_success() -> Option<Self> {
        Some(Self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BinFile {
    name: String,
    body: Vec<u8>,
}

impl ApiResponseTrait for BinFile {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Binary
    }

    fn from_binary(file_name: String, body: Vec<u8>) -> Option<Self> {
        Some(Self {
            name: file_name,
            body,
        })
    }
}

impl<'de> Deserialize<'de> for BinFile {
    fn deserialize<D: serde::Deserializer<'de>>(_: D) -> Result<Self, D::Error> {
        Err(serde::de::Error::custom("binary only"))
    }
}

#[test]
fn resolve_missing_data_prefers_empty_success() {
    let got = resolve_missing_data_field::<EmptyOk>().expect("ok");
    assert_eq!(got, Some(EmptyOk));
}

#[test]
fn resolve_missing_data_errors_when_required() {
    let err = resolve_missing_data_field::<SampleData>().expect_err("err");
    assert!(err.contains("data"));
}

#[test]
fn resolve_missing_data_allows_unit_without_payload() {
    let got = resolve_missing_data_field::<()>().expect("ok");
    assert!(got.is_none());
}

#[tokio::test]
async fn data_format_parses_envelope() {
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "code": 0,
            "msg": "ok",
            "data": {"id": 1, "name": "n"}
        })))
        .mount(&server)
        .await;

    let resp = reqwest::Client::new()
        .get(server.uri())
        .send()
        .await
        .expect("send");
    let decoded = ResponseDecoder::handle_response::<SampleData>(resp, 1024 * 1024)
        .await
        .expect("decode");
    assert!(decoded.is_success());
    assert_eq!(
        decoded.data,
        Some(SampleData {
            id: 1,
            name: "n".into()
        })
    );
}

#[tokio::test]
async fn data_format_missing_required_is_err() {
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "code": 0,
            "msg": "ok"
        })))
        .mount(&server)
        .await;

    let resp = reqwest::Client::new()
        .get(server.uri())
        .send()
        .await
        .expect("send");
    let err = ResponseDecoder::handle_response::<SampleData>(resp, 1024 * 1024)
        .await
        .expect_err("missing data");
    assert!(err.to_string().contains("data") || format!("{err:?}").contains("data"));
}

#[tokio::test]
async fn data_format_empty_success_without_data_field() {
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "code": 0,
            "msg": "ok"
        })))
        .mount(&server)
        .await;

    let resp = reqwest::Client::new()
        .get(server.uri())
        .send()
        .await
        .expect("send");
    let decoded = ResponseDecoder::handle_response::<EmptyOk>(resp, 1024 * 1024)
        .await
        .expect("empty_success");
    assert_eq!(decoded.data, Some(EmptyOk));
}

#[tokio::test]
async fn binary_uses_from_binary_with_filename() {
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-disposition", "attachment; filename=\"a.bin\"")
                .set_body_bytes(b"xyz".as_slice()),
        )
        .mount(&server)
        .await;

    let resp = reqwest::Client::new()
        .get(server.uri())
        .send()
        .await
        .expect("send");
    let decoded = ResponseDecoder::handle_response::<BinFile>(resp, 1024 * 1024)
        .await
        .expect("binary");
    let data = decoded.data.expect("data");
    assert_eq!(data.name, "a.bin");
    assert_eq!(data.body, b"xyz");
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct FlattenOk {
    code: i32,
    msg: String,
    id: i32,
}

impl ApiResponseTrait for FlattenOk {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Flatten
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TextBody(String);

impl ApiResponseTrait for TextBody {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Text
    }

    fn from_text(text: String) -> Option<Self> {
        Some(Self(text))
    }
}

impl<'de> Deserialize<'de> for TextBody {
    fn deserialize<D: serde::Deserializer<'de>>(_: D) -> Result<Self, D::Error> {
        Err(serde::de::Error::custom("text only"))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CustomBody(Vec<u8>);

impl ApiResponseTrait for CustomBody {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Custom
    }

    fn from_custom(body: Vec<u8>, _content_type: Option<&str>) -> Option<Self> {
        Some(Self(body))
    }
}

impl<'de> Deserialize<'de> for CustomBody {
    fn deserialize<D: serde::Deserializer<'de>>(_: D) -> Result<Self, D::Error> {
        Err(serde::de::Error::custom("custom only"))
    }
}

async fn get_response(server: &wiremock::MockServer) -> reqwest::Response {
    reqwest::Client::new()
        .get(server.uri())
        .send()
        .await
        .expect("send")
}

#[test]
fn offline_decode_header_and_json_helpers() {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert("x-tt-logid", "  ".parse().unwrap());
    headers.insert("X-Request-Id", "req-1".parse().unwrap());
    assert_eq!(request_id_from_headers(&headers).as_deref(), Some("req-1"));
    let mut only_blank = reqwest::header::HeaderMap::new();
    only_blank.insert("x-tt-logid", " ".parse().unwrap());
    assert!(request_id_from_headers(&only_blank).is_none());
    let value = serde_json::json!({"log_id": " log-9 ", "error": {"code": 1, "message": "bad"}});
    assert_eq!(request_id_from_json(&value).as_deref(), Some("log-9"));
    assert!(error_info_from_json(&value).is_some());
    let raw = raw_from_envelope(
        &serde_json::json!({"code": 9, "msg": "no"}),
        None,
        -1,
        "fallback",
    );
    assert_eq!(raw.code, 9);
    assert!(raw.error.is_some());
    assert!(try_api_error_envelope(br#"{"code":0}"#, None).is_none());
    assert!(try_api_error_envelope(b"not-json", None).is_none());
    assert!(require_decoded_payload::<SampleData>(None, "missing").is_err());
    assert!(
        require_decoded_payload::<()>(None, "missing")
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn offline_decode_data_error_and_invalid_json() {
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("x-request-id", "hdr")
                .set_body_json(serde_json::json!({
                    "code": 999, "msg": "denied", "log_id": "body-id"
                })),
        )
        .mount(&server)
        .await;
    let decoded = ResponseDecoder::handle_response::<SampleData>(get_response(&server).await, 1024)
        .await
        .expect("business error envelope");
    assert!(!decoded.is_success());

    let bad = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_string("not-json"))
        .mount(&bad)
        .await;
    assert!(
        ResponseDecoder::handle_response::<SampleData>(get_response(&bad).await, 1024)
            .await
            .is_err()
    );

    let optional = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "code": 0, "msg": "ok", "data": {"id": "nope"}
        })))
        .mount(&optional)
        .await;
    let decoded = ResponseDecoder::handle_response::<()>(get_response(&optional).await, 1024)
        .await
        .expect("optional parse");
    assert!(decoded.data.is_none());
}

#[tokio::test]
async fn offline_decode_flatten_text_and_custom() {
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    let flat = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "code": 0, "msg": "ok", "id": 7, "request_id": "flat"
        })))
        .mount(&flat)
        .await;
    let decoded = ResponseDecoder::handle_response::<FlattenOk>(get_response(&flat).await, 1024)
        .await
        .expect("flatten");
    assert_eq!(decoded.data.expect("data").id, 7);

    let flat_err = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "code": 4, "msg": "no", "id": 1
        })))
        .mount(&flat_err)
        .await;
    let decoded =
        ResponseDecoder::handle_response::<FlattenOk>(get_response(&flat_err).await, 1024)
            .await
            .expect("flatten error");
    assert!(decoded.data.is_none());

    let flat_bad = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_string("{"))
        .mount(&flat_bad)
        .await;
    assert!(
        ResponseDecoder::handle_response::<FlattenOk>(get_response(&flat_bad).await, 1024)
            .await
            .is_err()
    );

    let text = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_string("hello"))
        .mount(&text)
        .await;
    let decoded = ResponseDecoder::handle_response::<TextBody>(get_response(&text).await, 1024)
        .await
        .expect("text");
    assert_eq!(decoded.data, Some(TextBody("hello".into())));

    let custom = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "application/octet-stream")
                .set_body_bytes(b"raw".as_slice()),
        )
        .mount(&custom)
        .await;
    let decoded = ResponseDecoder::handle_response::<CustomBody>(get_response(&custom).await, 1024)
        .await
        .expect("custom");
    assert_eq!(decoded.data, Some(CustomBody(b"raw".to_vec())));

    let http_err = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(503).set_body_string("down"))
        .mount(&http_err)
        .await;
    let decoded = ResponseDecoder::handle_response::<TextBody>(get_response(&http_err).await, 1024)
        .await
        .expect("http error");
    assert_eq!(decoded.raw_response.code, 503);

    let envelope = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(400).set_body_json(serde_json::json!({
            "code": 12, "msg": "bad request"
        })))
        .mount(&envelope)
        .await;
    let decoded = ResponseDecoder::handle_response::<TextBody>(get_response(&envelope).await, 1024)
        .await
        .expect("http envelope");
    assert_eq!(decoded.raw_response.code, 12);

    let utf8 = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(vec![0xff, 0xfe]))
        .mount(&utf8)
        .await;
    assert!(
        ResponseDecoder::handle_response::<TextBody>(get_response(&utf8).await, 1024)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn offline_eighteenth_unit_remaining_decode_branches() {
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    let missing_msg = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "code": 0, "data": {"id": 1, "name": "n"}
        })))
        .mount(&missing_msg)
        .await;
    let decoded =
        ResponseDecoder::handle_response::<SampleData>(get_response(&missing_msg).await, 1024)
            .await
            .expect("missing msg fallback");
    assert!(decoded.is_success());

    let bad_data = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "code": 0, "msg": "ok", "data": {"id": "nope"}
        })))
        .mount(&bad_data)
        .await;
    assert!(
        ResponseDecoder::handle_response::<SampleData>(get_response(&bad_data).await, 1024)
            .await
            .is_err()
    );

    let flat_shape = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([1, 2])))
        .mount(&flat_shape)
        .await;
    assert!(
        ResponseDecoder::handle_response::<FlattenOk>(get_response(&flat_shape).await, 1024)
            .await
            .is_err()
    );

    let flat_mismatch = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "code": 0, "msg": "ok", "id": "nope"
        })))
        .mount(&flat_mismatch)
        .await;
    assert!(
        ResponseDecoder::handle_response::<FlattenOk>(get_response(&flat_mismatch).await, 1024)
            .await
            .is_err()
    );

    #[derive(Debug)]
    struct MissingText;
    impl ApiResponseTrait for MissingText {
        fn data_format() -> ResponseFormat {
            ResponseFormat::Text
        }
    }
    impl<'de> Deserialize<'de> for MissingText {
        fn deserialize<D: serde::Deserializer<'de>>(_: D) -> Result<Self, D::Error> {
            Err(serde::de::Error::custom("text only"))
        }
    }
    let text = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_string("hello"))
        .mount(&text)
        .await;
    assert!(
        ResponseDecoder::handle_response::<MissingText>(get_response(&text).await, 1024)
            .await
            .is_err()
    );
    let missing = serde_json::from_str::<MissingText>("\"x\"").expect_err("text only");
    assert!(missing.to_string().contains("text only"));

    let big = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(b"0123456789".as_slice()))
        .mount(&big)
        .await;
    assert!(
        ResponseDecoder::handle_response::<BinFile>(get_response(&big).await, 4)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn offline_nineteenth_unit_remaining_decode_branches() {
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    #[derive(Debug, Deserialize)]
    struct OptionalFlatten {
        #[serde(rename = "code")]
        _code: i32,
        #[serde(rename = "msg")]
        _msg: String,
        #[serde(rename = "id")]
        _id: i32,
    }
    impl ApiResponseTrait for OptionalFlatten {
        fn data_format() -> ResponseFormat {
            ResponseFormat::Flatten
        }
        fn requires_payload() -> bool {
            false
        }
    }

    let optional = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "code": 0, "msg": "ok", "id": "nope"
        })))
        .mount(&optional)
        .await;
    let decoded =
        ResponseDecoder::handle_response::<OptionalFlatten>(get_response(&optional).await, 1024)
            .await
            .expect("optional flatten");
    assert!(decoded.data.is_none());
    assert_eq!(decoded.raw_response.code, 0);
    assert_eq!(decoded.raw_response.msg, "ok");

    let envelope = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "code": 12, "msg": "bad"
        })))
        .mount(&envelope)
        .await;
    let decoded = ResponseDecoder::handle_response::<BinFile>(get_response(&envelope).await, 1024)
        .await
        .expect("binary envelope");
    assert_eq!(decoded.raw_response.code, 12);
    assert!(decoded.data.is_none());

    let flatten_error = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "code": 7, "msg": "no", "error": { "code": 7, "message": "no" }
        })))
        .mount(&flatten_error)
        .await;
    let decoded =
        ResponseDecoder::handle_response::<FlattenOk>(get_response(&flatten_error).await, 1024)
            .await
            .expect("flatten error info");
    assert!(decoded.raw_response.error.is_some());
}

#[test]
fn unit67_raw_response_types_reject_json_deserialize() {
    let binary = serde_json::from_str::<BinFile>("\"x\"").expect_err("binary only");
    assert!(binary.to_string().contains("binary only"));
    let text = serde_json::from_str::<TextBody>("\"x\"").expect_err("text only");
    assert!(text.to_string().contains("text only"));
    let custom = serde_json::from_str::<CustomBody>("\"x\"").expect_err("custom only");
    assert!(custom.to_string().contains("custom only"));
}

#[test]
fn unit71_require_decoded_payload_keeps_unit_value() {
    let got = require_decoded_payload::<()>(Some(()), "missing").expect("some");
    assert_eq!(got, Some(()));
}

#[tokio::test]
async fn unit71_text_body_raw_format_covers_error_and_other_arms() {
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    let big = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(b"0123456789".as_slice()))
        .mount(&big)
        .await;
    assert!(
        ResponseDecoder::handle_raw_format::<TextBody>(
            get_response(&big).await,
            4,
            ResponseFormat::Text
        )
        .await
        .is_err()
    );

    let envelope = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "code": 12, "msg": "bad"
        })))
        .mount(&envelope)
        .await;
    let decoded = ResponseDecoder::handle_raw_format::<TextBody>(
        get_response(&envelope).await,
        1024,
        ResponseFormat::Text,
    )
    .await
    .expect("success envelope");
    assert_eq!(decoded.raw_response.code, 12);
    assert!(decoded.data.is_none());

    let text = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_string("hello"))
        .mount(&text)
        .await;
    assert!(
        ResponseDecoder::handle_raw_format::<TextBody>(
            get_response(&text).await,
            1024,
            ResponseFormat::Binary
        )
        .await
        .is_err()
    );
    assert!(
        ResponseDecoder::handle_raw_format::<TextBody>(
            get_response(&text).await,
            1024,
            ResponseFormat::Custom
        )
        .await
        .is_err()
    );
}

#[tokio::test]
async fn unit72_switchable_decode_covers_optional_and_dispatch_arms() {
    use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    static REQUIRE_DATA: AtomicBool = AtomicBool::new(true);
    static EMPTY_DATA: AtomicBool = AtomicBool::new(false);
    static FORMAT: AtomicU8 = AtomicU8::new(0);

    #[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
    struct Unit72Data {
        id: i32,
        name: String,
    }
    impl ApiResponseTrait for Unit72Data {
        fn data_format() -> ResponseFormat {
            ResponseFormat::Data
        }
        fn requires_payload() -> bool {
            REQUIRE_DATA.load(Ordering::SeqCst)
        }
        fn empty_success() -> Option<Self> {
            if EMPTY_DATA.load(Ordering::SeqCst) {
                Some(Self {
                    id: 0,
                    name: String::new(),
                })
            } else {
                None
            }
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
    struct Unit72Flatten {
        code: i32,
        msg: String,
        id: i32,
    }
    impl ApiResponseTrait for Unit72Flatten {
        fn data_format() -> ResponseFormat {
            ResponseFormat::Flatten
        }
        fn requires_payload() -> bool {
            REQUIRE_DATA.load(Ordering::SeqCst)
        }
    }

    #[derive(Debug)]
    struct Unit72Format;
    impl ApiResponseTrait for Unit72Format {
        fn data_format() -> ResponseFormat {
            match FORMAT.load(Ordering::SeqCst) {
                1 => ResponseFormat::Flatten,
                2 => ResponseFormat::Text,
                _ => ResponseFormat::Data,
            }
        }
        fn from_text(text: String) -> Option<Self> {
            let _ = text;
            Some(Self)
        }
    }
    impl<'de> Deserialize<'de> for Unit72Format {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            let _ = serde_json::Value::deserialize(deserializer)?;
            Ok(Self)
        }
    }

    async fn decode_data(body: serde_json::Value) -> SDKResult<crate::api::Response<Unit72Data>> {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200).set_body_json(body))
            .mount(&server)
            .await;
        ResponseDecoder::handle_response::<Unit72Data>(get_response(&server).await, 1024).await
    }

    REQUIRE_DATA.store(true, Ordering::SeqCst);
    EMPTY_DATA.store(false, Ordering::SeqCst);
    let parsed = decode_data(serde_json::json!({
        "code": 0, "msg": "ok", "data": {"id": 1, "name": "n"}
    }))
    .await
    .expect("data");
    assert_eq!(
        parsed.data,
        Some(Unit72Data {
            id: 1,
            name: "n".into()
        })
    );
    assert!(
        decode_data(serde_json::json!({
            "code": 0, "msg": "ok", "data": {"id": "nope", "name": "n"}
        }))
        .await
        .is_err()
    );
    assert!(
        decode_data(serde_json::json!({"code": 0, "msg": "ok"}))
            .await
            .is_err()
    );

    EMPTY_DATA.store(true, Ordering::SeqCst);
    let empty = decode_data(serde_json::json!({"code": 0, "msg": "ok"}))
        .await
        .expect("empty success");
    assert_eq!(
        empty.data,
        Some(Unit72Data {
            id: 0,
            name: String::new()
        })
    );

    REQUIRE_DATA.store(false, Ordering::SeqCst);
    EMPTY_DATA.store(false, Ordering::SeqCst);
    let optional_missing = decode_data(serde_json::json!({"code": 0, "msg": "ok"}))
        .await
        .expect("optional missing");
    assert!(optional_missing.data.is_none());
    let optional_bad = decode_data(serde_json::json!({
        "code": 0, "msg": "ok", "data": {"id": "nope", "name": "n"}
    }))
    .await
    .expect("optional parse");
    assert!(optional_bad.data.is_none());

    async fn decode_flatten(
        body: serde_json::Value,
    ) -> SDKResult<crate::api::Response<Unit72Flatten>> {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200).set_body_json(body))
            .mount(&server)
            .await;
        ResponseDecoder::handle_response::<Unit72Flatten>(get_response(&server).await, 1024).await
    }

    REQUIRE_DATA.store(true, Ordering::SeqCst);
    let flat = decode_flatten(serde_json::json!({"code": 0, "msg": "ok", "id": 3}))
        .await
        .expect("flatten");
    assert_eq!(flat.data.as_ref().map(|value| value.id), Some(3));
    assert!(
        decode_flatten(serde_json::json!({"code": 0, "msg": "ok", "id": "nope"}))
            .await
            .is_err()
    );
    REQUIRE_DATA.store(false, Ordering::SeqCst);
    let flat_optional = decode_flatten(serde_json::json!({"code": 0, "msg": "ok", "id": "nope"}))
        .await
        .expect("optional flatten");
    assert!(flat_optional.data.is_none());

    FORMAT.store(0, Ordering::SeqCst);
    let data_server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "code": 0, "msg": "ok", "data": {"id": 1}
        })))
        .mount(&data_server)
        .await;
    let data_dispatch =
        ResponseDecoder::handle_response::<Unit72Format>(get_response(&data_server).await, 1024)
            .await
            .expect("dispatch data");
    assert!(data_dispatch.data.is_some());

    FORMAT.store(1, Ordering::SeqCst);
    let flat_server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "code": 0, "msg": "ok"
        })))
        .mount(&flat_server)
        .await;
    let flat_dispatch =
        ResponseDecoder::handle_response::<Unit72Format>(get_response(&flat_server).await, 1024)
            .await
            .expect("dispatch flatten");
    assert!(flat_dispatch.data.is_some());

    FORMAT.store(2, Ordering::SeqCst);
    let text_server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_string("hello"))
        .mount(&text_server)
        .await;
    let text_dispatch =
        ResponseDecoder::handle_response::<Unit72Format>(get_response(&text_server).await, 1024)
            .await
            .expect("dispatch text");
    assert!(text_dispatch.data.is_some());

    async fn raw_response(body: &str) -> reqwest::Response {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200).set_body_string(body.to_string()))
            .mount(&server)
            .await;
        get_response(&server).await
    }

    let bad_json =
        ResponseDecoder::handle_response::<Unit72Data>(raw_response("not-json").await, 1024)
            .await
            .expect_err("invalid data json");
    assert!(
        bad_json
            .to_string()
            .contains("Failed to parse response JSON"),
        "{bad_json}"
    );
    let business = ResponseDecoder::handle_response::<Unit72Data>(
        raw_response(r#"{"code":7,"msg":"no"}"#).await,
        1024,
    )
    .await
    .expect("business error still decodes");
    assert!(business.data.is_none());
    assert_eq!(business.raw_response.code, 7);

    let flat_bad =
        ResponseDecoder::handle_response::<Unit72Flatten>(raw_response("not-json").await, 1024)
            .await
            .expect_err("invalid flatten json");
    assert!(
        flat_bad.to_string().contains("Failed to parse JSON"),
        "{flat_bad}"
    );
    let flat_raw =
        ResponseDecoder::handle_response::<Unit72Flatten>(raw_response("[]").await, 1024)
            .await
            .expect_err("flatten raw envelope");
    assert!(
        flat_raw
            .to_string()
            .contains("Failed to parse raw response"),
        "{flat_raw}"
    );
    let flat_business = ResponseDecoder::handle_response::<Unit72Flatten>(
        raw_response(r#"{"code":3,"msg":"no"}"#).await,
        1024,
    )
    .await
    .expect("flatten business error");
    assert!(flat_business.data.is_none());
    assert_eq!(flat_business.raw_response.code, 3);

    let flat_ids = decode_flatten(serde_json::json!({
        "code": 0,
        "msg": "ok",
        "id": 8,
        "request_id": "rid-86",
        "error": { "code": 0, "message": "kept" }
    }))
    .await
    .expect("flatten keeps request id");
    assert_eq!(flat_ids.data.as_ref().map(|value| value.id), Some(8));
    assert_eq!(flat_ids.raw_response.request_id.as_deref(), Some("rid-86"));
    assert!(flat_ids.raw_response.error.is_some());

    FORMAT.store(0, Ordering::SeqCst);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let addr = listener.local_addr().expect("addr");
    tokio::spawn(async move {
        if let Ok((mut socket, _)) = listener.accept().await {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            let mut buf = vec![0u8; 1024];
            let _ = socket.read(&mut buf).await;
            let body = r#"{"code":0,"msg":"ok","data":{"id":1}}"#;
            let resp = format!("HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n{body}");
            let _ = socket.write_all(resp.as_bytes()).await;
        }
    });
    let bare = reqwest::Client::new()
        .get(format!("http://{addr}/unit86"))
        .send()
        .await
        .expect("bare response");
    assert!(bare.content_length().is_none());
    let bare_decoded = ResponseDecoder::handle_response::<Unit72Format>(bare, 1024)
        .await
        .expect("decode without content length");
    assert!(bare_decoded.data.is_some());
    assert_eq!(bare_decoded.raw_response.code, 0);
}

#[tokio::test]
#[should_panic(expected = "raw pipeline only")]
async fn unit78_raw_pipeline_rejects_data_format() {
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_string("unit78"))
        .mount(&server)
        .await;
    let _ = ResponseDecoder::handle_raw_format::<TextBody>(
        get_response(&server).await,
        1024,
        ResponseFormat::Data,
    )
    .await;
}
