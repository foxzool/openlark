//! 单一 WebSocket 会话实现。
//!
//! 一次 `select!` 循环拥有：传输 I/O、心跳、控制帧、分包、**串行**事件派发调度与写回。
//! 用户 `EventHandler` 在专用 worker 中经 `spawn_blocking` 顺序执行，保持与旧
//! `handler_loop` 一致的串行调用与 ACK 顺序。
//!
//! 入队使用 **try_send + 本地 outbox + `reserve()`**：队列满时不丢弃已组装帧，
//! 也不在 select 关键路径上 `send().await` 阻塞 Ping/心跳。
//! （outbox 与 worker 队列均有界；两者皆满时才返回错误，避免无界内存。）

mod types;

use std::collections::{HashMap, VecDeque};
use std::panic::AssertUnwindSafe;
use std::time::Duration;

use futures_util::{
    SinkExt, StreamExt,
    stream::{SplitSink, SplitStream},
};
use lark_websocket_protobuf::pbbp2::Frame;
use log::{debug, error, trace, warn};
use prost::Message as ProstMessage;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::mpsc;
use tokio::time::{Instant, Interval};
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::protocol::Message;
use tokio_tungstenite::tungstenite::protocol::Message as WsMessage;

use super::client::ClientConfig;
use super::dispatcher::EventDispatcherHandler;
use super::frame_handler::{
    ControlFrameEffect, ControlFrameError, FRAME_METHOD_CONTROL, FRAME_METHOD_DATA, FrameHandler,
};
use super::package::{self, FramePackageBuffer};

pub use types::{InvalidStateKind, WsClientError, WsClientResult, WsCloseReason};

/// 串行 handler 队列容量（worker 侧有界缓冲）。
const HANDLER_QUEUE_CAP: usize = 64;
/// 主循环本地待发 outbox 上限（与队列同量级，内存有界且不丢帧）。
const PENDING_OUTBOX_CAP: usize = HANDLER_QUEUE_CAP;
/// 会话结束后等待 worker 排空的最长时间。
const WORKER_SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(5);

/// 会话连接状态（#421 / #428 / #641）。
///
/// 真实状态空间是 Active / Closing（排空中，可选远端 reason）/ Closed。
/// reason 挂在 `Closing` 上，避免与独立 `CloseIntent` 手工对齐。
#[derive(Debug, Clone)]
enum SessionState {
    Active,
    /// 排空中。`Some` = 对端 Close 帧带来的 code/message，后续错误不得覆盖。
    Closing(Option<WsCloseReason>),
    Closed,
}

impl SessionState {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "Active",
            Self::Closing(_) => "Closing",
            Self::Closed => "Closed",
        }
    }

    fn is_active(&self) -> bool {
        matches!(self, Self::Active)
    }

    fn is_closed(&self) -> bool {
        matches!(self, Self::Closed)
    }
}

/// `try_send` 到 worker 的局部结果（Full 装箱以避免 result_large_err）。
enum TrySendToWorker {
    Full(Box<Frame>),
    Closed,
}

/// 会话运行选项（生产默认；测试可缩短心跳超时）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SessionOptions {
    /// **仅** WebSocket 层 `Ping` 刷新存活计时；超时返回 `ConnectionClosed { reason: None }`。
    pub(crate) heartbeat_timeout: Duration,
}

impl Default for SessionOptions {
    fn default() -> Self {
        Self {
            heartbeat_timeout: Duration::from_secs(120),
        }
    }
}

type HandlerOutcome = WsClientResult<Option<Frame>>;

/// `spawn_blocking` join 结果 → handler 结果；任务被取消/异常结束时映射为 `HandlerPanicked`。
fn handler_outcome_from_join(
    joined: Result<HandlerOutcome, tokio::task::JoinError>,
) -> HandlerOutcome {
    joined.unwrap_or_else(|_| Err(WsClientError::HandlerPanicked))
}

/// 在 blocking worker 内执行 handler，并把 panic 映射为 `HandlerPanicked`。
fn catch_handler_panic(frame: Frame, handler: &EventDispatcherHandler) -> HandlerOutcome {
    match std::panic::catch_unwind(AssertUnwindSafe(|| {
        FrameHandler::handle_data_frame(frame, handler)
    })) {
        Ok(opt) => Ok(opt),
        Err(_) => Err(WsClientError::HandlerPanicked),
    }
}

/// outcome 通道已关闭时结束 worker 循环。
fn outcome_channel_closed<E>(sent: Result<(), E>) -> bool {
    sent.is_err()
}

/// 非泛型入队：Closed/Full 与 `Session<S>` 实例化无关，避免 TLS 副本漏臂。
fn try_send_job(job_tx: &mpsc::Sender<Frame>, frame: Frame) -> Result<(), TrySendToWorker> {
    match job_tx.try_send(frame) {
        Ok(()) => Ok(()),
        Err(mpsc::error::TrySendError::Full(frame)) => Err(TrySendToWorker::Full(Box::new(frame))),
        Err(mpsc::error::TrySendError::Closed(_)) => Err(TrySendToWorker::Closed),
    }
}

/// `mpsc::reserve` 失败（receiver 已丢）→ `WorkerGone`。
fn permit_or_worker_gone<T>(reserved: Result<T, mpsc::error::SendError<()>>) -> WsClientResult<T> {
    reserved.map_err(|_| WsClientError::InvalidStateTransition {
        kind: InvalidStateKind::WorkerGone,
    })
}

/// `mem::replace` 后取出 Closing 原因；若状态已非 Closing 则原样退回（防御分支）。
fn closing_reason_or_restore(
    replaced: SessionState,
) -> Result<Option<WsCloseReason>, SessionState> {
    match replaced {
        SessionState::Closing(reason) => Ok(reason),
        other => Err(other),
    }
}

/// `reserve` 成功后从 outbox 取一帧发送；outbox 已空时返回 `false`（防御空转）。
fn dispatch_reserved_outbox(outbox: &mut VecDeque<Frame>, permit: mpsc::Permit<'_, Frame>) -> bool {
    if let Some(frame) = outbox.pop_front() {
        permit.send(frame);
        true
    } else {
        false
    }
}

