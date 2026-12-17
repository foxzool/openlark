//! 离线构造 channel，覆盖非 test 编译下的 LiveOutbound 构建行。
//! 不调用 `connect` 或 `open_once`。

#![cfg(feature = "channel")]

use std::sync::Arc;

use openlark_client::channel::{
    ChannelError, ChatKind, InboundContent, InboundMessage, LarkChannel, MessageId, Sender,
};
use openlark_core::config::Config;

async fn unit72_accept_message(
    _message: InboundMessage,
    _channel: LarkChannel,
) -> Result<(), ChannelError> {
    Ok(())
}

#[tokio::test]
async fn unit72_channel_builder_constructs_live_outbound() {
    let config = Config::builder()
        .app_id("ci_app_id")
        .app_secret("ci_app_secret")
        .build();
    let channel = LarkChannel::builder(Arc::new(config))
        .on_message(unit72_accept_message)
        .build()
        .expect("channel");
    let message = InboundMessage {
        event_id: "evt-72".to_string(),
        message_id: MessageId::new("om_unit72").expect("id"),
        root_id: None,
        parent_id: None,
        thread_id: None,
        chat_id: "oc_unit72".to_string(),
        chat_kind: ChatKind::P2p,
        sender: Sender {
            open_id: "ou_unit72".to_string(),
            user_id: String::new(),
            union_id: String::new(),
        },
        content: InboundContent::Text("unit72".to_string()),
        mentions: Vec::new(),
        mention_all: false,
        mentioned_bot: false,
        create_time_ms: None,
    };
    unit72_accept_message(message, channel.clone())
        .await
        .expect("handler");
    channel.shutdown();
}
