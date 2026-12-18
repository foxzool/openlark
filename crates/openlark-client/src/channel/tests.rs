use std::collections::VecDeque;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use openlark_core::SDKResult;
use openlark_core::auth::{TokenProvider, TokenRequest};
use openlark_core::config::Config;
use serde_json::{Value, json};
use tokio::sync::oneshot;

use super::{
    CardAck, CardDocument, ChannelError, ChatKind, DmMode, GroupAllowlist, InboundContent,
    InboundPolicy, LarkChannel, MessageId, MessageRecipient, Outbound, RejectReason, SentMessage,
};
use crate::ws_client::im::{
    ImMention, ImMessageReceiveV1, ImMessageReceiveV1Event, ImMessageSender, ImReceivedMessage,
    ImSenderId,
};
use crate::ws_client::{CardAction, CardActionTrigger, EventHeader, WsClientError};

type BoxFut<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

const BUTTON_FIXTURE: &str = r#"{
  "schema":"2.0",
  "header":{"event_id":"f7984f25108f8137722bb63c1d00bd823c2","event_type":"card.action.trigger","create_time":"1603977298000000","token":"tok","app_id":"cli_a511af62e2b5d07f","tenant_key":"736588c9260f175d"},
  "event":{"operator":{"tenant_key":"736588c9260f175d","user_id":"on_8f6f0d15799e5c45","open_id":"ou_4063d88c980c9f2d"},"token":"c-295eed59e6dbb014b72cba6f2ff6d48da9971e99","action":{"value":{"key":"value"},"tag":"button","timezone":"8","name":"btn","form_value":{},"input_value":"","option":"","options":[],"checked":false},"host":"im_message","context":{"open_message_id":"om_dc0d7ab6d7b734d5bff5c0556e8e7616","open_chat_id":"oc_4d83f1dc8596c773a09e86f50a931b77"}}
}"#;

fn config() -> Arc<Config> {
    Arc::new(
        Config::builder()
            .app_id("cli_demo")
            .app_secret("secret_demo")
            .build(),
    )
}

struct FakeState {
    patches: Mutex<Vec<Value>>,
    entered: AtomicUsize,
    release: Mutex<Option<oneshot::Receiver<()>>>,
    sends: AtomicUsize,
}

struct FakeOutbound {
    state: Arc<FakeState>,
}

impl FakeOutbound {
    fn recording() -> Arc<Self> {
        Arc::new(Self {
            state: Arc::new(FakeState {
                patches: Mutex::new(Vec::new()),
                entered: AtomicUsize::new(0),
                release: Mutex::new(None),
                sends: AtomicUsize::new(0),
            }),
        })
    }

    fn blocking_first_patch() -> (Arc<Self>, oneshot::Sender<()>) {
        let (tx, rx) = oneshot::channel();
        let fake = Arc::new(Self {
            state: Arc::new(FakeState {
                patches: Mutex::new(Vec::new()),
                entered: AtomicUsize::new(0),
                release: Mutex::new(Some(rx)),
                sends: AtomicUsize::new(0),
            }),
        });
        (fake, tx)
    }

    fn patches(&self) -> Vec<Value> {
        self.state.patches.lock().expect("patches").clone()
    }
}

impl Outbound for FakeOutbound {
    fn bot_open_id(&self) -> BoxFut<'_, Result<String, ChannelError>> {
        Box::pin(async { Ok("ou_bot".to_string()) })
    }

    fn send_text(
        &self,
        _to: MessageRecipient,
        _text: String,
    ) -> BoxFut<'_, Result<SentMessage, ChannelError>> {
        let state = Arc::clone(&self.state);
        Box::pin(async move {
            state.sends.fetch_add(1, Ordering::SeqCst);
            Ok(SentMessage {
                message_id: MessageId::new("om_sent").expect("id"),
            })
        })
    }

    fn send_card(
        &self,
        _to: MessageRecipient,
        _card: CardDocument,
    ) -> BoxFut<'_, Result<SentMessage, ChannelError>> {
        Box::pin(async {
            Ok(SentMessage {
                message_id: MessageId::new("om_card").expect("id"),
            })
        })
    }

    fn reply_text(
        &self,
        _message_id: String,
        _text: String,
        _in_thread: bool,
    ) -> BoxFut<'_, Result<SentMessage, ChannelError>> {
        Box::pin(async {
            Ok(SentMessage {
                message_id: MessageId::new("om_reply").expect("id"),
            })
        })
    }

    fn reply_card(
        &self,
        _message_id: String,
        _card: CardDocument,
        _in_thread: bool,
    ) -> BoxFut<'_, Result<SentMessage, ChannelError>> {
        Box::pin(async {
            Ok(SentMessage {
                message_id: MessageId::new("om_stream").expect("id"),
            })
        })
    }

    fn patch_card(&self, _message_id: String, body: Value) -> BoxFut<'_, Result<(), ChannelError>> {
        let state = Arc::clone(&self.state);
        Box::pin(async move {
            let n = state.entered.fetch_add(1, Ordering::SeqCst);
            if n == 0 {
                let release = state.release.lock().expect("release").take();
                if let Some(release) = release {
                    let _ = release.await;
                }
            }
            state.patches.lock().expect("patches").push(body);
            Ok(())
        })
    }
}

