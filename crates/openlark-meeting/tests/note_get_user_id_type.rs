//! 离线覆盖纪要详情在带 `user_id_type` 时的查询参数分支。
//! 成功路径断言解码后的响应，不新增请求次数断言。

#![cfg(feature = "vc")]

use std::sync::Arc;

use openlark_core::config::Config;
use openlark_meeting::vc::vc::v1::note::NoteGetRequest;
use serde_json::json;
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn unit73_note_get_sends_user_id_type() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/open-apis/vc/v1/notes/note_073"))
        .and(query_param("user_id_type", "open_id"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "code": 0,
            "msg": "success",
            "data": {
                "note": {
                    "creator_id": "ou_073",
                    "note_display_type": 1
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
    let resp = NoteGetRequest::new(config)
        .note_id("note_073")
        .user_id_type("open_id")
        .execute()
        .await
        .expect("note get");
    assert_eq!(resp.note.creator_id.as_deref(), Some("ou_073"));
    assert_eq!(resp.note.note_display_type, Some(1));
}