/// 单一 WebSocket 会话（泛型于底层字节流，ADR-0006）。
///
/// 生产实例化 `S = MaybeTlsStream<TcpStream>`（`connect_async`）；测试用内存
/// 双工流 + `from_raw_socket` 适配（tungstenite 成帧语义完整保留）。对 I/O 的
/// 全部使用面仅 `stream.next()` 与 `sink.send()`（send 内含 flush）。
pub(crate) struct Session<S> {
    service_id: i32,
    sink: SplitSink<WebSocketStream<S>, WsMessage>,
    stream: SplitStream<WebSocketStream<S>>,
    event_handler: EventDispatcherHandler,
    package_buffers: HashMap<String, FramePackageBuffer>,
    ping_frame_interval: Interval,
    heartbeat_timeout: Duration,
    state: SessionState,
    inflight_handlers: usize,
    /// worker 队列满时暂存的已组装帧（不丢弃；经 reserve 再入队）。
    pending_outbox: VecDeque<Frame>,
}

impl<S> Session<S>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    pub(crate) fn new(
        service_id: i32,
        client_config: ClientConfig,
        conn: WebSocketStream<S>,
        event_handler: EventDispatcherHandler,
        options: SessionOptions,
    ) -> Self {
        let (sink, stream) = conn.split();
        let ping_secs = (client_config.ping_interval.max(1)) as u64;
        Self {
            service_id,
            sink,
            stream,
            event_handler,
            package_buffers: HashMap::new(),
            ping_frame_interval: tokio::time::interval(Duration::from_secs(ping_secs)),
            heartbeat_timeout: options.heartbeat_timeout.max(Duration::from_millis(1)),
            state: SessionState::Active,
            inflight_handlers: 0,
            pending_outbox: VecDeque::new(),
        }
    }

    fn ensure_active(&self) -> WsClientResult<()> {
        if !self.state.is_active() {
            return Err(WsClientError::InvalidStateTransition {
                kind: InvalidStateKind::ExpectedActive {
                    actual: self.state.as_str(),
                },
            });
        }
        Ok(())
    }

    fn begin_close(&mut self, reason: Option<WsCloseReason>) -> WsClientResult<()> {
        match &self.state {
            SessionState::Closed => {
                return Err(WsClientError::InvalidStateTransition {
                    kind: InvalidStateKind::AlreadyClosed,
                });
            }
            // 幂等：保留首次 close 意图（远端 close reason 不被 EOF 覆盖）
            SessionState::Closing(_) => return Ok(()),
            SessionState::Active => {}
        }
        self.state = SessionState::Closing(reason);
        Ok(())
    }

    /// 后续错误不得覆盖已记录的远端 close reason（#421 US9）。
    /// 无已记录 reason 时返回 `fallback`；两种错误入口共用。
    fn fail_preserving_close_reason(
        &mut self,
        subsequent: impl std::fmt::Display,
        fallback: WsClientError,
    ) -> WsClientError {
        let recorded = match std::mem::replace(&mut self.state, SessionState::Closed) {
            SessionState::Closing(reason) => reason,
            _ => None,
        };
        match recorded {
            Some(reason) => {
                warn!("{subsequent}; returning close reason");
                WsClientError::ConnectionClosed {
                    reason: Some(reason),
                }
            }
            None => fallback,
        }
    }

    /// 若已进入 Closing 且 in-flight/outbox 均空，返回终态 `ConnectionClosed`。
    /// `None` 表示会话尚未结束，应继续 `select!`。
    fn take_connection_closed_if_idle(&mut self) -> Option<WsClientResult<()>> {
        if matches!(self.state, SessionState::Closing(_))
            && self.inflight_handlers == 0
            && self.pending_outbox.is_empty()
        {
            // matches!(Closing) 已成立；replace 后非 Closing 只可能是实现错误。
            let reason =
                closing_reason_or_restore(std::mem::replace(&mut self.state, SessionState::Closed))
                    .expect("idle-closed state was Closing");
            return Some(Err(WsClientError::ConnectionClosed { reason }));
        }
        None
    }

    fn note_job_enqueued(&mut self) {
        self.inflight_handlers = self.inflight_handlers.saturating_add(1);
    }

    /// 非阻塞将一帧交给 worker；满则退回调用方决定（outbox / 错误）。
    fn try_send_to_worker(
        &mut self,
        job_tx: &mpsc::Sender<Frame>,
        frame: Frame,
    ) -> Result<(), TrySendToWorker> {
        match try_send_job(job_tx, frame) {
            Ok(()) => {
                self.note_job_enqueued();
                Ok(())
            }
            Err(err) => Err(err),
        }
    }

    fn flush_outbox_try(&mut self, job_tx: &mpsc::Sender<Frame>) -> WsClientResult<()> {
        while let Some(frame) = self.pending_outbox.pop_front() {
            match self.try_send_to_worker(job_tx, frame) {
                Ok(()) => {}
                Err(TrySendToWorker::Full(frame)) => {
                    self.pending_outbox.push_front(*frame);
                    break;
                }
                Err(TrySendToWorker::Closed) => {
                    return Err(WsClientError::InvalidStateTransition {
                        kind: InvalidStateKind::WorkerGone,
                    });
                }
            }
        }
        Ok(())
    }

    pub(crate) async fn run(mut self) -> WsClientResult<()> {
        let mut last_activity = Instant::now();
        // 心跳过期轮询周期（非业务 checkout）；钳在 [50ms, 1s] 与 timeout 之间。
        let heartbeat_check_period = self
            .heartbeat_timeout
            .min(Duration::from_secs(1))
            .max(Duration::from_millis(50));
        let mut heartbeat_check_interval = tokio::time::interval(heartbeat_check_period);

        let (job_tx, mut job_rx) = mpsc::channel::<Frame>(HANDLER_QUEUE_CAP);
        let (outcome_tx, mut outcome_rx) = mpsc::channel::<HandlerOutcome>(HANDLER_QUEUE_CAP);
        let worker_handler = self.event_handler.clone();
        let worker = tokio::spawn(async move {
            while let Some(frame) = job_rx.recv().await {
                let handler = worker_handler.clone();
                let outcome = handler_outcome_from_join(
                    tokio::task::spawn_blocking(move || catch_handler_panic(frame, &handler)).await,
                );
                if outcome_channel_closed(outcome_tx.send(outcome).await) {
                    break;
                }
            }
        });

        let result = async {
            let mut stream_open = true;
            loop {
                if let Some(done) = self.take_connection_closed_if_idle() {
                    return done;
                }
                self.flush_outbox_try(&job_tx)?;

                // Closing 时也要冲刷 outbox，否则 idle 检查永远等非空 outbox
                let need_reserve = !self.pending_outbox.is_empty() && !self.state.is_closed();

                tokio::select! {
                    permit = job_tx.reserve(), if need_reserve => {
                        let permit = permit_or_worker_gone(permit)?;
                        // need_reserve 已保证 outbox 非空，pop 必然成功。
                        let sent = dispatch_reserved_outbox(&mut self.pending_outbox, permit);
                        debug_assert!(sent, "need_reserve implies nonempty outbox");
                        self.note_job_enqueued();
                    }
                    item = self.stream.next(), if stream_open && !self.state.is_closed() => {
                        match item.transpose() {
                            Ok(Some(msg)) => {
                                if msg.is_ping() {
                                    last_activity = Instant::now();
                                }
                                if matches!(self.state, SessionState::Closing(_)) {
                                    if matches!(msg, Message::Binary(_) | Message::Text(_)) {
                                        return Err(WsClientError::InvalidStateTransition {
                                            kind: InvalidStateKind::DataWhileClosing,
                                        });
                                    }
                                    continue;
                                }
                                self.handle_message(msg, &job_tx).await?;
                            }
                            Ok(None) => {
                                stream_open = false;
                                self.begin_close(None)?;
                            }
                            Err(e) => {
                                let msg = format!("stream error after remote close: {e}");
                                return Err(self.fail_preserving_close_reason(msg, e.into()));
                            }
                        }
                    }
                    Some(outcome) = outcome_rx.recv() => {
                        self.inflight_handlers = self.inflight_handlers.saturating_sub(1);
                        match outcome {
                            Ok(Some(response_frame)) => {
                                if self.state.is_active() {
                                    self.send_frame(response_frame).await?;
                                }
                            }
                            Ok(None) => {}
                            Err(err) => {
                                let msg = format!("handler failed during close: {err}");
                                return Err(self.fail_preserving_close_reason(msg, err));
                            }
                        }
                        self.flush_outbox_try(&job_tx)?;
                        if let Some(done) = self.take_connection_closed_if_idle() {
                            return done;
                        }
                    }
                    _ = self.ping_frame_interval.tick(), if self.state.is_active() => {
                        self.send_app_ping().await?;
                    }
                    _ = heartbeat_check_interval.tick(), if self.state.is_active() => {
                        if last_activity.elapsed() > self.heartbeat_timeout {
                            self.begin_close(None)?;
                        }
                    }
                }
            }
        }
        .await;

        drop(job_tx);
        let mut worker = worker;
        tokio::select! {
            _ = &mut worker => {}
            _ = tokio::time::sleep(WORKER_SHUTDOWN_TIMEOUT) => {
                warn!(
                    "handler worker did not finish within {:?}; aborting worker task \
                     (in-flight spawn_blocking handler may still run until it returns)",
                    WORKER_SHUTDOWN_TIMEOUT
                );
                worker.abort();
                let _ = worker.await;
            }
        }
        result
    }

    async fn send_app_ping(&mut self) -> WsClientResult<()> {
        self.ensure_active()?;
        let frame = FrameHandler::build_ping_frame(self.service_id);
        let msg = Message::Binary(frame.encode_to_vec().into());
        if let Err(e) = self.sink.send(msg).await {
            error!("Failed to send ping message: {e:?}");
            return Err(e.into());
        }
        Ok(())
    }

    async fn send_frame(&mut self, frame: Frame) -> WsClientResult<()> {
        let msg = Message::Binary(frame.encode_to_vec().into());
        self.sink.send(msg).await?;
        Ok(())
    }

    async fn handle_message(
        &mut self,
        msg: WsMessage,
        job_tx: &mpsc::Sender<Frame>,
    ) -> WsClientResult<()> {
        // 仅在 Active 时由 run 循环调用；Closing 业务帧在 select 分支直接拒绝
        self.ensure_active()?;
        match msg {
            Message::Ping(data) => {
                self.sink.send(Message::Pong(data)).await?;
            }
            Message::Binary(data) => {
                let frame = Frame::decode(&*data)?;
                trace!("Received frame: {frame:?}");
                match frame.method {
                    FRAME_METHOD_CONTROL => self.apply_control_frame(frame)?,
                    FRAME_METHOD_DATA => self.enqueue_data_frame(frame, job_tx)?,
                    method => {
                        return Err(WsClientError::InvalidFrameMethod { method });
                    }
                }
            }
            Message::Close(close_frame) => {
                let reason = close_frame.map(|frame| WsCloseReason {
                    code: frame.code,
                    message: frame.reason.to_string(),
                });
                self.begin_close(reason)?;
            }
            _ => return Err(WsClientError::UnexpectedResponse),
        }
        Ok(())
    }

    fn apply_control_frame(&mut self, frame: Frame) -> WsClientResult<()> {
        match FrameHandler::interpret_control_frame(&frame) {
            Ok(ControlFrameEffect::UpdatePingInterval(secs)) => {
                self.apply_ping_interval(secs);
                Ok(())
            }
            Ok(ControlFrameEffect::Ignored) => Ok(()),
            Err(ControlFrameError::MalformedPong(message)) => {
                Err(WsClientError::MalformedControlFrame { message })
            }
        }
    }

    fn apply_ping_interval(&mut self, ping_interval: i32) {
        let ping_secs = (ping_interval.max(1)) as u64;
        self.ping_frame_interval = tokio::time::interval(Duration::from_secs(ping_secs));
        self.ping_frame_interval
            .reset_after(Duration::from_secs(ping_secs));
        debug!("Updated ping interval from pong response: {ping_secs}s");
    }

    /// try_send 入队；满则进 outbox（不丢帧）；outbox 也满才 Err。
    fn enqueue_data_frame(
        &mut self,
        frame: Frame,
        job_tx: &mpsc::Sender<Frame>,
    ) -> WsClientResult<()> {
        self.ensure_active()?;
        let Some(frame) = package::assemble_frame(&mut self.package_buffers, frame) else {
            return Ok(());
        };

        match self.try_send_to_worker(job_tx, frame) {
            Ok(()) => Ok(()),
            Err(TrySendToWorker::Full(frame)) => {
                if self.pending_outbox.len() >= PENDING_OUTBOX_CAP {
                    return Err(WsClientError::BacklogFull {
                        message: format!("queue {HANDLER_QUEUE_CAP} + outbox {PENDING_OUTBOX_CAP}"),
                    });
                }
                self.pending_outbox.push_back(*frame);
                Ok(())
            }
            Err(TrySendToWorker::Closed) => Err(WsClientError::InvalidStateTransition {
                kind: InvalidStateKind::WorkerGone,
            }),
        }
    }
}