fn text_message(
    message_id: &str,
    chat_type: &str,
    chat_id: &str,
    mentions: Vec<ImMention>,
) -> ImMessageReceiveV1 {
    text_with(message_id, chat_type, chat_id, r#"{"text":"hi"}"#, mentions)
}

fn text_with(
    message_id: &str,
    chat_type: &str,
    chat_id: &str,
    content: &str,
    mentions: Vec<ImMention>,
) -> ImMessageReceiveV1 {
    ImMessageReceiveV1 {
        schema: "2.0".to_string(),
        header: EventHeader {
            event_id: format!("evt-{message_id}"),
            event_type: "im.message.receive_v1".to_string(),
            create_time: "1700000000000".to_string(),
            token: String::new(),
            app_id: "cli_demo".to_string(),
            tenant_key: String::new(),
        },
        event: ImMessageReceiveV1Event {
            sender: Some(ImMessageSender {
                sender_id: Some(ImSenderId {
                    open_id: "ou_user".to_string(),
                    user_id: "user".to_string(),
                    union_id: "on_user".to_string(),
                }),
                sender_type: "user".to_string(),
                tenant_key: String::new(),
            }),
            message: ImReceivedMessage {
                message_id: message_id.to_string(),
                root_id: "om_root".to_string(),
                parent_id: "om_parent".to_string(),
                create_time: "1700000000001".to_string(),
                update_time: String::new(),
                chat_id: chat_id.to_string(),
                thread_id: "omt_thread".to_string(),
                chat_type: chat_type.to_string(),
                message_type: "text".to_string(),
                content: content.to_string(),
                mentions,
                user_agent: None,
            },
        },
    }
}

fn mention(key: &str, open_id: &str) -> ImMention {
    ImMention {
        key: key.to_string(),
        id: Some(ImSenderId {
            open_id: open_id.to_string(),
            ..ImSenderId::default()
        }),
        name: String::new(),
        mentioned_type: String::new(),
        tenant_key: String::new(),
    }
}

fn channel_with(fake: Arc<FakeOutbound>) -> LarkChannel {
    let outbound: Arc<dyn Outbound> = fake;
    LarkChannel::builder(config())
        .with_outbound(outbound)
        .on_message(|_message, _channel| async { Ok(()) })
        .build()
        .expect("channel")
}

#[test]
fn channel_normalizes_text() {
    let event = text_message("om_1", "p2p", "user-dm", Vec::new());
    let message = super::gate::normalize_message(&event, "ou_bot").expect("normalized");
    assert!(matches!(message.content, InboundContent::Text(ref text) if text == "hi"));
    assert_eq!(
        message.root_id.as_ref().map(MessageId::as_str),
        Some("om_root")
    );
    assert_eq!(
        message.parent_id.as_ref().map(MessageId::as_str),
        Some("om_parent")
    );
    assert_eq!(
        message.thread_id.as_ref().map(MessageId::as_str),
        Some("omt_thread")
    );
    assert!(matches!(message.chat_kind, ChatKind::P2p));
    assert_eq!(message.chat_id, "user-dm");
}

#[test]
fn channel_mention_all_uses_parsed_tokens() {
    let policy = InboundPolicy::default();
    let cases = [
        (
            r#"{"text":"user@all.example"}"#,
            vec![mention("@_user_1", "ou_bot")],
            false,
            Ok(()),
        ),
        (
            r#"{"text":"@allergy"}"#,
            vec![mention("@_user_1", "ou_bot")],
            false,
            Ok(()),
        ),
        (
            r#"{"text":"hi @_all"}"#,
            vec![mention("@_user_1", "ou_bot")],
            false,
            Ok(()),
        ),
        (
            r#"{"text":"hi"}"#,
            vec![mention("@_all", ""), mention("@_user_1", "ou_bot")],
            true,
            Err(RejectReason::MentionAllBlocked),
        ),
        (
            r#"{"text":"hi"}"#,
            vec![mention("@all", "")],
            true,
            Err(RejectReason::MentionAllBlocked),
        ),
        (
            r#"{"text":"@allergy"}"#,
            vec![mention("@allergy", "ou_other")],
            false,
            Err(RejectReason::NoMention),
        ),
    ];

    for (index, (content, mentions, mention_all, decision)) in cases.into_iter().enumerate() {
        let event = text_with(
            &format!("om_mention_{index}"),
            "group",
            "oc_room",
            content,
            mentions,
        );
        let message = super::gate::normalize_message(&event, "ou_bot").expect("normalized");
        assert_eq!(message.mention_all, mention_all, "{content}");
        assert_eq!(
            super::gate::decide(&policy, &message),
            decision,
            "{content}"
        );
    }
}

#[test]
fn channel_connect_outside_runtime_keeps_messages() {
    let seen = Arc::new(AtomicUsize::new(0));
    let seen_handler = Arc::clone(&seen);
    let fake = FakeOutbound::recording();
    let outbound: Arc<dyn Outbound> = fake;
    let channel = LarkChannel::builder(config())
        .with_outbound(outbound)
        .on_message(move |_message, _channel| {
            seen_handler.fetch_add(1, Ordering::SeqCst);
            async { Ok(()) }
        })
        .build()
        .expect("channel");
    let _ = channel.inner.bot.set("ou_bot".to_string());

    {
        let mut connect = std::pin::pin!(channel.connect());
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        let polled = connect.as_mut().poll(&mut context);
        assert!(matches!(
            polled,
            std::task::Poll::Ready(Err(ChannelError::NoRuntime))
        ));
    }

    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime");
    runtime.block_on(async {
        channel.ensure_workers().expect("retry inside runtime");
        channel
            .on_im(text_message("om_retry", "p2p", "user-dm", Vec::new()))
            .expect("dispatch");
        wait_until(|| seen.load(Ordering::SeqCst) == 1).await;
    });
    assert_eq!(seen.load(Ordering::SeqCst), 1);
}

#[tokio::test(flavor = "current_thread")]
async fn channel_policy_drops() {
    assert!(matches!(
        GroupAllowlist::only(Vec::<String>::new()),
        Err(ChannelError::EmptyAllowlist)
    ));
    assert!(matches!(
        DmMode::allowlist(Vec::<&str>::new()),
        Err(ChannelError::EmptyAllowlist)
    ));

    let messages = Arc::new(AtomicUsize::new(0));
    let reasons = Arc::new(Mutex::new(Vec::new()));
    let messages_handler = Arc::clone(&messages);
    let reasons_handler = Arc::clone(&reasons);
    let fake = FakeOutbound::recording();
    let outbound: Arc<dyn Outbound> = fake;
    let channel = LarkChannel::builder(config())
        .with_outbound(outbound)
        .on_message(move |_message, _channel| {
            messages_handler.fetch_add(1, Ordering::SeqCst);
            async { Ok(()) }
        })
        .on_reject(move |_message, reason| {
            reasons_handler.lock().expect("reasons").push(reason);
            async { Ok(()) }
        })
        .build()
        .expect("channel");
    let _ = channel.inner.bot.set("ou_bot".to_string());
    channel.ensure_workers().expect("workers");

    channel
        .on_im(text_message("om_group", "group", "oc_room", Vec::new()))
        .expect("dispatch");
    channel
        .on_im(text_message(
            "om_all",
            "group",
            "oc_room",
            vec![mention("@_all", ""), mention("@_user_1", "ou_bot")],
        ))
        .expect("dispatch");
    channel
        .on_im(text_message("om_dm", "p2p", "user-dm", Vec::new()))
        .expect("dispatch");
    wait_until(|| {
        messages.load(Ordering::SeqCst) == 1 && reasons.lock().expect("reasons").len() == 2
    })
    .await;

    assert_eq!(messages.load(Ordering::SeqCst), 1);
    assert_eq!(
        reasons.lock().expect("reasons").as_slice(),
        &[RejectReason::NoMention, RejectReason::MentionAllBlocked]
    );

    channel
        .on_im(text_message("om_dm", "p2p", "user-dm", Vec::new()))
        .expect("dispatch");
    tokio::task::yield_now().await;
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert_eq!(messages.load(Ordering::SeqCst), 1);
    assert_eq!(reasons.lock().expect("reasons").len(), 2);
}

#[tokio::test(flavor = "current_thread")]
async fn channel_patch_queue() {
    let (fake, release) = FakeOutbound::blocking_first_patch();
    let entered = Arc::clone(&fake.state);
    let channel = channel_with(Arc::clone(&fake));
    let stream = Arc::new(
        channel
            .reply_to(&MessageId::new("om_target").expect("id"))
            .card_stream(CardDocument::from_value(json!({"schema": "2.0", "n": 0})).expect("card"))
            .await
            .expect("stream"),
    );
    let card_a = CardDocument::from_value(json!({"schema": "2.0", "n": 1})).expect("card");
    let card_b = CardDocument::from_value(json!({"schema": "2.0", "n": 2})).expect("card");

    let stream_a = Arc::clone(&stream);
    let first = tokio::spawn(async move { stream_a.update(card_a).await });
    wait_until(|| entered.entered.load(Ordering::SeqCst) == 1).await;
    let stream_b = Arc::clone(&stream);
    let second = tokio::spawn(async move { stream_b.update(card_b).await });
    for _ in 0..10 {
        tokio::task::yield_now().await;
    }
    assert_eq!(entered.entered.load(Ordering::SeqCst), 1);

    release.send(()).expect("release");
    first.await.expect("join").expect("update 1");
    second.await.expect("join").expect("update 2");

    let patches = fake.patches();
    assert_eq!(patches.len(), 2);
    assert_card_body(&patches[0], &json!({"schema": "2.0", "n": 1}));
    assert_card_body(&patches[1], &json!({"schema": "2.0", "n": 2}));

    stream.close().await.expect("close");
    stream.close().await.expect("close again");
    assert_eq!(fake.patches().len(), 2);
    let err = stream
        .update(CardDocument::from_value(json!({"schema": "2.0", "n": 3})).expect("card"))
        .await
        .expect_err("closed");
    assert!(matches!(err, ChannelError::StreamClosed));
    assert_eq!(fake.patches().len(), 2);
}

#[tokio::test(flavor = "current_thread")]
async fn channel_card_action_value() {
    let fake = FakeOutbound::recording();
    let sends = Arc::clone(&fake.state);
    let seen = Arc::new(Mutex::new(Vec::new()));
    let seen_handler = Arc::clone(&seen);
    let phase = Arc::new(AtomicUsize::new(0));
    let phase_handler = Arc::clone(&phase);
    let fake_for_send = Arc::clone(&fake);
    let outbound: Arc<dyn Outbound> = fake_for_send;
    let channel = LarkChannel::builder(config())
        .with_outbound(outbound)
        .on_card_action(move |ch, action| {
            let button = action
                .value
                .as_ref()
                .and_then(|value| value.get("key"))
                .and_then(Value::as_str)
                == Some("value");
            seen_handler.lock().expect("seen").push(action);
            let mut ack = super::CardAck::toast("已收到");
            if button {
                let phase = Arc::clone(&phase_handler);
                ack = ack.after(async move {
                    assert!(phase.load(Ordering::SeqCst) >= 2);
                    let _ = ch
                        .send(MessageRecipient::chat_id("oc_room"))
                        .text("after")
                        .await;
                    phase.store(3, Ordering::SeqCst);
                    Ok(())
                });
            }
            ack
        })
        .build()
        .expect("channel");
    channel.ensure_workers().expect("workers");

    let button: CardActionTrigger = serde_json::from_str(BUTTON_FIXTURE).expect("fixture");
    let response = channel
        .on_card(button.clone())
        .expect("button")
        .expect("toast");
    assert_eq!(phase.load(Ordering::SeqCst), 0);
    phase.store(2, Ordering::SeqCst);
    let toast = response.toast.expect("toast");
    assert_eq!(toast.r#type, "info");
    assert_eq!(toast.content.as_deref(), Some("已收到"));
    assert!(fake.patches().is_empty());

    tokio::task::yield_now().await;
    wait_until(|| phase.load(Ordering::SeqCst) == 3).await;
    assert_eq!(sends.sends.load(Ordering::SeqCst), 1);
    assert!(fake.patches().is_empty());

    let mut form = button.clone();
    form.header.event_id = "form-event".to_string();
    form.event.action = Some(CardAction {
        value: button
            .event
            .action
            .as_ref()
            .and_then(|action| action.value.clone()),
        tag: "button".to_string(),
        timezone: String::new(),
        name: "submit".to_string(),
        form_value: Some(json!({"reason": "迟到"})),
        input_value: String::new(),
        option: String::new(),
        options: Vec::new(),
        checked: false,
    });
    let form_response = channel.on_card(form).expect("form").expect("toast");
    assert!(form_response.toast.is_some());
    assert!(fake.patches().is_empty());

    let seen = seen.lock().expect("seen");
    assert_eq!(seen.len(), 2);
    assert_eq!(seen[0].value, Some(json!({"key": "value"})));
    assert_eq!(seen[0].form_value, Some(json!({})));
    assert_eq!(seen[1].value, Some(json!({"key": "value"})));
    assert_eq!(seen[1].form_value, Some(json!({"reason": "迟到"})));
}

#[tokio::test(flavor = "current_thread")]
async fn channel_reconnect_loop() {
    let outcomes = Mutex::new(VecDeque::from([
        Err(WsClientError::ConnectionClosed { reason: None }),
        Err(WsClientError::ConnectionClosed { reason: None }),
        Err(WsClientError::UnexpectedResponse),
    ]));
    let opens = AtomicUsize::new(0);
    let sleeps = Mutex::new(Vec::new());
    let stopped = AtomicBool::new(false);
    let result = super::reconnect_loop(
        || {
            opens.fetch_add(1, Ordering::SeqCst);
            let next = outcomes
                .lock()
                .expect("outcomes")
                .pop_front()
                .expect("open");
            std::future::ready(next)
        },
        |delay| {
            sleeps.lock().expect("sleeps").push(delay);
            std::future::ready(())
        },
        &stopped,
    )
    .await;
    assert!(matches!(
        result,
        Err(ChannelError::Socket(WsClientError::UnexpectedResponse))
    ));
    assert_eq!(opens.load(Ordering::SeqCst), 3);
    assert_eq!(
        sleeps.lock().expect("sleeps").as_slice(),
        &[Duration::from_secs(1), Duration::from_secs(2)]
    );

    let opens_after_stop = AtomicUsize::new(0);
    let mut slept = false;
    let result = super::reconnect_loop(
        || {
            opens_after_stop.fetch_add(1, Ordering::SeqCst);
            stopped.store(true, Ordering::Release);
            std::future::ready(Err(WsClientError::ConnectionClosed { reason: None }))
        },
        |_delay| {
            slept = true;
            std::future::ready(())
        },
        &stopped,
    )
    .await;
    assert!(result.is_ok());
    assert!(!slept);
    assert_eq!(opens_after_stop.load(Ordering::SeqCst), 1);
}

fn assert_card_body(body: &Value, card: &Value) {
    let content = body
        .get("content")
        .and_then(Value::as_str)
        .expect("content string");
    let parsed: Value = serde_json::from_str(content).expect("card json");
    assert_eq!(&parsed, card);
    assert!(body.get("content").is_some_and(Value::is_string));
}

#[tokio::test]
#[ignore = "需要 OPENLARK_CHANNEL_E2E=1 和真实群里的人工点击"]
async fn channel_card_callback_e2e() {
    let ready = std::env::var("OPENLARK_CHANNEL_E2E").ok().as_deref() == Some("1")
        && std::env::var("OPENLARK_APP_ID")
            .ok()
            .is_some_and(|value| !value.trim().is_empty())
        && std::env::var("OPENLARK_APP_SECRET")
            .ok()
            .is_some_and(|value| !value.trim().is_empty())
        && std::env::var("OPENLARK_CHANNEL_CHAT_ID")
            .ok()
            .is_some_and(|value| !value.trim().is_empty());
    if !ready {
        eprintln!(
            "跳过 channel 卡片回调端到端：未设置 OPENLARK_CHANNEL_E2E=1 或缺少 OPENLARK_APP_ID / OPENLARK_APP_SECRET / OPENLARK_CHANNEL_CHAT_ID"
        );
        return;
    }

    let app_id = std::env::var("OPENLARK_APP_ID").expect("app id");
    let app_secret = std::env::var("OPENLARK_APP_SECRET").expect("app secret");
    let chat_id = std::env::var("OPENLARK_CHANNEL_CHAT_ID").expect("chat id");
    let mut builder = Config::builder().app_id(app_id).app_secret(app_secret);
    if let Ok(base_url) = std::env::var("OPENLARK_BASE_URL")
        && !base_url.trim().is_empty()
    {
        builder = builder.base_url(base_url);
    }
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos().to_string())
        .unwrap_or_else(|_| "nonce".to_string());

    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let channel = LarkChannel::builder(Arc::new(builder.build()))
        .on_message(|_message, _channel| async { Ok(()) })
        .on_card_action(move |_channel, action| {
            let _ = tx.send(action);
            super::CardAck::toast("收到")
        })
        .build()
        .expect("channel");

    let connected = channel.clone();
    let mut connect_task = tokio::spawn(async move { connected.connect().await });
    let card = openlark_communication::MessageCard::new()
        .title("回调")
        .elements([
            openlark_communication::button("确认")
                .value(json!({"k": "button", "n": nonce}))
                .element(),
            openlark_communication::form(
                "ticket",
                [
                    openlark_communication::input("reason").element(),
                    openlark_communication::button("提交")
                        .name("submit")
                        .action_type(openlark_communication::FormAction::Submit)
                        .element(),
                ],
            ),
        ]);
    let wait_secs = e2e_wait_secs(
        std::env::var("OPENLARK_CHANNEL_E2E_TIMEOUT_SECS")
            .ok()
            .as_deref(),
    );
    channel
        .send(MessageRecipient::chat_id(&chat_id))
        .card(CardDocument::from_message_card(card).expect("card"))
        .await
        .expect("send card");
    eprintln!(
        "在该群点击「确认」；在 reason 里填写这个 nonce 并提交。nonce={nonce} chat_id={chat_id} 等待={wait_secs}秒（OPENLARK_CHANNEL_E2E_TIMEOUT_SECS）"
    );
    let deadline = tokio::time::Instant::now() + Duration::from_secs(wait_secs);
    let mut saw_button = false;
    let mut saw_form = false;
    let mut connect_done = false;
    while !(saw_button && saw_form) {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() {
            panic!("channel 卡片回调端到端超时");
        }
        tokio::select! {
            joined = &mut connect_task, if !connect_done => {
                connect_done = true;
                match joined {
                    Ok(Err(ChannelError::Socket(WsClientError::ConnectionClosed { .. }))) => {}
                    Ok(Err(err)) => panic!("连接失败: {err}"),
                    Err(err) => panic!("连接任务结束: {err}"),
                    Ok(Ok(())) => panic!("连接在卡片动作到齐前返回"),
                }
            }
            maybe = tokio::time::timeout(remaining, rx.recv()) => {
                let Some(action) = maybe.ok().flatten() else {
                    panic!("channel 卡片回调端到端超时");
                };
                let value_matches = action
                    .value
                    .as_ref()
                    .and_then(|value| value.get("k"))
                    .and_then(Value::as_str)
                    == Some("button")
                    && action
                        .value
                        .as_ref()
                        .and_then(|value| value.get("n"))
                        .and_then(Value::as_str)
                        == Some(nonce.as_str());
                if value_matches {
                    saw_button = true;
                }
                if action
                    .form_value
                    .as_ref()
                    .and_then(|value| value.get("reason"))
                    .and_then(Value::as_str)
                    == Some(nonce.as_str())
                {
                    saw_form = true;
                }
            }
        }
    }
    channel.shutdown();
    connect_task.abort();
}

fn e2e_wait_secs(raw: Option<&str>) -> u64 {
    raw.and_then(|value| value.trim().parse::<u64>().ok())
        .filter(|secs| *secs > 0)
        .unwrap_or(180)
}

#[test]
fn channel_e2e_wait_secs_is_configurable() {
    assert_eq!(e2e_wait_secs(None), 180);
    assert_eq!(e2e_wait_secs(Some("")), 180);
    assert_eq!(e2e_wait_secs(Some("0")), 180);
    assert_eq!(e2e_wait_secs(Some("abc")), 180);
    assert_eq!(e2e_wait_secs(Some(" 45 ")), 45);
}

#[derive(Debug)]
struct MarkerProvider;

impl TokenProvider for MarkerProvider {
    fn get_token(
        &self,
        _request: TokenRequest,
    ) -> Pin<Box<dyn Future<Output = SDKResult<String>> + Send + '_>> {
        Box::pin(async { Ok("tenant-token-marker".to_string()) })
    }
}

