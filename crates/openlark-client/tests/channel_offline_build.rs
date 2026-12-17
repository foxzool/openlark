//! 离线构造 channel，覆盖非 test 编译下的 LiveOutbound 构建行。
//! 不调用 `connect` 或 `open_once`。

#![cfg(feature = "channel")]

use std::sync::Arc;

use openlark_client::channel::LarkChannel;
use openlark_core::config::Config;

#[test]
fn unit72_channel_builder_constructs_live_outbound() {
    let config = Config::builder()
        .app_id("ci_app_id")
        .app_secret("ci_app_secret")
        .build();
    let channel = LarkChannel::builder(Arc::new(config))
        .on_message(|_message, _channel| async { Ok(()) })
        .build()
        .expect("channel");
    channel.shutdown();
}