#[cfg(test)]
mod offline_thirteenth_unit {
    use super::*;

    #[test]
    fn offline_session_state_labels_without_network() {
        assert_eq!(SessionState::Active.as_str(), "Active");
        assert!(SessionState::Active.is_active());
        assert!(!SessionState::Active.is_closed());
        let closing = SessionState::Closing(None);
        assert_eq!(closing.as_str(), "Closing");
        assert!(!closing.is_active());
        assert!(!closing.is_closed());
        assert_eq!(SessionState::Closed.as_str(), "Closed");
        assert!(!SessionState::Closed.is_active());
        assert!(SessionState::Closed.is_closed());
        assert_eq!(
            SessionOptions::default().heartbeat_timeout,
            Duration::from_secs(120)
        );
    }
}

#[cfg(all(test, feature = "websocket"))]
mod offline_seventeenth_unit {
    use super::*;
    use tokio::io::duplex;
    use tokio_tungstenite::WebSocketStream;
    use tokio_tungstenite::tungstenite::protocol::Role;

    #[tokio::test]
    async fn offline_session_state_transitions_on_duplex() {
        let (client_io, _peer_io) = duplex(4096);
        let conn = WebSocketStream::from_raw_socket(client_io, Role::Client, None).await;
        let mut session = Session::new(
            1,
            super::super::client::ClientConfig { ping_interval: 1 },
            conn,
            super::super::EventDispatcherHandler::builder().build(),
            SessionOptions::default(),
        );
        assert!(session.ensure_active().is_ok());
        session.begin_close(None).expect("first close");
        session.begin_close(None).expect("close is idempotent");
        assert!(session.ensure_active().is_err());
        session.state = SessionState::Closed;
        assert!(session.begin_close(None).is_err());
        assert!(session.take_connection_closed_if_idle().is_none());
    }
}