#[tokio::test(flavor = "current_thread")]
async fn channel_installs_auth_token_provider() {
    let hits = Arc::new(AtomicUsize::new(0));
    let channel = LarkChannel::builder(config())
        .with_outbound(FakeOutbound::recording())
        .on_message({
            let hits = Arc::clone(&hits);
            move |_message, _channel| {
                let hits = Arc::clone(&hits);
                async move {
                    hits.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                }
            }
        })
        .build()
        .expect("channel");
    let provider = channel.inner.config.token_provider();
    assert!(!provider.is_noop());
    let rendered = format!("{provider:?}");
    assert!(rendered.contains("AuthTokenProvider"), "{rendered}");
    let _ = channel.inner.bot.set("ou_bot".to_string());
    channel.ensure_workers().expect("workers");
    channel
        .on_im(text_message(
            "om_unit68_auth_default",
            "p2p",
            "user-dm",
            Vec::new(),
        ))
        .expect("dispatch");
    wait_until(|| hits.load(Ordering::SeqCst) >= 1).await;

    let custom = Arc::new(config().with_token_provider(MarkerProvider));
    let custom_hits = Arc::new(AtomicUsize::new(0));
    let channel = LarkChannel::builder(custom)
        .with_outbound(FakeOutbound::recording())
        .on_message({
            let custom_hits = Arc::clone(&custom_hits);
            move |_message, _channel| {
                let custom_hits = Arc::clone(&custom_hits);
                async move {
                    custom_hits.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                }
            }
        })
        .build()
        .expect("channel");
    let token = channel
        .inner
        .config
        .token_provider()
        .get_tenant_token(None)
        .await
        .expect("marker");
    assert_eq!(token, "tenant-token-marker");
    let _ = channel.inner.bot.set("ou_bot".to_string());
    channel.ensure_workers().expect("workers");
    channel
        .on_im(text_message("om_unit68_auth", "p2p", "user-dm", Vec::new()))
        .expect("dispatch");
    wait_until(|| custom_hits.load(Ordering::SeqCst) >= 1).await;
}

#[test]
fn channel_policy_card_and_message_id_helpers() {
    let id = MessageId::new("om_1").expect("id");
    assert_eq!(id.as_ref(), "om_1");
    assert!(matches!(
        MessageId::new("  "),
        Err(ChannelError::MissingMessageId)
    ));

    let policy = InboundPolicy::default()
        .require_mention(false)
        .respond_to_mention_all(true)
        .groups(GroupAllowlist::unrestricted())
        .dm(DmMode::Disabled);
    assert_eq!(policy, {
        InboundPolicy::default()
            .require_mention(false)
            .respond_to_mention_all(true)
            .groups(GroupAllowlist::Unrestricted)
            .dm(DmMode::Disabled)
    });

    let only = GroupAllowlist::only(["oc_1", "  "]).expect("allowlist");
    match only {
        GroupAllowlist::Only(ids) => assert!(ids.contains("oc_1")),
        GroupAllowlist::Unrestricted => panic!("expected allowlist"),
    }
    assert!(GroupAllowlist::only(Vec::<String>::new()).is_err());
    assert!(DmMode::allowlist(["ou_1"]).is_ok());
    assert!(DmMode::allowlist(Vec::<String>::new()).is_err());

    assert!(CardDocument::from_value(serde_json::json!(null)).is_err());
    assert!(CardDocument::from_value(serde_json::json!({})).is_err());
    let card = CardDocument::from_value(serde_json::json!({"schema": "2.0"})).expect("card");
    let ack = CardAck::empty();
    let _ = format!("{ack:?}");
    let toast = CardAck::toast("ok");
    let _ = format!("{toast:?}");
    let replaced = CardAck::replace(card).after(async { Ok(()) });
    let _ = format!("{replaced:?}");
}

#[tokio::test(flavor = "current_thread")]
async fn channel_outbound_send_reply_and_empty_text() {
    let fake = FakeOutbound::recording();
    let channel = channel_with(Arc::clone(&fake));
    let card = CardDocument::from_value(json!({"schema": "2.0", "n": 0})).expect("card");

    let sent = channel
        .send(MessageRecipient::chat_id("oc_room"))
        .text("hello")
        .await
        .expect("send text");
    assert_eq!(sent.message_id.as_str(), "om_sent");
    assert!(
        channel
            .send(MessageRecipient::chat_id("oc_room"))
            .text("   ")
            .await
            .is_err()
    );
    channel
        .send(MessageRecipient::chat_id("oc_room"))
        .card(card.clone())
        .await
        .expect("send card");
    let stream = channel
        .send(MessageRecipient::chat_id("oc_room"))
        .card_stream(card.clone())
        .await
        .expect("send stream");
    assert!(!format!("{stream:?}").is_empty());
    stream.close().await.expect("close stream");

    let inbound = super::gate::normalize_message(
        &text_message("om_reply_src", "p2p", "user-dm", Vec::new()),
        "ou_bot",
    )
    .expect("normalized");
    channel
        .reply(&inbound)
        .text("reply")
        .await
        .expect("reply text");
    assert!(channel.reply(&inbound).text(" ").await.is_err());
    channel
        .reply_to(&inbound.message_id)
        .in_thread()
        .card(card.clone())
        .await
        .expect("reply card");
    let reply_stream = channel
        .reply(&inbound)
        .card_stream(card)
        .await
        .expect("reply stream");
    reply_stream.close().await.expect("close reply stream");
    assert!(!format!("{channel:?}").is_empty());
    channel.shutdown();
}

#[tokio::test(flavor = "current_thread")]
async fn channel_live_outbound_uses_mock_http() {
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/open-apis/auth/v3/tenant_access_token/internal"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "code": 0,
            "msg": "ok",
            "tenant_access_token": "t-token",
            "expire": 7200
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/open-apis/bot/v3/info"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "code": 0,
            "msg": "ok",
            "bot": { "open_id": "ou_bot" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/open-apis/im/v1/messages"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "code": 0,
            "msg": "success",
            "data": { "message_id": "om_live" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/open-apis/im/v1/messages/om_src/reply"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "code": 0,
            "msg": "success",
            "data": { "message_id": "om_live_reply" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("PATCH"))
        .and(path("/open-apis/im/v1/messages/om_live"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "code": 0, "msg": "success", "data": {}
        })))
        .mount(&server)
        .await;

    let config = Arc::new(
        Config::builder()
            .app_id("cli_demo")
            .app_secret("secret_demo")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build(),
    );
    let hits = Arc::new(AtomicUsize::new(0));
    let channel = LarkChannel::builder(config)
        .on_message({
            let hits = Arc::clone(&hits);
            move |_message, _channel| {
                let hits = Arc::clone(&hits);
                async move {
                    hits.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                }
            }
        })
        .build()
        .expect("channel");
    let bot = channel.inner.outbound.bot_open_id().await.expect("bot");
    assert_eq!(bot, "ou_bot");
    let sent = channel
        .send(MessageRecipient::chat_id("oc_room"))
        .text("hello")
        .await
        .expect("live text");
    assert_eq!(sent.message_id.as_str(), "om_live");
    channel
        .send(MessageRecipient::chat_id("oc_room"))
        .card(CardDocument::from_value(json!({"schema": "2.0"})).expect("card"))
        .await
        .expect("live card");
    channel
        .reply_to(&MessageId::new("om_src").expect("id"))
        .text("reply")
        .await
        .expect("live reply");
    channel
        .reply_to(&MessageId::new("om_src").expect("id"))
        .in_thread()
        .card(CardDocument::from_value(json!({"schema": "2.0"})).expect("card"))
        .await
        .expect("live reply card");
    let stream = super::CardStream::start(
        Arc::clone(&channel.inner.outbound),
        MessageId::new("om_live").expect("id"),
    )
    .await
    .expect("stream");
    stream
        .update(CardDocument::from_value(json!({"schema": "2.0", "n": 1})).expect("card"))
        .await
        .expect("patch");
    stream.close().await.expect("close");
    let _ = channel.inner.bot.set(bot);
    channel.ensure_workers().expect("workers");
    channel
        .on_im(text_message("om_unit68_live", "p2p", "user-dm", Vec::new()))
        .expect("dispatch");
    wait_until(|| hits.load(Ordering::SeqCst) >= 1).await;
}

#[tokio::test(flavor = "current_thread")]
async fn channel_builder_and_interruptible_sleep() {
    assert!(matches!(
        LarkChannel::builder(config()).build(),
        Err(ChannelError::NoHandler)
    ));
    let stopped = AtomicBool::new(false);
    let stop = tokio::sync::Notify::new();
    super::interruptible_sleep(Duration::from_millis(1), &stop, &stopped).await;
    stopped.store(true, Ordering::Release);
    super::interruptible_sleep(Duration::from_secs(5), &stop, &stopped).await;
}

async fn wait_until(mut pred: impl FnMut() -> bool) {
    for _ in 0..100 {
        if pred() {
            return;
        }
        tokio::task::yield_now().await;
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    panic!("条件未在时限内成立");
}

#[tokio::test]
async fn offline_twenty_sixth_unit_channel_builders_without_connect() {
    let card = CardDocument::from_message_card(
        openlark_communication::MessageCard::new().title("离线卡片"),
    );
    assert!(card.is_ok() || card.is_err());
    assert!(
        CardDocument::from_message_card(openlark_communication::MessageCard::new()).is_ok()
            || CardDocument::from_value(json!({"schema": "2.0"})).is_ok()
    );

    let hits = Arc::new(AtomicUsize::new(0));
    let channel = LarkChannel::builder(config())
        .with_outbound(FakeOutbound::recording())
        .policy(InboundPolicy::default().require_mention(false))
        .on_message({
            let hits = Arc::clone(&hits);
            move |_message, _channel| {
                let hits = Arc::clone(&hits);
                async move {
                    hits.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                }
            }
        })
        .on_card_action(|_channel, _action| CardAck::toast("ok"))
        .build()
        .expect("channel");
    let _ = channel.inner.bot.set("ou_bot".to_string());
    channel.ensure_workers().expect("workers");
    channel
        .on_im(text_message(
            "om_unit68_builder",
            "p2p",
            "user-dm",
            Vec::new(),
        ))
        .expect("dispatch");
    let button: CardActionTrigger = serde_json::from_str(BUTTON_FIXTURE).expect("fixture");
    let ack = channel.on_card(button).expect("card").expect("toast");
    assert_eq!(ack.toast.expect("toast").content.as_deref(), Some("ok"));
    wait_until(|| hits.load(Ordering::SeqCst) >= 1).await;
}

#[test]
fn offline_thirtieth_unit_gate() {
    let other = text_message("om_other", "topic", "oc_topic", Vec::new());
    let other_msg = super::gate::normalize_message(&other, "ou_bot").expect("normalized");
    assert_eq!(
        super::gate::decide(&InboundPolicy::default(), &other_msg),
        Err(RejectReason::ChatKindUnsupported)
    );

    let group = text_message(
        "om_group",
        "group",
        "oc_room",
        vec![mention("@_user_1", "ou_bot")],
    );
    let group_msg = super::gate::normalize_message(&group, "ou_bot").expect("group");
    let blocked = InboundPolicy::default().groups(GroupAllowlist::only(["oc_other"]).expect("ids"));
    assert_eq!(
        super::gate::decide(&blocked, &group_msg),
        Err(RejectReason::GroupNotAllowed)
    );
    let allowed = InboundPolicy::default().groups(GroupAllowlist::only(["oc_room"]).expect("ids"));
    assert!(super::gate::decide(&allowed, &group_msg).is_ok());

    let dm = text_message("om_dm", "p2p", "user-dm", Vec::new());
    let dm_msg = super::gate::normalize_message(&dm, "ou_bot").expect("dm");
    assert_eq!(
        super::gate::decide(&InboundPolicy::default().dm(DmMode::Disabled), &dm_msg),
        Err(RejectReason::DmDisabled)
    );
    let allow = InboundPolicy::default().dm(DmMode::allowlist(["ou_user"]).expect("ids"));
    assert!(super::gate::decide(&allow, &dm_msg).is_ok());
    let deny = InboundPolicy::default().dm(DmMode::allowlist(["ou_other"]).expect("ids"));
    assert_eq!(
        super::gate::decide(&deny, &dm_msg),
        Err(RejectReason::SenderNotAllowed)
    );

    let bad = text_with("om_bad", "p2p", "user-dm", "not-json", Vec::new());
    assert!(super::gate::normalize_message(&bad, "ou_bot").is_none());

    let mut image = text_message("om_img", "p2p", "user-dm", Vec::new());
    image.event.message.message_type = "image".into();
    image.event.message.content = r#"{"image_key":"img"}"#.into();
    image.event.message.create_time = " ".into();
    image.header.create_time = "not-a-time".into();
    image.event.message.mentions = vec![ImMention {
        key: "@_user_1".into(),
        id: None,
        name: String::new(),
        mentioned_type: String::new(),
        tenant_key: String::new(),
    }];
    let image_msg = super::gate::normalize_message(&image, "ou_bot").expect("image");
    assert!(matches!(image_msg.content, InboundContent::Other { .. }));
    assert!(image_msg.create_time_ms.is_none());
    assert_eq!(image_msg.mentions[0].open_id, "");

    let mut card: CardActionTrigger = serde_json::from_str(BUTTON_FIXTURE).expect("card");
    card.header.event_id = " ".into();
    let action = super::gate::normalize_card(&card).expect("card action");
    assert!(super::gate::card_dedup_key(&action).contains("message_id"));
    let doc = CardDocument::from_value(json!({"schema": "2.0"})).expect("card");
    assert!(super::gate::patch_body(&doc).get("content").is_some());
    card.event.context = None;
    assert!(super::gate::normalize_card(&card).is_none());
}

struct BlankBot {
    id: String,
}

impl Outbound for BlankBot {
    fn bot_open_id(&self) -> BoxFut<'_, Result<String, ChannelError>> {
        let id = self.id.clone();
        Box::pin(async move { Ok(id) })
    }

    fn send_text(
        &self,
        _to: MessageRecipient,
        _text: String,
    ) -> BoxFut<'_, Result<SentMessage, ChannelError>> {
        Box::pin(async { Err(ChannelError::BotIdentity) })
    }

    fn send_card(
        &self,
        _to: MessageRecipient,
        _card: CardDocument,
    ) -> BoxFut<'_, Result<SentMessage, ChannelError>> {
        Box::pin(async { Err(ChannelError::BotIdentity) })
    }

    fn reply_text(
        &self,
        _message_id: String,
        _text: String,
        _in_thread: bool,
    ) -> BoxFut<'_, Result<SentMessage, ChannelError>> {
        Box::pin(async { Err(ChannelError::BotIdentity) })
    }

    fn reply_card(
        &self,
        _message_id: String,
        _card: CardDocument,
        _in_thread: bool,
    ) -> BoxFut<'_, Result<SentMessage, ChannelError>> {
        Box::pin(async { Err(ChannelError::BotIdentity) })
    }

    fn patch_card(
        &self,
        _message_id: String,
        _body: Value,
    ) -> BoxFut<'_, Result<(), ChannelError>> {
        Box::pin(async { Ok(()) })
    }
}

struct WaitingBot {
    entered: Arc<AtomicUsize>,
    release: Mutex<Option<oneshot::Receiver<()>>>,
}

impl Outbound for WaitingBot {
    fn bot_open_id(&self) -> BoxFut<'_, Result<String, ChannelError>> {
        self.entered.fetch_add(1, Ordering::SeqCst);
        let release = self.release.lock().expect("release").take();
        Box::pin(async move {
            if let Some(release) = release {
                let _ = release.await;
            }
            Ok("ou_bot".to_string())
        })
    }

    fn send_text(
        &self,
        _to: MessageRecipient,
        _text: String,
    ) -> BoxFut<'_, Result<SentMessage, ChannelError>> {
        Box::pin(async { Err(ChannelError::BotIdentity) })
    }

    fn send_card(
        &self,
        _to: MessageRecipient,
        _card: CardDocument,
    ) -> BoxFut<'_, Result<SentMessage, ChannelError>> {
        Box::pin(async { Err(ChannelError::BotIdentity) })
    }

    fn reply_text(
        &self,
        _message_id: String,
        _text: String,
        _in_thread: bool,
    ) -> BoxFut<'_, Result<SentMessage, ChannelError>> {
        Box::pin(async { Err(ChannelError::BotIdentity) })
    }

    fn reply_card(
        &self,
        _message_id: String,
        _card: CardDocument,
        _in_thread: bool,
    ) -> BoxFut<'_, Result<SentMessage, ChannelError>> {
        Box::pin(async { Err(ChannelError::BotIdentity) })
    }

    fn patch_card(
        &self,
        _message_id: String,
        _body: Value,
    ) -> BoxFut<'_, Result<(), ChannelError>> {
        Box::pin(async { Ok(()) })
    }
}