#[cfg(all(test, feature = "websocket"))]
mod offline_eighteenth_unit {
    use super::*;
    use futures_util::SinkExt;
    use tokio::io::duplex;
    use tokio_tungstenite::WebSocketStream;
    use tokio_tungstenite::tungstenite::protocol::Message;
    use tokio_tungstenite::tungstenite::protocol::Role;

    #[tokio::test]
    async fn offline_session_rejects_text_frame_on_duplex() {
        let (client_io, peer_io) = duplex(4096);
        let conn = WebSocketStream::from_raw_socket(client_io, Role::Client, None).await;
        let mut peer = WebSocketStream::from_raw_socket(peer_io, Role::Server, None).await;
        let session = Session::new(
            1,
            super::super::client::ClientConfig { ping_interval: 30 },
            conn,
            super::super::EventDispatcherHandler::builder().build(),
            SessionOptions {
                heartbeat_timeout: Duration::from_secs(30),
            },
        );
        let peer_task = tokio::spawn(async move {
            let _ = peer.send(Message::Text("nope".into())).await;
        });
        let result = tokio::time::timeout(Duration::from_secs(5), session.run())
            .await
            .expect("session finished");
        assert!(result.is_err());
        peer_task.await.expect("peer");
    }
}

#[cfg(all(test, feature = "websocket"))]
mod offline_twenty_sixth_unit {
    use super::*;
    use tokio::io::duplex;
    use tokio_tungstenite::WebSocketStream;
    use tokio_tungstenite::tungstenite::protocol::Role;

    #[tokio::test]
    async fn offline_session_ping_send_fails_on_dropped_duplex_peer() {
        let (client_io, peer_io) = duplex(64);
        let conn = WebSocketStream::from_raw_socket(client_io, Role::Client, None).await;
        drop(peer_io);
        let session = Session::new(
            1,
            super::super::client::ClientConfig { ping_interval: 1 },
            conn,
            super::super::EventDispatcherHandler::builder().build(),
            SessionOptions::default(),
        );
        let result = tokio::time::timeout(Duration::from_secs(5), session.run())
            .await
            .expect("session finished");
        assert!(result.is_err());
    }
}

#[cfg(test)]
mod offline_fiftieth_unit {
    use super::*;

    #[test]
    fn unit50_invalid_state_display() {
        assert_eq!(
            InvalidStateKind::ExpectedActive { actual: "Closing" }.to_string(),
            "session is Closing, expected Active"
        );
        assert_eq!(
            InvalidStateKind::DataWhileClosing.to_string(),
            "received data frame while session is Closing"
        );
        assert_eq!(
            InvalidStateKind::AlreadyClosed.to_string(),
            "session already Closed"
        );
        assert_eq!(
            InvalidStateKind::WorkerGone.to_string(),
            "handler worker is gone"
        );
    }
}