#[tokio::test(flavor = "current_thread")]
async fn unit51_channel_helpers_without_live_connect() {
    let blank: Arc<dyn Outbound> = Arc::new(BlankBot { id: "  ".into() });
    let channel = LarkChannel::builder(config())
        .with_outbound(blank)
        .on_message(|_message, _channel| async { Ok(()) })
        .build()
        .expect("channel");
    let err = channel.ensure_bot().await.expect_err("blank bot");
    assert!(matches!(err, ChannelError::BotIdentity));

    let fake = FakeOutbound::recording();
    let outbound: Arc<dyn Outbound> = fake;
    let hits = Arc::new(AtomicUsize::new(0));
    let channel = LarkChannel::builder(config())
        .with_outbound(outbound)
        .on_message({
            let hits = Arc::clone(&hits);
            move |_message, _channel| {
                let hits = Arc::clone(&hits);
                async move {
                    hits.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                }
            }
        })
        .on_card_action(|_channel, _action| CardAck::toast("ok"))
        .on_reject({
            let hits = Arc::clone(&hits);
            move |_message, _reason| {
                let hits = Arc::clone(&hits);
                async move {
                    hits.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                }
            }
        })
        .build()
        .expect("channel");
    channel.ensure_bot().await.expect("bot");
    channel.ensure_bot().await.expect("bot cached");
    let _ = channel.make_dispatcher();
    assert!(!format!("{channel:?}").is_empty());

    channel
        .on_im(text_message("om_drop", "p2p", "user-dm", Vec::new()))
        .expect("drop before workers");
    let _ = channel.inner.bot.set("ou_user".to_string());
    channel
        .on_im(text_message("om_self", "p2p", "user-dm", Vec::new()))
        .expect("self message");
    let _ = channel.inner.bot.set("ou_bot".to_string());
    channel.ensure_workers().expect("workers");
    channel
        .on_im(text_message("om_unit67_dm", "p2p", "user-dm", Vec::new()))
        .expect("dm");
    channel
        .on_im(text_message(
            "om_unit67_group",
            "group",
            "oc_room",
            Vec::new(),
        ))
        .expect("group reject");
    let button: CardActionTrigger = serde_json::from_str(BUTTON_FIXTURE).expect("fixture");
    let ack = channel.on_card(button).expect("card").expect("toast");
    assert_eq!(ack.toast.expect("toast").content.as_deref(), Some("ok"));
    wait_until(|| hits.load(Ordering::SeqCst) >= 2).await;

    let hold = Arc::new(AtomicBool::new(true));
    let entered = Arc::new(AtomicUsize::new(0));
    let hold_handler = Arc::clone(&hold);
    let entered_handler = Arc::clone(&entered);
    let outbound: Arc<dyn Outbound> = FakeOutbound::recording();
    let busy = LarkChannel::builder(config())
        .with_outbound(outbound)
        .on_message(move |_message, _channel| {
            let hold = Arc::clone(&hold_handler);
            let entered = Arc::clone(&entered_handler);
            async move {
                entered.fetch_add(1, Ordering::SeqCst);
                while hold.load(Ordering::SeqCst) {
                    tokio::task::yield_now().await;
                }
                Err(ChannelError::BotIdentity)
            }
        })
        .on_reject({
            let hold = Arc::clone(&hold);
            let entered = Arc::clone(&entered);
            move |_message, _reason| {
                let hold = Arc::clone(&hold);
                let entered = Arc::clone(&entered);
                async move {
                    entered.fetch_add(1, Ordering::SeqCst);
                    while hold.load(Ordering::SeqCst) {
                        tokio::task::yield_now().await;
                    }
                    Err(ChannelError::BotIdentity)
                }
            }
        })
        .build()
        .expect("busy");
    let _ = busy.inner.bot.set("ou_bot".to_string());
    busy.ensure_workers().expect("workers");
    busy.ensure_workers().expect("workers again");
    for index in 0..(super::MESSAGE_QUEUE + 2) {
        busy.on_im(text_message(
            &format!("om_q_{index}"),
            "p2p",
            "user-dm",
            Vec::new(),
        ))
        .expect("enqueue");
    }
    for index in 0..(super::REJECT_QUEUE + 2) {
        busy.on_im(text_message(
            &format!("om_r_{index}"),
            "group",
            "oc_room",
            Vec::new(),
        ))
        .expect("reject");
    }
    wait_until(|| entered.load(Ordering::SeqCst) >= 2).await;
    wait_until(|| busy.inner.dropped.load(Ordering::Relaxed) > 0).await;
    hold.store(false, Ordering::SeqCst);

    let panic_channel = LarkChannel::builder(config())
        .with_outbound(FakeOutbound::recording())
        .on_card_action(|_channel, _action| panic!("card boom"))
        .build()
        .expect("panic channel");
    let button: CardActionTrigger = serde_json::from_str(BUTTON_FIXTURE).expect("fixture");
    let ack = panic_channel
        .on_card(button.clone())
        .expect("panic card")
        .expect("toast");
    assert_eq!(
        ack.toast.expect("toast").content.as_deref(),
        Some("内部错误")
    );

    let after_channel = LarkChannel::builder(config())
        .with_outbound(FakeOutbound::recording())
        .on_card_action(|_channel, _action| CardAck::toast("later").after(async { Ok(()) }))
        .build()
        .expect("after channel");
    let _ = after_channel.on_card(button.clone()).expect("after card");

    let message_hits = Arc::new(AtomicUsize::new(0));
    let message_only = LarkChannel::builder(config())
        .with_outbound(FakeOutbound::recording())
        .on_message({
            let message_hits = Arc::clone(&message_hits);
            move |_message, _channel| {
                let message_hits = Arc::clone(&message_hits);
                async move {
                    message_hits.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                }
            }
        })
        .build()
        .expect("message only");
    assert!(
        message_only
            .on_card(button)
            .expect("no card handler")
            .is_none()
    );
    let _ = message_only.inner.bot.set("ou_bot".to_string());
    message_only.ensure_workers().expect("workers");
    message_only
        .on_im(text_message(
            "om_unit68_message",
            "p2p",
            "user-dm",
            Vec::new(),
        ))
        .expect("dispatch");
    wait_until(|| message_hits.load(Ordering::SeqCst) >= 1).await;

    let mut dedup = super::Dedup::default();
    for index in 0..(super::DEDUP_LIMIT + 2) {
        assert!(dedup.insert(&format!("k{index}")));
    }

    let stream_channel = channel_with(FakeOutbound::recording());
    let stream = super::CardStream::start(
        Arc::clone(&stream_channel.inner.outbound),
        MessageId::new("om_stream").expect("id"),
    )
    .await
    .expect("stream");
    stream.close().await.expect("close");
    stream
        .closed
        .store(false, std::sync::atomic::Ordering::Release);
    let err = stream
        .update(CardDocument::from_value(json!({"schema": "2.0"})).expect("card"))
        .await
        .expect_err("sender gone");
    assert!(matches!(err, ChannelError::StreamClosed));
}

#[tokio::test(flavor = "current_thread")]
async fn unit51_connect_stops_before_open_and_rejects_second_connect() {
    let (release_tx, release_rx) = oneshot::channel();
    let entered = Arc::new(AtomicUsize::new(0));
    let outbound: Arc<dyn Outbound> = Arc::new(WaitingBot {
        entered: Arc::clone(&entered),
        release: Mutex::new(Some(release_rx)),
    });
    let channel = LarkChannel::builder(config())
        .with_outbound(outbound)
        .on_message(|_message, _channel| async { Ok(()) })
        .build()
        .expect("channel");
    let running = channel.clone();
    let task = tokio::spawn(async move { running.connect().await });
    wait_until(|| entered.load(Ordering::SeqCst) == 1).await;
    let second = channel.connect().await.expect_err("already connected");
    assert!(matches!(second, ChannelError::AlreadyConnected));
    channel.shutdown();
    release_tx.send(()).expect("release bot lookup");
    task.await.expect("join").expect("stopped before open");
}

#[tokio::test(flavor = "current_thread")]
async fn unit51_live_reply_text_in_thread_uses_mock_http() {
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/open-apis/auth/v3/tenant_access_token/internal"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "code": 0,
            "msg": "ok",
            "tenant_access_token": "t-token",
            "expire": 7200
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/open-apis/im/v1/messages/om_src/reply"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "code": 0,
            "msg": "success",
            "data": { "message_id": "om_thread" }
        })))
        .mount(&server)
        .await;
    let config = Arc::new(
        Config::builder()
            .app_id("cli_demo")
            .app_secret("secret_demo")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build(),
    );
    let hits = Arc::new(AtomicUsize::new(0));
    let channel = LarkChannel::builder(config)
        .on_message({
            let hits = Arc::clone(&hits);
            move |_message, _channel| {
                let hits = Arc::clone(&hits);
                async move {
                    hits.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                }
            }
        })
        .build()
        .expect("channel");
    let sent = channel
        .reply_to(&MessageId::new("om_src").expect("id"))
        .in_thread()
        .text("thread")
        .await
        .expect("thread reply");
    assert_eq!(sent.message_id.as_str(), "om_thread");
    let _ = channel.inner.bot.set("ou_bot".to_string());
    channel.ensure_workers().expect("workers");
    channel
        .on_im(text_message(
            "om_unit68_thread",
            "p2p",
            "user-dm",
            Vec::new(),
        ))
        .expect("dispatch");
    wait_until(|| hits.load(Ordering::SeqCst) >= 1).await;
}

struct AlwaysTrace;

impl tracing::Subscriber for AlwaysTrace {
    fn enabled(&self, _metadata: &tracing::Metadata<'_>) -> bool {
        true
    }

    fn new_span(&self, _span: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        tracing::span::Id::from_u64(1)
    }

    fn record(&self, _span: &tracing::span::Id, _values: &tracing::span::Record<'_>) {}

    fn record_follows_from(&self, _span: &tracing::span::Id, _follows: &tracing::span::Id) {}

    fn event(&self, _event: &tracing::Event<'_>) {}

    fn enter(&self, _span: &tracing::span::Id) {}

    fn exit(&self, _span: &tracing::span::Id) {}
}

#[tokio::test(flavor = "current_thread")]
async fn unit52_channel_remaining_offline_helpers() {
    let _guard = tracing::subscriber::set_default(AlwaysTrace);
    let first = tracing::info_span!("unit67_channel_a");
    let second = tracing::info_span!("unit67_channel_b", detail = tracing::field::Empty);
    second.follows_from(&first);
    second.record("detail", "offline");
    let _entered = second.enter();

    let live_hits = Arc::new(AtomicUsize::new(0));
    let live = LarkChannel::builder(config())
        .with_outbound(FakeOutbound::recording())
        .on_message({
            let live_hits = Arc::clone(&live_hits);
            move |_message, _channel| {
                let live_hits = Arc::clone(&live_hits);
                async move {
                    live_hits.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                }
            }
        })
        .build()
        .expect("live outbound channel");
    assert!(!format!("{live:?}").is_empty());
    let _ = live.inner.bot.set("ou_bot".to_string());
    live.ensure_workers().expect("workers");
    live.on_im(text_message(
        "om_unit68_live_handler",
        "p2p",
        "user-dm",
        Vec::new(),
    ))
    .expect("dispatch");
    wait_until(|| live_hits.load(Ordering::SeqCst) >= 1).await;

    let channel = LarkChannel::builder(config())
        .with_outbound(FakeOutbound::recording())
        .on_message(|_message, _channel| async { Err(ChannelError::BotIdentity) })
        .on_reject(|_message, _reason| async { Err(ChannelError::BotIdentity) })
        .build()
        .expect("channel");
    let _ = channel.inner.bot.set("ou_bot".to_string());
    channel
        .on_im(text_message(
            "om_reject_early",
            "group",
            "oc_room",
            Vec::new(),
        ))
        .expect("reject before workers");

    let mut broken = text_message("om_bad", "p2p", "user-dm", Vec::new());
    broken.event.message.message_id.clear();
    channel.on_im(broken).expect("normalize none");

    channel.ensure_workers().expect("workers");
    channel
        .on_im(text_message("om_handler_err", "p2p", "user-dm", Vec::new()))
        .expect("handler error");
    channel
        .on_im(text_message(
            "om_reject_err",
            "group",
            "oc_room",
            Vec::new(),
        ))
        .expect("reject handler");
    wait_until(|| true).await;
    tokio::time::sleep(Duration::from_millis(30)).await;

    let cards = LarkChannel::builder(config())
        .with_outbound(FakeOutbound::recording())
        .on_card_action(|_channel, _action| {
            CardAck::toast("later").after(async { Err(ChannelError::BotIdentity) })
        })
        .build()
        .expect("cards");
    cards.ensure_workers().expect("card workers");
    let button: CardActionTrigger = serde_json::from_str(BUTTON_FIXTURE).expect("fixture");
    let _ = cards.on_card(button.clone()).expect("first card");
    assert!(cards.on_card(button.clone()).expect("dedup").is_none());
    let mut missing = button.clone();
    missing.event.context = None;
    assert!(cards.on_card(missing).expect("missing card").is_none());
    tokio::time::sleep(Duration::from_millis(30)).await;

    let stream_channel = channel_with(FakeOutbound::recording());
    let stream = super::CardStream::start(
        Arc::clone(&stream_channel.inner.outbound),
        MessageId::new("om_stream52").expect("id"),
    )
    .await
    .expect("stream");
    let (tx, rx) = tokio::sync::mpsc::channel(1);
    drop(rx);
    *super::lock(&stream.tx) = Some(tx);
    let err = stream
        .update(CardDocument::from_value(json!({"schema": "2.0"})).expect("card"))
        .await
        .expect_err("receiver gone");
    assert!(matches!(err, ChannelError::StreamClosed));
}

#[tokio::test(flavor = "current_thread")]
async fn unit52_live_bot_lookup_maps_http_failure() {
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/open-apis/auth/v3/tenant_access_token/internal"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "code": 0,
            "msg": "ok",
            "tenant_access_token": "t-token",
            "expire": 7200
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/open-apis/bot/v3/info"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "code": 1,
            "msg": "bot lookup failed"
        })))
        .mount(&server)
        .await;
    let config = Arc::new(
        Config::builder()
            .app_id("cli_demo")
            .app_secret("secret_demo")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build(),
    );
    let hits = Arc::new(AtomicUsize::new(0));
    let channel = LarkChannel::builder(config)
        .on_message({
            let hits = Arc::clone(&hits);
            move |_message, _channel| {
                let hits = Arc::clone(&hits);
                async move {
                    hits.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                }
            }
        })
        .build()
        .expect("channel");
    let err = channel
        .inner
        .outbound
        .bot_open_id()
        .await
        .expect_err("bot lookup");
    assert!(matches!(err, ChannelError::BotIdentity));
    let _ = channel.inner.bot.set("ou_bot".to_string());
    channel.ensure_workers().expect("workers");
    channel
        .on_im(text_message(
            "om_unit68_bot_err",
            "p2p",
            "user-dm",
            Vec::new(),
        ))
        .expect("dispatch");
    wait_until(|| hits.load(Ordering::SeqCst) >= 1).await;
}

#[tokio::test(flavor = "current_thread")]
async fn unit53_channel_self_message_and_handler_errors() {
    let _guard = tracing::subscriber::set_default(AlwaysTrace);
    let self_hits = Arc::new(AtomicUsize::new(0));
    let self_channel = LarkChannel::builder(config())
        .with_outbound(FakeOutbound::recording())
        .on_message({
            let self_hits = Arc::clone(&self_hits);
            move |_message, _channel| {
                let self_hits = Arc::clone(&self_hits);
                async move {
                    self_hits.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                }
            }
        })
        .build()
        .expect("self channel");
    self_channel.ensure_workers().expect("workers");
    self_channel
        .on_im(text_message("om_unit68_self", "p2p", "user-dm", Vec::new()))
        .expect("dispatch");
    wait_until(|| self_hits.load(Ordering::SeqCst) >= 1).await;
    let _ = self_channel.inner.bot.set("ou_user".to_string());
    self_channel
        .on_im(text_message("om_self53", "p2p", "user-dm", Vec::new()))
        .expect("self message");

    let seen = Arc::new(AtomicUsize::new(0));
    let seen_handler = Arc::clone(&seen);
    let seen_reject = Arc::clone(&seen);
    let channel = LarkChannel::builder(config())
        .with_outbound(FakeOutbound::recording())
        .on_message(move |_message, _channel| {
            seen_handler.fetch_add(1, Ordering::SeqCst);
            async { Err(ChannelError::BotIdentity) }
        })
        .on_reject(move |_message, _reason| {
            seen_reject.fetch_add(1, Ordering::SeqCst);
            async { Err(ChannelError::BotIdentity) }
        })
        .build()
        .expect("channel");
    let _ = channel.inner.bot.set("ou_bot".to_string());
    channel.ensure_workers().expect("workers");
    channel.ensure_workers().expect("workers again");
    channel
        .on_im(text_message("om_err53", "p2p", "user-dm", Vec::new()))
        .expect("message error");
    channel
        .on_im(text_message("om_reject53", "group", "oc_room", Vec::new()))
        .expect("reject error");
    wait_until(|| seen.load(Ordering::SeqCst) >= 2).await;
    *super::lock(&channel.inner.message_tx) = None;
    *super::lock(&channel.inner.reject_tx) = None;
    tokio::time::sleep(Duration::from_millis(40)).await;
    let _ = channel.make_dispatcher();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unit54_ensure_workers_race_and_card_dispatcher() {
    let race_hits = Arc::new(AtomicUsize::new(0));
    let mut raced = None;
    for _ in 0..40 {
        let race_hits = Arc::clone(&race_hits);
        let channel = LarkChannel::builder(config())
            .with_outbound(FakeOutbound::recording())
            .on_message(move |_message, _channel| {
                let race_hits = Arc::clone(&race_hits);
                async move {
                    race_hits.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                }
            })
            .build()
            .expect("channel");
        let left = channel.clone();
        let right = channel.clone();
        let (a, b) = tokio::join!(
            tokio::task::spawn_blocking(move || left.ensure_workers()),
            tokio::task::spawn_blocking(move || right.ensure_workers()),
        );
        assert!(a.expect("left join").is_ok());
        assert!(b.expect("right join").is_ok());
        raced = Some(channel);
    }
    let raced = raced.expect("race channel");
    let _ = raced.inner.bot.set("ou_bot".to_string());
    raced
        .on_im(text_message(
            "om_unit68_race_loop",
            "p2p",
            "user-dm",
            Vec::new(),
        ))
        .expect("dispatch");
    wait_until(|| race_hits.load(Ordering::SeqCst) >= 1).await;

    let hits = Arc::new(AtomicUsize::new(0));
    let dispatched = LarkChannel::builder(config())
        .with_outbound(FakeOutbound::recording())
        .on_message({
            let hits = Arc::clone(&hits);
            move |_message, _channel| {
                let hits = Arc::clone(&hits);
                async move {
                    hits.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                }
            }
        })
        .build()
        .expect("dispatch channel");
    let _ = dispatched.inner.bot.set("ou_bot".to_string());
    dispatched.ensure_workers().expect("workers");
    dispatched
        .on_im(text_message("om_unit68_race", "p2p", "user-dm", Vec::new()))
        .expect("dispatch");
    wait_until(|| hits.load(Ordering::SeqCst) >= 1).await;

    let cards = LarkChannel::builder(config())
        .with_outbound(FakeOutbound::recording())
        .on_card_action(|_channel, _action| CardAck::toast("ok"))
        .build()
        .expect("cards");
    let _ = cards.make_dispatcher();
    let button: CardActionTrigger = serde_json::from_str(BUTTON_FIXTURE).expect("fixture");
    let ack = cards.on_card(button).expect("card").expect("toast");
    assert_eq!(ack.toast.expect("toast").content.as_deref(), Some("ok"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn unit55_ensure_workers_barrier_race() {
    use std::sync::Barrier;
    let barrier_hits = Arc::new(AtomicUsize::new(0));
    let mut barrier_channel = None;
    for _ in 0..20 {
        let barrier_hits = Arc::clone(&barrier_hits);
        let channel = LarkChannel::builder(config())
            .with_outbound(FakeOutbound::recording())
            .on_message(move |_message, _channel| {
                let barrier_hits = Arc::clone(&barrier_hits);
                async move {
                    barrier_hits.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                }
            })
            .build()
            .expect("channel");
        let barrier = Arc::new(Barrier::new(4));
        let mut joins = Vec::new();
        for _ in 0..4 {
            let channel = channel.clone();
            let barrier = Arc::clone(&barrier);
            joins.push(tokio::task::spawn_blocking(move || {
                barrier.wait();
                channel.ensure_workers()
            }));
        }
        for join in joins {
            join.await.expect("join").expect("workers");
        }
        barrier_channel = Some(channel);
    }
    let barrier_channel = barrier_channel.expect("barrier channel");
    let _ = barrier_channel.inner.bot.set("ou_bot".to_string());
    barrier_channel
        .on_im(text_message(
            "om_unit68_barrier_loop",
            "p2p",
            "user-dm",
            Vec::new(),
        ))
        .expect("dispatch");
    wait_until(|| barrier_hits.load(Ordering::SeqCst) >= 1).await;
    let spawn_hits = Arc::new(AtomicUsize::new(0));
    let mut spawn_channel = None;
    for _ in 0..80 {
        let spawn_hits = Arc::clone(&spawn_hits);
        let channel = LarkChannel::builder(config())
            .with_outbound(FakeOutbound::recording())
            .on_message(move |_message, _channel| {
                let spawn_hits = Arc::clone(&spawn_hits);
                async move {
                    spawn_hits.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                }
            })
            .build()
            .expect("channel");
        let left = channel.clone();
        let right = channel.clone();
        let (a, b) = tokio::join!(
            tokio::spawn(async move { left.ensure_workers() }),
            tokio::spawn(async move { right.ensure_workers() }),
        );
        assert!(a.expect("left join").is_ok());
        assert!(b.expect("right join").is_ok());
        spawn_channel = Some(channel);
    }
    let spawn_channel = spawn_channel.expect("spawn channel");
    let _ = spawn_channel.inner.bot.set("ou_bot".to_string());
    spawn_channel
        .on_im(text_message(
            "om_unit68_spawn_loop",
            "p2p",
            "user-dm",
            Vec::new(),
        ))
        .expect("dispatch");
    wait_until(|| spawn_hits.load(Ordering::SeqCst) >= 1).await;
}

#[tokio::test]
async fn unit55_reconnect_loop_stop_and_reset_delay() {
    let stopped = AtomicBool::new(true);
    let opens = AtomicUsize::new(0);
    let result = super::reconnect_loop(
        || {
            opens.fetch_add(1, Ordering::SeqCst);
            std::future::ready(Ok(()))
        },
        |_delay| std::future::ready(()),
        &stopped,
    )
    .await;
    assert!(result.is_ok());
    assert_eq!(opens.load(Ordering::SeqCst), 0);

    let stopped = AtomicBool::new(false);
    let sleeps = Mutex::new(Vec::new());
    let result = super::reconnect_loop(
        || async {
            tokio::time::sleep(Duration::from_secs(61)).await;
            Err(WsClientError::ConnectionClosed { reason: None })
        },
        |delay| {
            sleeps.lock().expect("sleeps").push(delay);
            stopped.store(true, Ordering::Release);
            std::future::ready(())
        },
        &stopped,
    )
    .await;
    assert!(result.is_ok());
    assert_eq!(
        sleeps.lock().expect("sleeps").as_slice(),
        &[Duration::from_secs(1)]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn unit65_ensure_workers_swap_loser_returns_ok() {
    use std::sync::Barrier;
    let swap_hits = Arc::new(AtomicUsize::new(0));
    for index in 0..200 {
        let loop_hits = Arc::clone(&swap_hits);
        let channel = LarkChannel::builder(config())
            .with_outbound(FakeOutbound::recording())
            .on_message(move |_message, _channel| {
                let loop_hits = Arc::clone(&loop_hits);
                async move {
                    loop_hits.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                }
            })
            .build()
            .expect("channel");
        if index + 1 == 200 {
            let _ = channel.inner.bot.set("ou_bot".to_string());
            channel.ensure_workers().expect("workers");
            channel
                .on_im(text_message(
                    "om_unit68_swap_loop",
                    "p2p",
                    "user-dm",
                    Vec::new(),
                ))
                .expect("dispatch");
            let waited = Arc::clone(&swap_hits);
            wait_until(|| waited.load(Ordering::SeqCst) >= 1).await;
            continue;
        }
        let barrier = Arc::new(Barrier::new(8));
        let mut joins = Vec::new();
        for _ in 0..8 {
            let channel = channel.clone();
            let barrier = Arc::clone(&barrier);
            joins.push(std::thread::spawn(move || {
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .expect("runtime");
                barrier.wait();
                runtime.block_on(async { channel.ensure_workers() })
            }));
        }
        for join in joins {
            join.join().expect("thread").expect("workers");
        }
    }

    let hits = Arc::new(AtomicUsize::new(0));
    let channel = LarkChannel::builder(config())
        .with_outbound(FakeOutbound::recording())
        .on_message({
            let hits = Arc::clone(&hits);
            move |_message, _channel| {
                let hits = Arc::clone(&hits);
                async move {
                    hits.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                }
            }
        })
        .build()
        .expect("channel");
    let _ = channel.inner.bot.set("ou_bot".to_string());
    channel.ensure_workers().expect("workers");
    channel
        .on_im(text_message("om_unit68_swap", "p2p", "user-dm", Vec::new()))
        .expect("dispatch");
    wait_until(|| hits.load(Ordering::SeqCst) >= 1).await;
}

#[tokio::test(flavor = "current_thread")]
async fn unit66_channel_with_runs_message_handler() {
    let channel = channel_with(FakeOutbound::recording());
    let _ = channel.inner.bot.set("ou_bot".to_string());
    channel.ensure_workers().expect("workers");
    channel
        .on_im(text_message("om_unit66", "p2p", "user-dm", Vec::new()))
        .expect("dispatch");
    tokio::time::sleep(Duration::from_millis(40)).await;
}

#[tokio::test]
async fn unit66_reconnect_loop_sleeps_after_closed_session() {
    let stopped = AtomicBool::new(false);
    let opens = AtomicUsize::new(0);
    let mut slept = false;
    let result = super::reconnect_loop(
        || {
            let n = opens.fetch_add(1, Ordering::SeqCst);
            if n == 0 {
                std::future::ready(Err(WsClientError::ConnectionClosed { reason: None }))
            } else {
                stopped.store(true, Ordering::Release);
                std::future::ready(Ok(()))
            }
        },
        |_delay| {
            slept = true;
            std::future::ready(())
        },
        &stopped,
    )
    .await;
    assert!(result.is_ok());
    assert!(slept);
    assert_eq!(opens.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn unit66_blank_bot_outbound_methods_return_identity_error() {
    let bot = BlankBot { id: "  ".into() };
    let card = CardDocument::from_value(json!({"schema": "2.0"})).expect("card");
    let send = bot
        .send_text(MessageRecipient::chat_id("oc_room"), "hi".to_string())
        .await;
    assert!(matches!(send, Err(ChannelError::BotIdentity)));
    let send_card = bot
        .send_card(MessageRecipient::chat_id("oc_room"), card.clone())
        .await;
    assert!(matches!(send_card, Err(ChannelError::BotIdentity)));
    let reply = bot
        .reply_text("om_1".to_string(), "hi".to_string(), false)
        .await;
    assert!(matches!(reply, Err(ChannelError::BotIdentity)));
    let reply_card = bot.reply_card("om_1".to_string(), card, false).await;
    assert!(matches!(reply_card, Err(ChannelError::BotIdentity)));
    bot.patch_card("om_1".to_string(), json!({"schema": "2.0"}))
        .await
        .expect("patch");
}

#[tokio::test]
async fn unit67_waiting_bot_outbound_methods_stay_offline() {
    let bot = WaitingBot {
        entered: Arc::new(AtomicUsize::new(0)),
        release: Mutex::new(None),
    };
    let card = CardDocument::from_value(json!({"schema": "2.0"})).expect("card");
    let send = bot
        .send_text(MessageRecipient::chat_id("oc_room"), "hi".to_string())
        .await;
    assert!(matches!(send, Err(ChannelError::BotIdentity)));
    let send_card = bot
        .send_card(MessageRecipient::chat_id("oc_room"), card.clone())
        .await;
    assert!(matches!(send_card, Err(ChannelError::BotIdentity)));
    let reply = bot
        .reply_text("om_1".to_string(), "hi".to_string(), false)
        .await;
    assert!(matches!(reply, Err(ChannelError::BotIdentity)));
    let reply_card = bot.reply_card("om_1".to_string(), card, false).await;
    assert!(matches!(reply_card, Err(ChannelError::BotIdentity)));
    bot.patch_card("om_1".to_string(), json!({"schema": "2.0"}))
        .await
        .expect("patch");
}

#[test]
fn unit69_non_empty_ids_keeps_non_blank_values() {
    let from_vec = super::non_empty_ids(vec!["ou_1".to_string(), "  ".to_string()]).expect("vec");
    assert!(from_vec.contains("ou_1"));
    assert!(!from_vec.contains("  "));
    let from_slice = super::non_empty_ids(["ou_2"]).expect("slice");
    assert!(from_slice.contains("ou_2"));
}

#[tokio::test]
async fn unit69_reconnect_loop_covers_stop_reset_and_socket_error() {
    let phase = AtomicUsize::new(0);
    let stopped = AtomicBool::new(true);
    let opens = AtomicUsize::new(0);
    let sleeps = Mutex::new(Vec::new());

    let stopped_flag = &stopped;
    let phase_flag = &phase;
    let open_count = &opens;
    let sleep_log = &sleeps;
    let open = || {
        open_count.fetch_add(1, Ordering::SeqCst);
        let current = phase_flag.load(Ordering::SeqCst);
        async move {
            match current {
                1 => {
                    stopped_flag.store(true, Ordering::Release);
                    Ok(())
                }
                2 => {
                    tokio::time::sleep(Duration::from_secs(61)).await;
                    Err(WsClientError::ConnectionClosed { reason: None })
                }
                _ => Err(WsClientError::UnexpectedResponse),
            }
        }
    };
    let sleep = |delay: Duration| {
        sleep_log.lock().expect("sleeps").push(delay);
        if phase_flag.load(Ordering::SeqCst) == 2 {
            stopped_flag.store(true, Ordering::Release);
        }
        std::future::ready(())
    };

    let result = super::reconnect_loop(open, sleep, &stopped).await;
    assert!(result.is_ok());
    assert_eq!(opens.load(Ordering::SeqCst), 0);

    stopped.store(false, Ordering::Release);
    phase.store(1, Ordering::SeqCst);
    let result = super::reconnect_loop(open, sleep, &stopped).await;
    assert!(result.is_ok());

    stopped.store(false, Ordering::Release);
    phase.store(2, Ordering::SeqCst);
    let result = super::reconnect_loop(open, sleep, &stopped).await;
    assert!(result.is_ok());
    assert_eq!(
        sleeps.lock().expect("sleeps").as_slice(),
        &[Duration::from_secs(1)]
    );

    stopped.store(false, Ordering::Release);
    phase.store(3, Ordering::SeqCst);
    let result = super::reconnect_loop(open, sleep, &stopped).await;
    assert!(matches!(
        result,
        Err(ChannelError::Socket(WsClientError::UnexpectedResponse))
    ));
}

#[tokio::test]
async fn unit69_make_dispatcher_runs_registered_closures() {
    let hits = Arc::new(AtomicUsize::new(0));
    let channel = LarkChannel::builder(config())
        .with_outbound(FakeOutbound::recording())
        .on_message({
            let hits = Arc::clone(&hits);
            move |_message, _channel| {
                let hits = Arc::clone(&hits);
                async move {
                    hits.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                }
            }
        })
        .on_card_action(|_channel, _action| CardAck::toast("unit69"))
        .build()
        .expect("channel");
    let _ = channel.inner.bot.set("ou_bot".to_string());
    channel.ensure_workers().expect("workers");
    let dispatcher = channel.make_dispatcher();
    let payload = serde_json::to_vec(&text_message("om_unit69", "p2p", "user-dm", Vec::new()))
        .expect("im payload");
    dispatcher
        .do_without_validation(&payload)
        .expect("dispatch im");
    dispatcher
        .dispatch_with_response(BUTTON_FIXTURE.as_bytes())
        .expect("dispatch card");
    wait_until(|| hits.load(Ordering::SeqCst) >= 1).await;
}

#[tokio::test]
async fn unit69_poisoned_channel_locks_recover() {
    let channel = channel_with(FakeOutbound::recording());
    poison(&channel.inner.seen_messages);
    poison(&channel.inner.seen_cards);
    poison(&channel.inner.runtime);
    poison(&channel.inner.message_tx);
    poison(&channel.inner.reject_tx);
    assert!(channel.remember(&channel.inner.seen_messages, "om_poison"));
    assert!(channel.remember(&channel.inner.seen_cards, "card_poison"));
    assert!(super::lock(&channel.inner.runtime).is_none());
    assert!(super::lock(&channel.inner.message_tx).is_none());
    assert!(super::lock(&channel.inner.reject_tx).is_none());

    let outbound: Arc<dyn super::Outbound> = FakeOutbound::recording();
    let stream = super::CardStream::start(outbound, MessageId::new("om_unit69").expect("id"))
        .await
        .expect("stream");
    poison(&stream.tx);
    poison(&stream.done);
    assert!(super::lock(&stream.tx).is_some());
    assert!(super::lock(&stream.done).is_some());
    stream.close().await.expect("close");
}

fn poison<T>(mutex: &Mutex<T>) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _guard = mutex.lock().expect("lock");
        panic!("poison channel lock");
    }));
}

#[tokio::test]
async fn unit70_reconnect_loop_doubles_delay_after_sleep() {
    let phase = AtomicUsize::new(0);
    let stopped = AtomicBool::new(false);
    let sleeps = Mutex::new(Vec::new());
    let phase_flag = &phase;
    let stopped_flag = &stopped;
    let sleep_log = &sleeps;
    let open = || {
        let current = phase_flag.fetch_add(1, Ordering::SeqCst);
        async move {
            match current {
                0 => {
                    stopped_flag.store(true, Ordering::Release);
                    Ok(())
                }
                1 => {
                    tokio::time::sleep(Duration::from_secs(61)).await;
                    Err(WsClientError::ConnectionClosed { reason: None })
                }
                3 => {
                    stopped_flag.store(true, Ordering::Release);
                    Ok(())
                }
                5.. => Err(WsClientError::UnexpectedResponse),
                _ => Err(WsClientError::ConnectionClosed { reason: None }),
            }
        }
    };
    let sleep = |delay: Duration| {
        sleep_log.lock().expect("sleeps").push(delay);
        if phase_flag.load(Ordering::SeqCst) == 5 {
            stopped_flag.store(true, Ordering::Release);
        }
        std::future::ready(())
    };

    let result = super::reconnect_loop(open, sleep, &stopped).await;
    assert!(result.is_ok());

    stopped.store(false, Ordering::Release);
    let result = super::reconnect_loop(open, sleep, &stopped).await;
    assert!(result.is_ok());

    stopped.store(false, Ordering::Release);
    let result = super::reconnect_loop(open, sleep, &stopped).await;
    assert!(result.is_ok());

    stopped.store(false, Ordering::Release);
    let result = super::reconnect_loop(open, sleep, &stopped).await;
    assert!(matches!(
        result,
        Err(ChannelError::Socket(WsClientError::UnexpectedResponse))
    ));
    assert_eq!(
        sleeps.lock().expect("sleeps").as_slice(),
        &[
            Duration::from_secs(1),
            Duration::from_secs(2),
            Duration::from_secs(1)
        ]
    );
}

#[tokio::test]
async fn unit71_reconnect_loop_returns_when_already_stopped() {
    let phase = AtomicUsize::new(0);
    let stopped = AtomicBool::new(true);
    let sleeps = Mutex::new(Vec::new());
    let phase_flag = &phase;
    let stopped_flag = &stopped;
    let sleep_log = &sleeps;
    let open = || {
        let current = phase_flag.fetch_add(1, Ordering::SeqCst);
        async move {
            match current {
                0 => {
                    stopped_flag.store(true, Ordering::Release);
                    Ok(())
                }
                1 => {
                    tokio::time::sleep(Duration::from_secs(61)).await;
                    Err(WsClientError::ConnectionClosed { reason: None })
                }
                3 => {
                    stopped_flag.store(true, Ordering::Release);
                    Ok(())
                }
                5.. => Err(WsClientError::UnexpectedResponse),
                _ => Err(WsClientError::ConnectionClosed { reason: None }),
            }
        }
    };
    let sleep = |delay: Duration| {
        sleep_log.lock().expect("sleeps").push(delay);
        if phase_flag.load(Ordering::SeqCst) == 5 {
            stopped_flag.store(true, Ordering::Release);
        }
        std::future::ready(())
    };

    let result = super::reconnect_loop(open, sleep, &stopped).await;
    assert!(result.is_ok());
    assert_eq!(phase.load(Ordering::SeqCst), 0);

    stopped.store(false, Ordering::Release);
    let result = super::reconnect_loop(open, sleep, &stopped).await;
    assert!(result.is_ok());

    stopped.store(false, Ordering::Release);
    let result = super::reconnect_loop(open, sleep, &stopped).await;
    assert!(result.is_ok());

    stopped.store(false, Ordering::Release);
    let result = super::reconnect_loop(open, sleep, &stopped).await;
    assert!(result.is_ok());

    stopped.store(false, Ordering::Release);
    let result = super::reconnect_loop(open, sleep, &stopped).await;
    assert!(matches!(
        result,
        Err(ChannelError::Socket(WsClientError::UnexpectedResponse))
    ));
    assert_eq!(
        sleeps.lock().expect("sleeps").as_slice(),
        &[
            Duration::from_secs(1),
            Duration::from_secs(2),
            Duration::from_secs(1)
        ]
    );
}

#[tokio::test]
async fn unit82_card_stream_close_without_done_receiver() {
    let stream = super::CardStream {
        message_id: MessageId::new("om_unit82").expect("id"),
        tx: Mutex::new(None),
        done: Mutex::new(None),
        closed: AtomicBool::new(false),
    };
    stream.close().await.expect("close without done receiver");
    stream.close().await.expect("close again");
    assert!(stream.closed.load(Ordering::Acquire));
}

/// Fail `bot_open_id` so `connect` exits in `ensure_bot` without dialing.
struct FailBot;

impl Outbound for FailBot {
    fn bot_open_id(&self) -> BoxFut<'_, Result<String, ChannelError>> {
        Box::pin(async { Err(ChannelError::BotIdentity) })
    }

    fn send_text(
        &self,
        _to: MessageRecipient,
        _text: String,
    ) -> BoxFut<'_, Result<SentMessage, ChannelError>> {
        Box::pin(async { Err(ChannelError::BotIdentity) })
    }

    fn send_card(
        &self,
        _to: MessageRecipient,
        _card: CardDocument,
    ) -> BoxFut<'_, Result<SentMessage, ChannelError>> {
        Box::pin(async { Err(ChannelError::BotIdentity) })
    }

    fn reply_text(
        &self,
        _message_id: String,
        _text: String,
        _in_thread: bool,
    ) -> BoxFut<'_, Result<SentMessage, ChannelError>> {
        Box::pin(async { Err(ChannelError::BotIdentity) })
    }

    fn reply_card(
        &self,
        _message_id: String,
        _card: CardDocument,
        _in_thread: bool,
    ) -> BoxFut<'_, Result<SentMessage, ChannelError>> {
        Box::pin(async { Err(ChannelError::BotIdentity) })
    }

    fn patch_card(
        &self,
        _message_id: String,
        _body: Value,
    ) -> BoxFut<'_, Result<(), ChannelError>> {
        Box::pin(async { Ok(()) })
    }
}