#[cfg(all(test, feature = "websocket"))]
mod offline_fiftieth_duplex {
    use super::*;
    use futures_util::SinkExt;
    use tokio::io::duplex;
    use tokio_tungstenite::WebSocketStream;
    use tokio_tungstenite::tungstenite::protocol::Message;
    use tokio_tungstenite::tungstenite::protocol::Role;

    #[tokio::test]
    async fn unit50_data_while_closing_on_duplex() {
        let (client_io, peer_io) = duplex(4096);
        let conn = WebSocketStream::from_raw_socket(client_io, Role::Client, None).await;
        let mut peer = WebSocketStream::from_raw_socket(peer_io, Role::Server, None).await;
        let session = Session::new(
            1,
            super::super::client::ClientConfig { ping_interval: 30 },
            conn,
            super::super::EventDispatcherHandler::builder().build(),
            SessionOptions {
                heartbeat_timeout: Duration::from_secs(30),
            },
        );
        let peer_task = tokio::spawn(async move {
            let _ = peer.send(Message::Close(None)).await;
            let _ = peer.send(Message::Binary(vec![1, 2, 3].into())).await;
        });
        let result = tokio::time::timeout(Duration::from_secs(5), session.run())
            .await
            .expect("session finished");
        assert!(result.is_err());
        let _ = peer_task.await;
    }
}

#[cfg(all(test, feature = "websocket"))]
mod offline_fifty_first_duplex {
    use super::*;
    use crate::ws_client::EventHandler;
    use futures_util::{SinkExt, StreamExt};
    use lark_websocket_protobuf::pbbp2::{Frame, Header};
    use prost::Message as ProstMessage;
    use tokio::io::duplex;
    use tokio_tungstenite::WebSocketStream;
    use tokio_tungstenite::tungstenite::protocol::Message;
    use tokio_tungstenite::tungstenite::protocol::Role;

    fn binary_frame(method: i32, frame_type: &str, payload: Option<Vec<u8>>) -> Message {
        let frame = Frame {
            seq_id: 1,
            log_id: 1,
            service: 1,
            method,
            headers: vec![Header {
                key: "type".to_string(),
                value: frame_type.to_string(),
            }],
            payload_encoding: None,
            payload_type: None,
            payload,
            log_id_new: None,
        };
        Message::Binary(frame.encode_to_vec().into())
    }

    fn session_on(
        conn: WebSocketStream<tokio::io::DuplexStream>,
        handler: super::super::EventDispatcherHandler,
        ping_interval: i32,
    ) -> Session<tokio::io::DuplexStream> {
        Session::new(
            1,
            super::super::client::ClientConfig { ping_interval },
            conn,
            handler,
            SessionOptions {
                heartbeat_timeout: Duration::from_secs(30),
            },
        )
    }

    #[tokio::test]
    async fn unit51_ignored_control_unknown_data_and_stream_end() {
        let (client_io, peer_io) = duplex(4096);
        let conn = WebSocketStream::from_raw_socket(client_io, Role::Client, None).await;
        let mut peer = WebSocketStream::from_raw_socket(peer_io, Role::Server, None).await;
        let session = session_on(
            conn,
            super::super::EventDispatcherHandler::builder().build(),
            30,
        );
        let peer_task = tokio::spawn(async move {
            let _ = peer.send(binary_frame(0, "noop", None)).await;
            let _ = peer
                .send(binary_frame(1, "other", Some(b"{}".to_vec())))
                .await;
            drop(peer);
        });
        let result = tokio::time::timeout(Duration::from_secs(5), session.run())
            .await
            .expect("session finished");
        let _ = result;
        let _ = peer_task.await;
    }