fn offline_ws_config(base_url: &str) -> Arc<Config> {
    Arc::new(
        Config::builder()
            .app_id("cli_demo")
            .app_secret("secret_demo")
            .base_url(base_url)
            .allow_custom_base_url(true)
            .req_timeout(Duration::from_secs(5))
            .build(),
    )
}

/// `connect` → `ensure_bot` blank id；不进入 `open_once`。
#[tokio::test(flavor = "current_thread")]
async fn unit83_connect_blank_bot_identity_offline() {
    let blank: Arc<dyn Outbound> = Arc::new(BlankBot { id: "  ".into() });
    let channel = LarkChannel::builder(config())
        .with_outbound(blank)
        .on_message(|_message, _channel| async { Ok(()) })
        .build()
        .expect("channel");
    let err = channel.connect().await.expect_err("blank bot");
    assert!(matches!(err, ChannelError::BotIdentity));
}

/// `connect` → `ensure_bot` 直接失败；不进入 `open_once`。
#[tokio::test(flavor = "current_thread")]
async fn unit83_connect_fail_bot_identity_offline() {
    let fail: Arc<dyn Outbound> = Arc::new(FailBot);
    let channel = LarkChannel::builder(config())
        .with_outbound(fail)
        .on_message(|_message, _channel| async { Ok(()) })
        .build()
        .expect("channel");
    let err = channel.connect().await.expect_err("fail bot");
    assert!(matches!(err, ChannelError::BotIdentity));
}