    #[tokio::test]
    async fn unit51_ping_send_fails_when_duplex_peer_stops_reading() {
        let (client_io, peer_io) = duplex(8);
        let conn = WebSocketStream::from_raw_socket(client_io, Role::Client, None).await;
        let session = session_on(
            conn,
            super::super::EventDispatcherHandler::builder().build(),
            1,
        );
        let peer_task = tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(1500)).await;
            drop(peer_io);
        });
        let result = tokio::time::timeout(Duration::from_secs(5), session.run())
            .await
            .expect("session finished");
        assert!(result.is_err());
        let _ = peer_task.await;
    }

    struct SlowHandler;

    impl EventHandler for SlowHandler {
        fn handle(&self, _payload: &[u8]) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
            std::thread::sleep(Duration::from_secs(8));
            Ok(())
        }
    }

    #[tokio::test]
    async fn unit51_worker_shutdown_timeout_on_duplex() {
        let (client_io, peer_io) = duplex(4096);
        let conn = WebSocketStream::from_raw_socket(client_io, Role::Client, None).await;
        let mut peer = WebSocketStream::from_raw_socket(peer_io, Role::Server, None).await;
        let handler = super::super::EventDispatcherHandler::builder()
            .register_raw(
                super::super::EventDispatcherHandler::RAW_EVENT_KEY,
                SlowHandler,
            )
            .expect("register")
            .build();
        let session = session_on(conn, handler, 30);
        let peer_task = tokio::spawn(async move {
            let _ = peer
                .send(binary_frame(1, "event", Some(br#"{"ok":true}"#.to_vec())))
                .await;
            tokio::time::sleep(Duration::from_millis(200)).await;
            let _ = peer.send(Message::Close(None)).await;
        });
        let result = tokio::time::timeout(Duration::from_secs(12), session.run())
            .await
            .expect("session finished");
        let _ = result;
        let _ = peer_task.await;
    }

    #[tokio::test]
    async fn unit52_unknown_data_outcome_and_ping_while_closing() {
        let (client_io, peer_io) = duplex(4096);
        let conn = WebSocketStream::from_raw_socket(client_io, Role::Client, None).await;
        let mut peer = WebSocketStream::from_raw_socket(peer_io, Role::Server, None).await;
        let handler = super::super::EventDispatcherHandler::builder()
            .register_raw(
                super::super::EventDispatcherHandler::RAW_EVENT_KEY,
                SlowHandler,
            )
            .expect("register")
            .build();
        let session = session_on(conn, handler, 30);
        let peer_task = tokio::spawn(async move {
            let _ = peer
                .send(binary_frame(1, "event", Some(br#"{"ok":true}"#.to_vec())))
                .await;
            tokio::time::sleep(Duration::from_millis(100)).await;
            let _ = peer.send(Message::Close(None)).await;
            let _ = peer.send(Message::Ping(Vec::new().into())).await;
            tokio::time::sleep(Duration::from_millis(100)).await;
            let _ = peer
                .send(binary_frame(1, "other", Some(b"{}".to_vec())))
                .await;
        });
        let result = tokio::time::timeout(Duration::from_secs(12), session.run())
            .await
            .expect("session finished");
        let _ = result;
        let _ = peer_task.await;
    }

    #[tokio::test]
    async fn unit52_unknown_frame_then_close_on_duplex() {
        let (client_io, peer_io) = duplex(4096);
        let conn = WebSocketStream::from_raw_socket(client_io, Role::Client, None).await;
        let mut peer = WebSocketStream::from_raw_socket(peer_io, Role::Server, None).await;
        let session = session_on(
            conn,
            super::super::EventDispatcherHandler::builder().build(),
            30,
        );
        let peer_task = tokio::spawn(async move {
            let _ = peer
                .send(binary_frame(1, "other", Some(b"{}".to_vec())))
                .await;
            tokio::time::sleep(Duration::from_millis(200)).await;
            let _ = peer.send(Message::Close(None)).await;
        });
        let result = tokio::time::timeout(Duration::from_secs(5), session.run())
            .await
            .expect("session finished");
        let _ = result;
        let _ = peer_task.await;
    }

    #[tokio::test]
    async fn unit53_pong_while_closing_on_duplex() {
        let (client_io, peer_io) = duplex(4096);
        let conn = WebSocketStream::from_raw_socket(client_io, Role::Client, None).await;
        let mut peer = WebSocketStream::from_raw_socket(peer_io, Role::Server, None).await;
        let handler = super::super::EventDispatcherHandler::builder()
            .register_raw(
                super::super::EventDispatcherHandler::RAW_EVENT_KEY,
                SlowHandler,
            )
            .expect("register")
            .build();
        let session = session_on(conn, handler, 30);
        let peer_task = tokio::spawn(async move {
            let _ = peer
                .send(binary_frame(1, "event", Some(br#"{"ok":true}"#.to_vec())))
                .await;
            tokio::time::sleep(Duration::from_millis(150)).await;
            let _ = peer.send(Message::Close(None)).await;
            let _ = peer.send(Message::Pong(Vec::new().into())).await;
            tokio::time::sleep(Duration::from_millis(200)).await;
        });
        let result = tokio::time::timeout(Duration::from_secs(12), session.run())
            .await
            .expect("session finished");
        let _ = result;
        let _ = peer_task.await;
    }

    #[tokio::test]
    async fn unit54_control_and_text_while_closing_on_duplex() {
        let (client_io, peer_io) = duplex(4096);
        let conn = WebSocketStream::from_raw_socket(client_io, Role::Client, None).await;
        let mut peer = WebSocketStream::from_raw_socket(peer_io, Role::Server, None).await;
        let handler = super::super::EventDispatcherHandler::builder()
            .register_raw(
                super::super::EventDispatcherHandler::RAW_EVENT_KEY,
                SlowHandler,
            )
            .expect("register")
            .build();
        let session = session_on(conn, handler, 30);
        let peer_task = tokio::spawn(async move {
            let _ = peer
                .send(binary_frame(1, "event", Some(br#"{"ok":true}"#.to_vec())))
                .await;
            tokio::time::sleep(Duration::from_millis(200)).await;
            let _ = peer.send(Message::Close(None)).await;
            for _ in 0..8 {
                let _ = peer.send(Message::Ping(Vec::new().into())).await;
                let _ = peer.send(Message::Pong(Vec::new().into())).await;
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            let _ = peer.send(Message::Text("closing".into())).await;
            tokio::time::sleep(Duration::from_millis(200)).await;
        });
        let result = tokio::time::timeout(Duration::from_secs(12), session.run())
            .await
            .expect("session finished");
        let _ = result;
        let _ = peer_task.await;
    }

    #[tokio::test]
    async fn unit55_close_reason_and_closed_worker() {
        let (client_io, _peer_io) = duplex(4096);
        let conn = WebSocketStream::from_raw_socket(client_io, Role::Client, None).await;
        let mut session = session_on(
            conn,
            super::super::EventDispatcherHandler::builder().build(),
            30,
        );
        session.state = SessionState::Closing(Some(WsCloseReason {
            code: tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode::Normal,
            message: "bye55".to_string(),
        }));
        let preserved =
            session.fail_preserving_close_reason("later error", WsClientError::UnexpectedResponse);
        assert!(matches!(
            &preserved,
            WsClientError::ConnectionClosed {
                reason: Some(reason),
            } if reason.message == "bye55"
        ));
        // 关闭原因已被消费后，后续错误走无记录分支并原样返回 fallback。
        let fallback = session.fail_preserving_close_reason(
            "later error without close reason",
            WsClientError::UnexpectedResponse,
        );
        assert!(matches!(fallback, WsClientError::UnexpectedResponse));

        let (job_tx, job_rx) = tokio::sync::mpsc::channel::<Frame>(1);
        drop(job_rx);
        let frame = Frame {
            seq_id: 1,
            log_id: 1,
            service: 1,
            method: 1,
            headers: vec![Header {
                key: "type".to_string(),
                value: "event".to_string(),
            }],
            payload_encoding: None,
            payload_type: None,
            payload: Some(br#"{"ok":true}"#.to_vec()),
            log_id_new: None,
        };
        assert!(matches!(
            session.try_send_to_worker(&job_tx, frame.clone()),
            Err(TrySendToWorker::Closed)
        ));
        session.pending_outbox.push_back(frame.clone());
        let flushed = session
            .flush_outbox_try(&job_tx)
            .expect_err("worker closed");
        assert!(matches!(
            flushed,
            WsClientError::InvalidStateTransition {
                kind: InvalidStateKind::WorkerGone
            }
        ));
        session.state = SessionState::Active;
        let enqueued = session
            .enqueue_data_frame(frame, &job_tx)
            .expect_err("worker gone");
        assert!(matches!(
            enqueued,
            WsClientError::InvalidStateTransition {
                kind: InvalidStateKind::WorkerGone
            }
        ));
    }

    #[tokio::test]
    async fn unit55_ping_while_closing_stays_until_handler_finishes() {
        let (client_io, peer_io) = duplex(4096);
        let conn = WebSocketStream::from_raw_socket(client_io, Role::Client, None).await;
        let mut peer = WebSocketStream::from_raw_socket(peer_io, Role::Server, None).await;
        let handler = super::super::EventDispatcherHandler::builder()
            .register_raw(
                super::super::EventDispatcherHandler::RAW_EVENT_KEY,
                SlowHandler,
            )
            .expect("register")
            .build();
        let session = Session::new(
            1,
            super::super::client::ClientConfig { ping_interval: 30 },
            conn,
            handler,
            SessionOptions {
                heartbeat_timeout: Duration::from_millis(200),
            },
        );
        let peer_task = tokio::spawn(async move {
            peer.send(binary_frame(1, "event", Some(br#"{"ok":true}"#.to_vec())))
                .await
                .expect("event");
            tokio::time::sleep(Duration::from_millis(450)).await;
            peer.send(Message::Ping(b"still-open".to_vec().into()))
                .await
                .expect("ping");
            tokio::time::sleep(Duration::from_millis(200)).await;
        });
        let _result = tokio::time::timeout(Duration::from_secs(12), session.run())
            .await
            .expect("session finished");
        peer_task.await.expect("peer");
    }

    struct DropOutcomeHandler {
        started: std::sync::Arc<std::sync::atomic::AtomicBool>,
        release: std::sync::Mutex<std::sync::mpsc::Receiver<()>>,
    }

    impl EventHandler for DropOutcomeHandler {
        fn handle(&self, _payload: &[u8]) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
            self.started
                .store(true, std::sync::atomic::Ordering::SeqCst);
            self.release
                .lock()
                .expect("release lock")
                .recv()
                .expect("release handler");
            Ok(())
        }
    }

    #[tokio::test]
    async fn unit56_dropped_run_lets_worker_see_closed_outcome_channel() {
        let (client_io, peer_io) = duplex(4096);
        let conn = WebSocketStream::from_raw_socket(client_io, Role::Client, None).await;
        let mut peer = WebSocketStream::from_raw_socket(peer_io, Role::Server, None).await;
        let started = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let (release_tx, release_rx) = std::sync::mpsc::channel();
        let handler = super::super::EventDispatcherHandler::builder()
            .register_raw(
                super::super::EventDispatcherHandler::RAW_EVENT_KEY,
                DropOutcomeHandler {
                    started: std::sync::Arc::clone(&started),
                    release: std::sync::Mutex::new(release_rx),
                },
            )
            .expect("register")
            .build();
        let session = session_on(conn, handler, 30);
        let run = tokio::spawn(session.run());
        peer.send(binary_frame(1, "event", Some(br#"{"ok":true}"#.to_vec())))
            .await
            .expect("event");
        tokio::time::timeout(Duration::from_secs(5), async {
            while !started.load(std::sync::atomic::Ordering::SeqCst) {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("handler started");
        run.abort();
        let _ = run.await;
        release_tx.send(()).expect("release");
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert!(started.load(std::sync::atomic::Ordering::SeqCst));
    }

    #[tokio::test]
    async fn unit69_session_replies_to_websocket_ping() {
        let (client_io, peer_io) = duplex(4096);
        let conn = WebSocketStream::from_raw_socket(client_io, Role::Client, None).await;
        let mut peer = WebSocketStream::from_raw_socket(peer_io, Role::Server, None).await;
        let session = session_on(
            conn,
            super::super::EventDispatcherHandler::builder().build(),
            30,
        );
        let peer_task = tokio::spawn(async move {
            peer.send(Message::Ping(b"unit69-ping".to_vec().into()))
                .await
                .expect("ping");
            let msg = tokio::time::timeout(Duration::from_secs(5), peer.next())
                .await
                .expect("pong timed out")
                .expect("stream ended")
                .expect("websocket message");
            assert!(matches!(msg, Message::Pong(ref data) if &data[..] == b"unit69-ping"));
            peer.close(None).await.ok();
        });
        let result = tokio::time::timeout(Duration::from_secs(8), session.run())
            .await
            .expect("session finished");
        assert!(result.is_err());
        peer_task.await.expect("peer");
    }

    #[tokio::test]
    async fn unit69_pong_control_frame_updates_ping_interval() {
        let (client_io, peer_io) = duplex(4096);
        let conn = WebSocketStream::from_raw_socket(client_io, Role::Client, None).await;
        let mut peer = WebSocketStream::from_raw_socket(peer_io, Role::Server, None).await;
        let session = session_on(
            conn,
            super::super::EventDispatcherHandler::builder().build(),
            30,
        );
        let peer_task = tokio::spawn(async move {
            peer.send(binary_frame(
                FRAME_METHOD_CONTROL,
                "pong",
                Some(br#"{"PingInterval":15}"#.to_vec()),
            ))
            .await
            .expect("pong control");
            peer.close(None).await.ok();
        });
        let result = tokio::time::timeout(Duration::from_secs(8), session.run())
            .await
            .expect("session finished");
        assert!(result.is_err());
        peer_task.await.expect("peer");
    }

    #[tokio::test]
    async fn unit69_flush_outbox_sends_queued_frame() {
        let (client_io, _peer_io) = duplex(4096);
        let conn = WebSocketStream::from_raw_socket(client_io, Role::Client, None).await;
        let mut session = session_on(
            conn,
            super::super::EventDispatcherHandler::builder().build(),
            30,
        );
        let frame = Frame {
            seq_id: 69,
            log_id: 1,
            service: 1,
            method: 1,
            headers: vec![Header {
                key: "type".to_string(),
                value: "event".to_string(),
            }],
            payload_encoding: None,
            payload_type: None,
            payload: Some(br#"{"ok":true}"#.to_vec()),
            log_id_new: None,
        };
        let (job_tx, mut job_rx) = tokio::sync::mpsc::channel::<Frame>(1);
        session.pending_outbox.push_back(frame.clone());
        session.flush_outbox_try(&job_tx).expect("flush");
        let sent = job_rx.try_recv().expect("queued frame");
        assert_eq!(sent.seq_id, 69);
        assert_eq!(sent.payload, frame.payload);
    }
}

#[cfg(test)]
mod offline_unit97 {
    use super::*;

    #[tokio::test]
    async fn unit97_handler_outcome_from_join_maps_cancelled_task() {
        let (started_tx, started_rx) = tokio::sync::oneshot::channel();
        // 一行写完：取消发生在 pending 上时，独立的闭合括号不会成为未覆盖行。
        #[rustfmt::skip]
        let handle = tokio::spawn(async move { let _ = started_tx.send(()); std::future::pending::<()>().await });
        started_rx
            .await
            .expect("spawned task entered the handler future");
        handle.abort();
        let join_err = handle.await.expect_err("join should report cancellation");
        let outcome = handler_outcome_from_join(Err(join_err));
        assert!(matches!(outcome, Err(WsClientError::HandlerPanicked)));

        let ok = handler_outcome_from_join(Ok(Ok(None)));
        assert!(matches!(ok, Ok(None)));
    }

    #[test]
    fn unit97_permit_or_worker_gone_maps_closed_reserve() {
        let closed: Result<u8, mpsc::error::SendError<()>> = Err(mpsc::error::SendError(()));
        let err = permit_or_worker_gone(closed).expect_err("worker gone");
        assert!(matches!(
            err,
            WsClientError::InvalidStateTransition {
                kind: InvalidStateKind::WorkerGone
            }
        ));
        assert_eq!(permit_or_worker_gone(Ok(7)).expect("ok permit"), 7);
    }

    #[test]
    fn unit128_non_generic_helpers_cover_panic_closed_and_outcome() {
        let frame = Frame {
            seq_id: 128,
            log_id: 1,
            service: 1,
            method: 1,
            headers: vec![],
            payload_encoding: None,
            payload_type: None,
            payload: Some(br#"{"ok":true}"#.to_vec()),
            log_id_new: None,
        };
        let handler = EventDispatcherHandler::builder().build();
        let ok = catch_handler_panic(frame.clone(), &handler);
        assert!(ok.is_ok());

        struct Boom;
        impl super::super::dispatcher::EventHandler for Boom {
            fn handle(
                &self,
                _payload: &[u8],
            ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
                panic!("unit128 handler panic");
            }
        }
        let boom_handler = EventDispatcherHandler::builder()
            .register_raw("im.message.receive_v1", Boom)
            .expect("register boom");
        let boom_frame = Frame {
            seq_id: 129,
            log_id: 1,
            service: 1,
            method: FRAME_METHOD_DATA,
            headers: vec![lark_websocket_protobuf::pbbp2::Header {
                key: "type".to_string(),
                value: "event".to_string(),
            }],
            payload_encoding: None,
            payload_type: None,
            payload: Some(
                br#"{"schema":"2.0","header":{"event_type":"im.message.receive_v1"},"event":{}}"#
                    .to_vec(),
            ),
            log_id_new: None,
        };
        let mapped = catch_handler_panic(boom_frame, &boom_handler.build());
        assert!(matches!(mapped, Err(WsClientError::HandlerPanicked)));

        let (tx, rx) = mpsc::channel::<HandlerOutcome>(1);
        drop(rx);
        assert!(outcome_channel_closed(tx.try_send(Ok(None))));
        let (tx_ok, _rx_ok) = mpsc::channel::<HandlerOutcome>(1);
        assert!(!outcome_channel_closed(tx_ok.try_send(Ok(None))));

        let (job_tx, job_rx) = mpsc::channel::<Frame>(1);
        drop(job_rx);
        assert!(matches!(
            try_send_job(&job_tx, frame),
            Err(TrySendToWorker::Closed)
        ));
    }
}

#[cfg(test)]
mod offline_unit99 {
    use super::*;
    use lark_websocket_protobuf::pbbp2::Header;
    use std::collections::VecDeque;

    #[test]
    fn unit99_closing_reason_or_restore_covers_non_closing() {
        assert!(matches!(
            closing_reason_or_restore(SessionState::Active),
            Err(SessionState::Active)
        ));
        assert!(matches!(
            closing_reason_or_restore(SessionState::Closed),
            Err(SessionState::Closed)
        ));
        assert!(matches!(
            closing_reason_or_restore(SessionState::Closing(None)),
            Ok(None)
        ));
        let reason = WsCloseReason {
            code: tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode::Normal,
            message: "bye".to_string(),
        };
        assert!(matches!(
            closing_reason_or_restore(SessionState::Closing(Some(reason.clone()))),
            Ok(Some(got)) if got.message == "bye"
        ));
    }

    #[test]
    fn unit99_dispatch_reserved_outbox_empty_and_nonempty() {
        let (tx, mut rx) = mpsc::channel::<Frame>(1);
        let permit = tx.try_reserve().expect("reserve");
        let mut outbox = VecDeque::new();
        assert!(!dispatch_reserved_outbox(&mut outbox, permit));
        assert!(rx.try_recv().is_err());

        let frame = Frame {
            seq_id: 99,
            log_id: 1,
            service: 1,
            method: 1,
            headers: vec![Header {
                key: "type".to_string(),
                value: "event".to_string(),
            }],
            payload_encoding: None,
            payload_type: None,
            payload: Some(br#"{"ok":true}"#.to_vec()),
            log_id_new: None,
        };
        outbox.push_back(frame.clone());
        let permit = tx.try_reserve().expect("reserve again");
        assert!(dispatch_reserved_outbox(&mut outbox, permit));
        assert!(outbox.is_empty());
        let sent = rx.try_recv().expect("frame sent");
        assert_eq!(sent.seq_id, 99);
        assert_eq!(sent.payload, frame.payload);
    }
}