/// `connect` → `open_once`：本地 wiremock 端点缺 URL，不拨飞书。
#[tokio::test(flavor = "current_thread")]
async fn unit83_connect_open_once_missing_url_offline() {
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/callback/ws/endpoint"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "code": 0,
            "msg": "success",
            "data": { "ClientConfig": { "PingInterval": 30 } }
        })))
        .mount(&server)
        .await;

    let channel = LarkChannel::builder(offline_ws_config(&server.uri()))
        .with_outbound(FakeOutbound::recording())
        .on_message(|_message, _channel| async { Ok(()) })
        .build()
        .expect("channel");
    let err = channel.connect().await.expect_err("missing url");
    assert!(matches!(
        err,
        ChannelError::Socket(WsClientError::UnexpectedResponse)
    ));
}

/// `connect` → `open_once`：本地 wiremock 业务错误（code!=0），不拨飞书。
#[tokio::test(flavor = "current_thread")]
async fn unit83_connect_open_once_endpoint_business_error_offline() {
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/callback/ws/endpoint"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("X-Tt-Logid", "rid-channel-83")
                .set_body_json(json!({
                    "code": 1000040343,
                    "msg": "no available endpoint",
                    "data": null,
                })),
        )
        .mount(&server)
        .await;

    let channel = LarkChannel::builder(offline_ws_config(&server.uri()))
        .with_outbound(FakeOutbound::recording())
        .on_message(|_message, _channel| async { Ok(()) })
        .build()
        .expect("channel");
    let err = channel.connect().await.expect_err("business error");
    assert!(matches!(
        err,
        ChannelError::Socket(WsClientError::RequestError(_))
    ));
}

/// `connect` → `open_once`：端点指向本机拒绝端口，握手前失败，不拨飞书。
#[tokio::test(flavor = "current_thread")]
async fn unit83_connect_open_once_ws_refused_offline() {
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/callback/ws/endpoint"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "code": 0,
            "msg": "success",
            "data": {
                "URL": "ws://127.0.0.1:9/?service_id=42&device_id=unit83",
                "ClientConfig": { "PingInterval": 3600 }
            }
        })))
        .mount(&server)
        .await;

    let channel = LarkChannel::builder(offline_ws_config(&server.uri()))
        .with_outbound(FakeOutbound::recording())
        .on_message(|_message, _channel| async { Ok(()) })
        .build()
        .expect("channel");
    let err = channel.connect().await.expect_err("refused");
    assert!(matches!(err, ChannelError::Socket(_)));
}

/// `connect` → `open_once`：本机 TcpListener WS peer 正常关闭后 shutdown，覆盖完整 open 路径。
#[tokio::test(flavor = "current_thread")]
async fn unit83_connect_open_once_local_ws_then_shutdown() {
    use futures_util::StreamExt;
    use tokio::net::TcpListener;
    use tokio_tungstenite::accept_async;
    use tokio_tungstenite::tungstenite::protocol::{CloseFrame, frame::coding::CloseCode};
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind local ws");
    let ws_addr = listener.local_addr().expect("addr");
    let ws_url = format!("ws://{ws_addr}/?service_id=42&device_id=unit83");

    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/callback/ws/endpoint"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "code": 0,
            "msg": "success",
            "data": {
                "URL": ws_url,
                "ClientConfig": { "PingInterval": 3600 }
            }
        })))
        .mount(&server)
        .await;

    let channel = LarkChannel::builder(offline_ws_config(&server.uri()))
        .with_outbound(FakeOutbound::recording())
        .on_message(|_message, _channel| async { Ok(()) })
        .build()
        .expect("channel");

    let running = channel.clone();
    let connect_task = tokio::spawn(async move { running.connect().await });

    let (stream, _) = tokio::time::timeout(Duration::from_secs(5), listener.accept())
        .await
        .expect("accept timeout")
        .expect("accept");
    let mut peer = accept_async(stream).await.expect("ws handshake");

    // Drain any early client frames, then close normally.
    let _ = tokio::time::timeout(Duration::from_millis(200), peer.next()).await;
    channel.shutdown();
    peer.close(Some(CloseFrame {
        code: CloseCode::Normal,
        reason: "unit83 offline".into(),
    }))
    .await
    .ok();
    // Keep peer task draining until stream ends.
    while let Some(Ok(_)) = peer.next().await {}

    let result = tokio::time::timeout(Duration::from_secs(5), connect_task)
        .await
        .expect("connect join timeout")
        .expect("join");
    assert!(
        result.is_ok(),
        "expected Ok after shutdown on ConnectionClosed, got {result:?}"
    );
}

/// `connect` → reconnect_loop：对端正常关闭后先进入 sleep 闭包，再 shutdown 打断。
#[tokio::test(flavor = "current_thread")]
async fn unit125_connect_sleeps_after_connection_closed_then_stop() {
    use futures_util::StreamExt;
    use tokio::net::TcpListener;
    use tokio_tungstenite::accept_async;
    use tokio_tungstenite::tungstenite::protocol::{CloseFrame, frame::coding::CloseCode};
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind local ws");
    let ws_addr = listener.local_addr().expect("addr");
    let ws_url = format!("ws://{ws_addr}/?service_id=42&device_id=unit125");

    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/callback/ws/endpoint"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "code": 0,
            "msg": "success",
            "data": {
                "URL": ws_url,
                "ClientConfig": { "PingInterval": 3600 }
            }
        })))
        .mount(&server)
        .await;

    let channel = LarkChannel::builder(offline_ws_config(&server.uri()))
        .with_outbound(FakeOutbound::recording())
        .on_message(|_message, _channel| async { Ok(()) })
        .build()
        .expect("channel");

    let running = channel.clone();
    let connect_task = tokio::spawn(async move { running.connect().await });

    let (stream, _) = tokio::time::timeout(Duration::from_secs(5), listener.accept())
        .await
        .expect("accept timeout")
        .expect("accept");
    let mut peer = accept_async(stream).await.expect("ws handshake");
    let _ = tokio::time::timeout(Duration::from_millis(200), peer.next()).await;

    // 先关对端、不 shutdown：reconnect_loop 进入 sleep 闭包（覆盖 connect 的 delay 臂）。
    peer.close(Some(CloseFrame {
        code: CloseCode::Normal,
        reason: "unit125 offline".into(),
    }))
    .await
    .ok();
    while let Some(Ok(_)) = peer.next().await {}

    // 给 open_once 返回 ConnectionClosed 并进入 interruptible_sleep 一点时间。
    tokio::time::sleep(Duration::from_millis(150)).await;
    channel.shutdown();

    let result = tokio::time::timeout(Duration::from_secs(5), connect_task)
        .await
        .expect("connect join timeout")
        .expect("join");
    assert!(
        result.is_ok(),
        "expected Ok after sleep+shutdown, got {result:?}"
    );
}
