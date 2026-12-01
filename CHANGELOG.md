# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

<!-- Post-0.22 work goes here. -->

### Changed (Breaking)

- **时间类型从 `chrono` 换成 `jiff`**：
  `chrono` 已无人维护（RUSTSEC-2026-0543）。公开字段和
  `ErrorContextTrait::timestamp` 的类型从 `chrono::DateTime<Utc>` 改为 `jiff::Timestamp`。
  根 crate 重新导出 `jiff`，不再导出 `chrono`。
  开发依赖 `env_logger` 从 0.10 升到 0.11，去掉传递依赖 `humantime`
  （RUSTSEC-2026-0542）。

### Added

- **hr：被动解除补偿金（#780）**：
  `EditRequest` / `QueryRequest` / `SubmitRequest` 对应
  `POST /open-apis/corehr/v2/severance_pays/{edit,query,submit}`，只接受 tenant access token。
  编辑接口的 `update_data` 允许空数组。目录增加这 3 条，行数 1753 → 1756。
  「搜索 Wiki」的 HTTP 路径保持 `POST /open-apis/wiki/v2/nodes/search`。

- **hr / mail：2026-11-30 新增 CoreHR 与 Mail API（#783）**：
  CoreHR 增加 `onboarding_flows list`、`pre_hire add_or_remove_approver`、
  `severance_pays/revoke`；Mail 增加用户级信任/拦截发件人批量增删与列表、
  自动回复读取/更新以及自动回复图片下载链接，均按官方 token 类型校验。
  VC `meetings/subscription` 与 `meetings/unsubscription` 已从官方目录移除，
  按下架 API 政策只删除 catalog 行，公开 SDK leaf 冻结保留。
  目录行数 1756 → 1766，非 old 行数 1644 → 1654。


## [0.22.0] - 2026-11-12

> Content freeze for the 0.22 release window. Package identity and this dated
> section are filled by the packaging change. GitHub Release body is extracted
> from this section by `.github/workflows/release.yml` — this is the source of
> truth for 0.22 notes. Consumer upgrade path: `docs/migration-guide.md` →
> **OpenLark 0.22**.

### Security

- **deps：传递依赖 rustls 升至 0.23.46（RUSTSEC-2026-0346 / 0347 / 0348，#698）**：
  lockfile-only 更新。无 `Cargo.toml` 直依赖变更，无公开 API 变化。

### Changed (Breaking)

- **多 crate：请求体、必填字段、查询参数与响应模型按官方文档重写**：
  原先缺失、`Value` 透传、或与官方键不一致的 Body / Response 改为官方字段。
  手写了旧 JSON、或按旧响应键匹配的调用要改。使用受影响 builder 的调用也要核对：本窗口给一批旧 builder 增加了必填 query 和 body 字段（例如 `lang`、`operator_id`、`version`，#765），并把 `Value` 透传换成 typed body。缺这些参数的旧调用会在校验或类型上失败。
  - hire 的 7 个 `#[serde(flatten)] fields: Value` 请求体改为 typed struct，并校验官方必填字段（#734）。
  - 响应去掉 Transport 已经拆过的双层 `data`，字段改为官方键（例如 `data_source_id` → `id`，`items` → `categories`）（#740 / #745）。
  - wiki 搜索改为 `POST /open-apis/wiki/v2/nodes/search`（#740）。
  - 其余对齐：docs / workflow / analytics / ai（#758）、platform / communication / auth（#759）、
    hr（#760、#764、#748、#749、#741 / #746、#742 / #747、#719 / #731、#721 / #736）、
    meeting / mail（#761）、application / helpdesk / security（#765）、
    mail / meeting / helpdesk / analytics / security / docs / application（#725 / #738）、
    communication im / aily / contact（#735）、ai document_ai OCR（#737）、
    workflow approval / board（#733）、platform mdm / spark / admin（#723 / #732）、
    workflow task（#717 / #730）。

- **security：`device_records.mine` 对齐重新上架的官方合同**：
  2026-09-21 下架时冻结保留的分页查询（`page_size` / `page_token` / `status`，
  响应 `items`）已不在现行文档中。请求类型改为 `MineDeviceRecordRequest`，
  响应为单台授权设备的 `device_record_id` / `device_ownership` / `device_status`。
  旧名 `GetMyDeviceRecordsRequest` 保留为 deprecated 别名。

- **ws：删除深路径 `ws_client::typed::ImMessageReceiveV1`（#709）**：
  家族迁入 `ws_client::typed::im`。flat 再导出仍在，见下方 Deprecated。

### Deprecated

- **ws：im 域 typed 事件 flat 再导出（#709）**：
  `ws_client::{ImMessageReceiveV1, ImMessageReceiveV1Event, ImMessageReceiveV1Handler,
  ImMessageSender, ImReceivedMessage, ImSenderId, ImMention}` 标记 `#[deprecated(since = "0.22.0")]`。
  正典入口为模块式路径 `ws_client::im::*`（类型与原 flat 再导出同型，直接换 use 即可）。
  `im.message.receive_v1` 的 handler trait / adapter / `register_im_message_receive_v1`
  改由 `typed_events!` 宏生成，行为与原手写链等价（错误信息、重复注册语义不变）。
  依据 `docs/DEPRECATED_API_SUPPORT_POLICY.md`：flat 再导出至少保留到 0.22.x 结束，
  最早于 0.23.0 起评估移除。

### Added

- **core：Empty-ok List 校验宏（#778）**：
  `validate_allow_empty_list!` 声明必填列表可以是空数组。无上限时不拒绝任何长度；
  带上限时只拒绝超长。`validate_required!` 与 `validate_required_list!` 仍把空列表当成非法。
  见 `docs/adr/0008-empty-ok-list.md`。

- **bot：千人千面菜单（#771）**：
  `BotService` 增加 `get_bot_menu` / `set_bot_menu` / `delete_bot_menu`，
  对应 `GET|POST|DELETE /open-apis/bot/v3/bot_menu`，只接受 tenant access token。
  第三层菜单的 `behaviors` 在官方示例里是单个对象，读取时收成一项，写出时仍是数组。
  目录增加这 3 条，行数 1750 → 1753。
  「搜索 Wiki」的 HTTP 路径保持 `POST /open-apis/wiki/v2/nodes/search`：
  目录 `apiPath` 的 v1 与中文文档正文的 v2 不一致，见 `.out-of-scope/wiki-search-v1-path.md`。

- **auth：RFC 8628 设备码注册应用（#695，最小核心）**：
  `openlark_auth::device_registration::DeviceRegistration` 拆分式 `begin` / `poll`：
  `begin` 返回扫码 URL（追加 from/tp/source 标识）与轮询句柄；`poll` 返回
  结果枚举 `Ready{client_id/client_secret/扫码用户信息} | Pending |
  SlowDown{建议间隔 +5s}`，`access_denied` / `expired_token` /
  响应不可用为独立的 `RegistrationError` 变体。账号域解析复用
  `oauth_base_url`（默认 feishu / lark 已知域）。已有应用凭证的路径不受影响；
  `appPreset` / `addons` / `createOnly` / Lark 域名切换不在本版范围。

- **auth：user access token 自动缓存与刷新（#693）**：
  `Config::user_refresh_token` 设置种子 refresh token 后，user 级请求由
  token 缓存自动续期：命中缓存直接复用，进入提前 60 秒刷新窗口后走现有
  `oidc/refresh_access_token` 接口，并把新的 access token 与轮转 refresh token
  成对写回缓存。`RequestOption.user_access_token` 显式值仍优先；两者皆无时
  返回配置错误（此前发送空 Bearer）。刷新接口的 App 鉴权复用 provider 自身
  app token 缓存，独立构造 `AuthTokenProvider` 也可用。TLA+ 模型扩展了 user
  流程（新增 `UserEntryPairsRefresh` 成对写回不变量，TLC 全过）。

- **communication：类型化消息卡片 `MessageCard`（#690）**：
  调用方用标题、内容块、按钮以及 `column_set` / `form` / `chart` / `table`
  拼出 schema 2.0 的 interactive JSON，再交给现有 `ImClient::send_card`。
  根上和列里的按钮都是 `tag=button`，不再包 `action`。
  按钮回调写成 `behaviors` 里的 `callback`，不再写裸 `value`。
  增加 `input`，交互组件的 `name` 在整张卡片里唯一。
  `div_md` 序列化成 `tag=markdown`。
  `send_card(serde_json::Value)` 的签名不变，旧的原始 JSON 仍可直接发送，CardKit 也不变。

- **auth：client assertion 换取 tenant access token（#692）**：
  `ClientBuilder::client_assertion_provider` 接受外部签发的 RFC 7523 assertion。
  自建应用的 tenant token 走 `POST {oauth}/oauth/v3/token` 的 jwt-bearer 换票，
  并进入现有 token 缓存。未设置供给时，原有 app/tenant grant 不变。
  该模式下可以不填 `app_secret`；marketplace 与 app access token 会被拒绝。
  换票请求遵守 `Config::req_timeout` 与 `Config::max_response_size`。

- **client：`LarkChannel` 会话层（#700）**：
  在长连接和 IM helper 之上归一化入站消息，区分群与单聊，提供回复，以及按消息排队的卡片补丁。
  `build` 时若 token provider 仍是 `NoOp`，按 `Client` 的顺序装上 `AuthTokenProvider`；已有 provider 保持不变。

- **ws：按业务域补齐 159 个类型化事件（#707，#708）**：
  im / contact / approval / calendar / task / drive / mail / hire / vc / corehr v1 / corehr v2
  各有 envelope、handler trait 和 `register_*`。与 `register_raw` 同一 key 时，重复注册返回 `Err`。
  时间戳同时接受字符串和数字。159 含原有 `im.message.receive_v1`，其中 158 个是新增。

- **catalog：同步 2026-10-12 飞书 API 目录（#688）**：
  live 目录 1751 → 1754（新增 3 / 删除 0 / 字段变化 0）。
  - `GET /open-apis/security_and_compliance/v2/device_records/mine`
    （通过授权获取设备信息）。
  - `POST /open-apis/spark/v1/apps/export`（导出妙搭应用代码包，成功体为 zip 二进制）。
  - `PUT /open-apis/spark/v1/apps/:app_id/releases/:release_id`
    （回写发布节点状态，仅 `tenant_access_token`）。

### Changed

- **catalog：同步 2026-10-24 官方 API 清单（#726）**：
  官方下架 4 条（minutes 订阅/取消订阅 ×2、vc 纪要订阅/取消订阅 ×2），
  目录行数 1754 → 1750；5 个 API 仅 `detail` 文案变更（含
  `auth/v3/tenant_access_token/internal` 被官方标记为历史版本）。
  下架 API 的 Rust 实现按 #679 先例保留，仅移除目录行。

### Fixed

- **hr：允许空数组的必填列表不再误报（#772，#777）**：
  已用 `validate_allow_empty_list!` 声明的列表，空数组不再被当成缺校验。
  快速检测不再用中文注释「允许空数组」豁免缺校验。

- **meeting：vc `room_ids` 改为同名重复 query（#763）**：
  `GET /open-apis/vc/v1/resource_reservation_list` 的多个会议室 ID 按官方文档发送
  `room_ids=a&room_ids=b`。此前逗号拼进一个参数，服务端会拒绝或解析错。

- **docs：bitable 列出字段 `Field.is_hidden` 缺键按 false（#770）**：
  生产 `GET .../fields` 不返回 `is_hidden`，共享 `Field` 把它当成必填，
  `ListFieldResponse` 无法反序列化。`#[serde(default)]` 让缺键为 `false`，
  显式值不变。创建字段与更新字段响应复用同一 `Field`。

## [0.21.0] - 2026-10-09

> Content freeze for the 0.21 release window. Package identity and this dated
> section are filled by the packaging change. GitHub Release body is extracted
> from this section by `.github/workflows/release.yml` — this is the source of
> truth for 0.21 notes. Consumer upgrade path: `docs/migration-guide.md` →
> **OpenLark 0.21**.

### Security

- **deps：传递依赖 rustls 升至 0.23.45（RUSTSEC-2026-0285，#665）**：
  lockfile-only 更新，修复 TLS 1.3 handshake encryption-level 公告。无 `Cargo.toml`
  直依赖变更，无公开 API 变化。

### Changed (Breaking)

- **ai：对齐飞书 OCR/语音/翻译/合同抽取 OpenAPI 请求体**：按官方文档重写
  `openlark-ai` 中 5 个字段硬错误接口的 Body/Response。
  - `optical_char_recognition/.../basic_recognize`：`image`（base64；文档标选填，
    SDK 建模为必填）替代错误的 `file_token`/`recognition_model`；响应为 `text_list`。
  - `speech_to_text/.../file_recognize`：`speech.speech` + `config.{file_id,format,engine_type}`；
    响应为 `recognition_text`。
  - `speech_to_text/.../stream_recognize`：`speech.speech` +
    `config.{stream_id,sequence_id,action,format,engine_type}`；响应含 `recognition_text` 等。
  - `translation/.../text/translate`：单字段 `text` + 可选 `glossary[{from,to}]`，移除 `texts`；
    响应为 `text`。
  - `document_ai/.../contract/field_extraction`：改为 multipart `file` + 必填
    `pdf_page_limit`/`ocr_mode`（移除错误的 `file_token`/`is_async`）。

- **helpdesk：对齐飞书 Helpdesk OpenAPI 请求体**：按官方文档重写
  `openlark-helpdesk` 中字段硬错误接口的 Body（嵌套包装与扁平字段）。
  - `agent/schedules/patch`：`agent_schedule.{schedule[],agent_skill_ids}`；
    `agent_schedule/create`：`agent_schedules[]`。
  - `agent_skill/create|patch`：`rules`/`agent_ids`；patch 使用 `agent_skill` 包装。
  - `agent/patch`：`status` 改为整型。
  - `category/create|patch`：`name`/`parent_id`（create 必填）+ 可选 `language`；移除错误
    `description`/`order`。
  - `faq/create|patch`：请求体改为 `faq{...}` 包装（question 等）。
  - `bot/message/create`：`msg_type`/`content`/`receiver_id`/`receive_type`（移除 `receive_id`）。
  - `ticket/message/create`：`msg_type`/`content` 必填；`answer_user_query`：`event_id`/`faqs`；
    `start_service`：`open_id`/`human_service`/`appointed_agents`/`customized_info`。
  - `notification/create|patch`：按官方 Notification 扁平字段（`job_name`/`push_content` 等），
    移除错误 `title`/`content`。
  - `ticket_customized_field/create|patch`：对齐 `key_name`/`display_name`/`field_type` 等官方字段。

- **application：对齐飞书 app_badge/set OpenAPI 请求体**：按官方文档重写
  `openlark-application` `application/v6/app_badge/set`（及历史 v1 同名模块）Body。
  - 移除错误推断字段 `app_id` / `badge`。
  - 官方字段：必填 `user_id` + `version`；可选 `extra`、`pc`/`mobile`
    （`client_badge_num`：`web_app` / `gadget`）；查询参数 `user_id_type`。
  - 响应 `data` 为空对象，去掉错误的双重嵌套 `Response { data: Option<Value> }`。

- **user：对齐飞书 personal_settings system_status OpenAPI 请求/响应体**：按官方文档重写
  `openlark-user` 全部 6 个 system_status 接口的 Body/Response。
  - `batch_close`：请求体字段 `user_ids` → `user_list`（`string[]`，长度 1～50）；响应为
    `result_list[{user_id,result}]`；支持查询参数 `user_id_type`。
  - `batch_open`：补齐必填 body.`user_list[{user_id,end_time}]`；响应为
    `result_list[{user_id,end_time,result}]`。
  - `create`：补齐 body（`title`/`icon_key` 必填，及 `i18n_title`/`color`/`priority`/`sync_setting`）；
    响应为 `system_status`。
  - `patch`：补齐 body.`system_status` + `update_fields`；路径参数 setter 为 `system_status_id`；
    响应为 `system_status`。
  - `list`：补齐查询参数 `page_size`/`page_token`；响应为 `items`/`has_more`/`page_token`。
  - `delete`：路径参数 setter 为 `system_status_id`；响应 `data` 为空对象。
  - 移除错误的双重嵌套 `Response { data: Option<Value> }`（`Transport` 已解包外层 `data`）。

- **cardkit：对齐飞书 CardKit OpenAPI 请求体（#603）**：按官方文档重写
  `openlark-cardkit` 全量/局部更新、配置、组件增删改、流式文本与 `id_convert` 的 Body 字段。
  - 所有流式相关写接口补齐必填 `sequence`（及可选 `uuid`）；路径参数 `card_id`/`element_id` 不再序列化进 JSON body。
  - `CreateCardBody`：`type` + `data`（字符串）；移除错误的 `card_content`/`card_type`/`template_id`/`temp*`。
  - `UpdateCardBody`：`card.{type,data}` + `sequence`；移除 `card_content`/`update_mask`。
  - `BatchUpdateCardBody`：`actions`（字符串）替代 `operations`。
  - `UpdateCardSettingsBody.settings`、组件 `element`/`partial_element`/`elements`/`content` 均按文档使用字符串。
  - `element.content` 端点（`PUT .../elements/:id/content`）字段修正为 `content: String` + `sequence`。
  - `ConvertCardIdBody` 仅保留官方 `message_id`（旧 `source_id_type`/`card_ids` 为错误推断）。
  - 多数写接口响应 `data` 为空对象，对应 Response 结构同步收敛。

### Added

- **pay：商店付费 crate `openlark-pay`（#660）**：新增 workspace 成员与根 crate
  `pay` feature。`PayService` / `PayClient` 提供订单详情（`get_order`）、租户付费方案
  列表（`list_orders`）与用户开通范围（`check_user`）。同一批补齐 platform spark
  分析与可用范围（`analytics_overview` / `query_analytics_data` / `credit_usage` /
  `available_scope` get+update）以及 VC `countdown`。发布顺序上 `openlark-pay`
  位于 `openlark-client` 之前。

- **client：HTTP 事件入站 `event-http`（#672，#667）**：新增 `HttpEventInbound`
  （根 crate `event-http` feature，复用 `EventDispatcherHandler`）。覆盖
  `encrypt_key` AES-256-CBC + PKCS7 解密、`url_verification` Challenge，以及入站
  `X-Lark-Signature`（`SHA256(timestamp+nonce+encrypt_key+body)`）。这与
  `openlark-webhook` 出站自定义机器人不是同一能力。

- **communication：`ImClient::send_card`（#669）**：发送 `msg_type=interactive`
  卡片 JSON（非完整 Block Kit DSL）。HTTP 卡片回传 ACK 走 `event-http` 上既有的
  `register_card_action_trigger`，本票不另起 servlet。

- **websocket：高频 typed 事件（#668）**：`EventDispatcherHandler` 新增
  `register_im_message_receive_v1` 与 `register_card_action_trigger`，公开 payload
  为具名 struct（`ImMessageReceiveV1` / `CardActionTrigger` / `CardActionTriggerResponse`），
  不是单独的 `serde_json::Value`。typed 方法写入既有 raw / callback map：
  `register_raw` 仍可用；`card.action.trigger` 仍走 callback ACK（toast / 卡片）。
  `url.preview.get` 本票不做 typed，继续 `register_callback`。HTTP `event-http`
  入站复用同一套 typed 注册。

- **workflow/docs：审批可发起定义搜索 + 妙记片段/上传（#648）**：
  catalog 同步 2026-08-31（1740→1743，+3 APIs）。
  `openlark-workflow` 新增 `SearchLaunchableApprovalRequestV4`
  （`POST /open-apis/approval/v4/approvals/search_launchable`）；
  `openlark-docs` `minutes/v1/minute` 新增 `MinuteClipRequest` /
  `MinuteUploadRequest`（`POST .../minutes/:minute_token/clip`、
  `POST .../minutes/upload`）。三接口均为 User token only；
  新端点走 crate-private extra catalog，不扩展公开 `ApprovalApiV4` /
  `MinutesApiV1`。现有审批定义 CRUD/订阅与妙记 get/search/artifacts
  等读接口未改。

- **meeting：VC 会议机器人加入/离开/发送会中消息（#645）**：
  catalog 同步 2026-08-24（1737→1740，+3 APIs）。`openlark-meeting`
  `vc/v1/bot` 新增 `JoinBotRequest` / `LeaveBotRequest` / `SendBotMessageRequest`，
  对应 `POST /open-apis/vc/v1/bots/{join,leave,message}`。凭证默认 User+Tenant。
  现有 `events` / `user_active_meeting` 读接口未改。

- **websocket：callback 型事件处理器业务响应通道（#632）**：新增
  `CallbackEventHandler` trait（`handle` 返回 `Option<serde_json::Value>`）与
  `EventDispatcherHandler::register_callback(key, handler)`。卡片回传交互
  （`card.action.trigger`）等 callback 型事件的业务响应（如 `{"toast": {...}}` /
  `{"card": {...}}`）现经 ACK 帧 `data` 字段以 base64(JSON) 写回服务端（3 秒内），
  对齐官方 Go `OnP2CardActionTrigger` / Python `register_p2_card_action_trigger`
  的双 handler map 形态：callback 命中即短路，不再落 raw 处理器；`payload_sender`
  转发不受影响。既有 `EventHandler` / `register_raw` / `do_without_validation`
  签名不变，纯增量公开 API。

### Changed

- **catalog：同步 2026-09-21 飞书 API 目录（#678）**：
  live 二次导出与 watch 快照一致（基准 1752 → 当前 1751；新增 0 / 删除 1 / 字段变化 0）。
  - 刷新 `api_list_export.csv`：删除 id `7563551656446263298`
    （获取客户端设备认证信息 /
    `GET:/open-apis/security_and_compliance/v2/device_records/mine`）。
  - **device_records.mine**：live 目录列表已无。CSV 与 live 对齐移除该行；
    **SDK 公开 API 默认冻结保留**（`openlark-security`
    `device_records.mine` 不删不改），按「catalog 外 extra 实现」口径处理
    （#581 同款），不触发 missing 补齐。

- **websocket：SessionState 收敛 CloseIntent + harness 瘦身（#641）**：
  `SessionState{Active,Closing,Closed}` × `CloseIntent{None,WithoutReason,WithReason}`
  两个必须手工对齐的字段收为 `SessionState::Closing(Option<WsCloseReason>)`。
  stream 错误与 outcome 错误的 reason 保留镜像块收敛为单一
  `fail_preserving_close_reason`。两枚举均私有，`InvalidStateKind` /
  `WsClientError` 公开面不变。`full_session_tests` 删除被 #640 新层替代的
  15 个用例（1478 → ~622 行），保留 B 组 6 个墙钟测试与 C 组 3 个端点发现测试。

- **deps：升级 h2 0.4.14 → 0.4.16（RUSTSEC-2026-0258）**：修复空 DATA 帧无界排队。

- **tools：weekly/full 字段核对无 `--crate` 时扫描量为零（#638）**：
  新增 `run_field_verify_ci.py` 作为 weekly/full 唯一入口：显式 `--crate`
  产物仍在 output-dir 根（`summary.json` + `<crate>.md`）；全仓按
  `api_coverage.toml` 逐 crate `--crate`（子目录）并合并 summary。coverage
  清单为空则非零退出。CLI 无 `--crate` 默认路径不改。

- **tools：Rust 合约提取收口为单一深 module（#636）**：`verify_api_fields`
  删除内嵌提取栈（~105 行，正则停在首个 `}`、不认 `rename_all`），改为库消费
  `api_contracts.rust_source`——`extract_structs` 成为唯一分组提取 interface，
  `FieldInfo`/`StructFields` 模型移入 `models.py`。共享层修复与增强（两 CLI 同时
  受益）：struct 体改为括号配平提取（平衡花括号的 doc 注释不再截断字段）；类型
  整行捕获修复 `HashMap<String, String>` 逗号截断（161 处）；`#[serde(rename)]`
  可跨 doc 注解生效；`std::option::Option` 前缀识别为选填；`__` 前缀内部字段
  全局跳过；新增 `matches_struct_suffix` 支持版本尾缀命名（`*BodyV4`/`*ResponseV1`，
  workflow 244 个字段恢复可见）；multipart 表单字段（Meta struct/`json!` 字面量）
  以 `MultipartForm` 合成分组进入字段核对（二进制 `file` 通道除外——官方
  request_body 字段表不列它，live 实证）。响应对比改为 `*Response` 优先、
  `*Result`/`*Resp`/`*ResponseData` 兜底的确定性选择（auth 域 10 个
  `*ResponseData` 唯一响应 struct 的文件恢复对比能力）。提取语义测试迁入
  `test_validate_api_contracts_rust_source.py` 并补新语义正测；对拍验证：全仓
  新旧提取 diff 零意外回归，1,628 个 API quick 模式问题集零漂移；两个 multipart
  API live full 模式实跑通过。另发现既有 bug 另案跟踪（#638：weekly 门无
  `--crate` 调用时扫描量为零）。
- **websocket：Session 读写 seam 泛型化 + 内存 adapter，session 级测试下沉（#640，
  ADR-0006）**：`Session` 泛型于底层字节流（`Session<S: AsyncRead + AsyncWrite +
  Unpin + Send + 'static>`，字段为 `WebSocketStream<S>` split 半部）——生产实例化
  `MaybeTlsStream<TcpStream>` 不变（client.rs 类型推断吃掉泛型，`LarkWsClient::open`
  签名零变化，公开 API 零变化）。新增 `session_behavior_tests`（`#[cfg(test)]`
  内联，`tokio::io::duplex` + `from_raw_socket` 双侧成帧）：16 个用例覆盖状态机
  核心行为（close reason 保留、违约帧不覆盖原因、乱序/不完整/越界多包扣留、
  BacklogFull、串行派发、panic 传播、超大帧守卫（精确断言 `Capacity(MessageTooLong)`，
  宽三选一在守卫失效时会被解码错误兜住）、malformed pong）与 **callback ACK
  session 级 round-trip**（base64 data 经真实 sink→对端逐字节验证，#634 缺口）。
  同步以 channel/gate 原语替代 `thread::sleep` 排序、负向断言以后到事件的 ACK 作
  正向同步点；串行派发用例以 500ms 有界反证窗口观察（「证明串行」的消极性质与
  零等待不可兼得）。full_session_tests 24 测原样保留作 parity。随附
  ADR-0006；ADR-0003 状态头回写 Accepted（实施早已落地，纯漂移修复）。

- **tools：删除休眠回归锁与平行 URL 解析器，fetch 栈就近 schema_cache（#635）**：
  删除 `tools/check_api_urls.py`（659 行激进 URL 解析器，与 `rust_source` 的对齐仅靠
  注释维持，零 CI/justfile 引用）；删除 7 个休眠验收测试（~1,046 行，断言冻结在历史
  issue 事实上、无任何 runner 收集，含 `test_p1_platform_clear_or_disprove` /
  `test_p2_selective_slice` 两条文档化回归锁）及其 docs 提及；`official.py` 死代码清理
  （`split_method_path`、重复 `re.sub` 行）；`fetch_detail_payload` 等取数栈自
  `api_contracts/official.py` 搬至 `tools/schema_cache/fetch.py`（唯一生产消费者是
  schema_cache，codegen/okr v2 批量预取不受影响），`official.py` 回归纯 catalog seam。

- **websocket：ACK data 对齐官方 base64 wire 格式 + card 帧文档化（#631）**：
  长连接数据帧应答（ACK）payload 的 `data` 字段由 serde 对 `Vec<u8>` 默认的 JSON 数组
  （`[1,2,3]`）改为 **base64 字符串**，与官方 SDK 一致（Go `[]byte`+`json.Marshal`、
  Python `base64.b64encode`、Node `Buffer.toString("base64")`）；`Serialize`/`Deserialize`
  对称（往返一致），无业务数据时省略 `data` 字段（Python/Java/Node 行为），序列化失败
  fallback 不再输出 `"data":[]`。`base64` 为 `websocket` feature 下的 optional 依赖。
  `type=card` 数据帧维持跳过（官方 Go/Python/Java/Node SDK 一律直接丢弃、不回 ACK），
  由 `debug!` 升级为 `warn!` 并在代码注释记录官方依据；新版卡片回调
  （`card.action.trigger`）官方路径是 `type=event` 帧 + payload `header.event_type`，
  已由 `EventDispatcherHandler` 按 `event_type` 路由支持（补官方 schema 2.0 fixture 测试）。

- **tools：字段核对跳过多分表单内部元数据 / 放宽「代码更严」门禁**：
  `verify_api_fields` 提取 Body 时跳过 serde 名以 `__` 开头的字段（如 multipart
  `__file_name`）；「文档选填但代码非 Option」由 warning 降为 info，不再阻断 `--fetch-docs`
  门禁（保留提示，避免有意更严建模被误拦）。

- **websocket protobuf 打包修复（#605）**：恢复 `lark-websocket-protobuf` 为 workspace
  权威发布源并准备 `0.1.2`；将 `pbbp2.proto` 的生成代码随 crate 提交和打包，移除默认
  `build.rs`、`prost-build` 与消费者侧 `protoc` 系统依赖。公开路径
  `lark_websocket_protobuf::pbbp2::{Frame, Header}` 和消息字段保持兼容；新增从 `.crate`
  解包后在无 `protoc` 环境构建的回归测试。实际 crates.io 发布仍需 owner 在合并后执行。

- **ADR-0002 lock-in（#584）**：代码迁移已在 main；本项补治理半边——
  `docs/adr/0002-auth-concern-concentration.md` 状态 → **Accepted**（残差空）；
  `ARCHITECTURE.md` / `openlark-core/AGENTS.md` 鉴权归属对齐 `auth/{policy,acquisition,app_ticket}`；
  新增结构回归锁 `crates/openlark-core/tests/adr0002_locality_lock.rs`
  （policy 不回迁 Transport、resend 不经 ad-hoc client、AuthHandler 不回迁 request_execution、
  无公开 resend escape hatch、ADR 状态）。无公开 API 变更。

- **catalog：同步 2026-07-27 飞书 API 目录（#581）**：
  live 二次导出复核与 issue 快照一致（基准 1739 → 当前 1736；新增 0 / 删除 3 / 字段变化 7）。
  - 刷新 `api_list_export.csv`：合并 approval subscription 文档路径重命名与 charging 回填、
    IM「搜索消息」与 VC bot 读接口的计费/`supportAppTypes`/`name` 元数据变化；`url` 列未改写。
  - **message_cot（create/complete/update）**：live 目录列表已无，但官方 `docPath` 仍 HTTP 200。
    CSV 与 live 对齐移除三行；**SDK 公开 API 默认冻结保留**（`openlark-communication` im/v1
    message_cot leaf 不删不改），按「catalog 外 extra 实现」口径处理，不触发 missing 补齐。
  - 可选：approval instance/task subscription 模块 `docPath` 注释对齐新 `fullPath` slug；
    wire method/path 与 Request/Response 形状不变。

### Fixed

- **release：`publish-workspace.sh` 识别已发布版本的 Cargo 新文案**：
  `lark-websocket-protobuf` 0.1.2 已在 crates.io。Cargo 1.84+ 在真正上传前以
  `already exists on crates.io index` 失败（不再只靠服务端 `is already uploaded`）。
  脚本两种文案都继续后续 crate，避免 0.21 发布停在发布顺序的第一个包。

- **webhook：出站签名改为飞书空消息 HMAC（#686）**：`sign` 使用
  `base64(HMAC-SHA256(key="{timestamp}\n{secret}", message=""))`，与自定义机器人
  官方算法一致。此前 key 与 message 对调，签名校验会被拒绝。

- **auth：tenant token 缓存键纳入租户上下文（#684）**：缓存键同时哈希
  `tenant_key` 与 `app_ticket`，票据轮换后不再复用旧 tenant token。

- **websocket：未处理事件不再物化整段 JSON（#683）**：分发器只解析事件信封以取得
  `event_type`，命中处理器后才把原始 payload 交给 `handle`，不再预先把整段事件
  解析成 `serde_json::Value`。

- **ai：合同抽取上传大小上限（#682）**：`field_extraction` 在发往 Transport 前拒绝
  达到 10MiB 边界的 `file`（上限 `10 * 1024 * 1024 - 1` 字节）。

- **api：必填列表非空校验 + 快速模式假阳性（#646）**：
  批量删除补充信息在空 `user_ids` 时于 Transport 前返回校验错误。
  `detect_suspicious_patterns` 认字段级 `validate_required!`（与
  `validate_required_list!` / `{field}.is_empty()` 同等效力）；
  `skip_serializing_if = "Vec::is_empty"` 的可选列表不再报
  `missing_list_validation`。人员组成员 write 的空 add/remove 仍为合法 no-op。

## [0.20.0] - 2026-07-27

> Content freeze for the 0.20 release window (parent #566). Package identity + dated
> section filled by packaging ticket (#573). GitHub Release body is extracted from this
> section by `.github/workflows/release.yml` — this is the source of truth for 0.20 notes.
> Consumer upgrade path: `docs/migration-guide.md` → **OpenLark 0.20**.

### Changed (Breaking)

- **docs：`BaikeApiV1` 从 `LingoApiV1` 别名拆为独立 catalog enum（#568）**：
  历史上 `BaikeApiV1` 是 `pub use LingoApiV1 as BaikeApiV1`，variant 集合与 lingo 完全一致，
  且路径前缀错误落在 `/open-apis/lingo/v1/`。现改为独立 enum（`common/api_endpoints/baike.rs`），
  仅覆盖 baike CSV 中的 13 个端点，路径前缀为 `/open-apis/baike/v1/`。
  - **影响**：对 `BaikeApiV1` 做 exhaustive `match` 的代码会因 variant 集合变小而编译失败；
    依赖「baike 与 lingo 同构」或 lingo-only variant 的调用需改用 `LingoApiV1`。
  - **迁移**：

    ```rust
    // before — BaikeApiV1 是 LingoApiV1 的别名（含 lingo-only variants / 错误 lingo 路径）
    use openlark_docs::common::api_endpoints::BaikeApiV1;
    let _ = BaikeApiV1::EntityDelete("id".into()); // lingo-only，现已不在 BaikeApiV1

    // after — baike 用独立 catalog；lingo 专用 variant 改走 LingoApiV1
    use openlark_docs::common::api_endpoints::{BaikeApiV1, LingoApiV1};
    let _ = BaikeApiV1::DraftUpdate("draft_id".into()); // /open-apis/baike/v1/drafts/{id}
    let _ = LingoApiV1::EntityDelete("id".into());     // /open-apis/lingo/v1/entities/{id}
    ```

### Added

- **workflow：高频 `create_task` helper（#572）**：
  新增 `WorkflowTaskCreate` 输入类型与 `WorkflowService::create_task`，在既有
  typed `CreateTaskRequest` 之上固化常见创建字段（标题/描述/截止/优先级/执行者/清单等），
  返回业务 `CreateTaskResponse`。不新增 feature、不引入 registry 或双客户端栈。
  覆盖：builder unit test、wiremock e2e、helper snapshot、`workflow_api_example` /
  `communication_workflows` 示例，以及 helper 边界文档。

- **ci(api-contracts)：docs 域 field strict gate（#569，0.20 首个 contract 域扩展）**：
  在 attendance field-monitor → strict（#534/#540）之后，将 live field 校验扩展到
  `openlark-docs`（ccm/base/baike/minutes，~214 API）并以 `--strict fields` 接入 CI
  `api-contracts` job。落地前 live 全量基线为 **0 ERROR**（仅 WARN：
  `W_*_FIELDS_UNRESOLVED` 与 1 条 `W_REQUIRED_REQUEST_FIELD_OPTIONAL`，不阻塞 gate）；
  无公开 API 字段 breaking。配套：`tools/tests/test_validate_api_contracts_ci_gates.py`
  钉死 CI 域清单；`docs/api-contract-validation.md` §1.5 记录域扩展表。

- **coverage：path denoise + classified missing reports（#567）**：
  `tools/validate_apis.py` 对 missing 报告区分 true gap / path noise / extra files；
  稳定发布 hard gate 阈值不降。文档见 `docs/typed-api-coverage.md`。

### Changed

- **coverage：seven platform P1 reads clear-or-disprove（#570）**：
  0.19 残留的 7 个 platform/tenant/trust-party P1「缺口」经 denoise 后证实为 path noise
  （实现已存在，报告路径公式误报）。无公开 API 变更；P1 true-gap 计数归零。

- **coverage：selective P2 path-noise reclassification（#571）**：
  helpdesk / mail / hr-OKR 若干 P2 路径噪声重分类；**不**追求 platform 100%。
  真缺口保留在 classified missing 报告中，hard gate 阈值不变。

## [0.19.0] - 2026-07-26

> Content freeze for the 0.19 release window (#557). Release date filled by version
> bump (#558). GitHub Release body is extracted from this section by
> `.github/workflows/release.yml` — this is the source of truth for 0.19 notes.
> Consumer upgrade path: `docs/migration-guide.md` → **OpenLark 0.19**.

### Changed (Breaking)

- **hr：删除 hire `common_models` 对共享原语的 deprecated re-export（#556，完成 #473）**：
  0.18 将 `I18nText` / `FlexibleText` / `IdNameObject` / `CodeNameObject` /
  `PaginatedResponse<T>` / `CatalogItem` / `LocalizedLabel` 提升到
  `openlark_hr::common::shared_models`，并在 `hire::hire::common_models` 经
  `#[deprecated] pub use` 再导出保留过渡周期。0.19 删除该 alias。
  hire 专属摘要类型（`ApplicationSummary` / `AttachmentMeta` / `NoteRecord` 等）
  仍在 `hire::hire::common_models`，路径不变。
  - **迁移**：

    ```rust
    // before
    use openlark_hr::hire::hire::common_models::I18nText;
    // after
    use openlark_hr::common::shared_models::I18nText;
    ```

- **core/client：飞书错误码解码断裂修复 —— `ApiError.raw_code` + 映射收敛（#544/#545/#546，ADR-0004）**：
  生产路径曾把飞书 9 位业务码（如 `99991663`）`as u16` 截断后再分类，导致 `ErrorCode` 恒为
  `Unknown`，`Display` 输出垃圾码。本批接通 `ErrorCode::from_code(raw_code)` 单路径，并收敛
  三条并行映射。与 ADR-0002（`apply_app_ticket` 收口）/ ADR-0003（`WsClientError` 收并）同属
  0.19 breaking 窗口；条目各自独立、不重复。
  - **`ApiError.status: u16` 移除，`raw_code: i32` 新增**（#544）：字段语义从「截断后的假 HTTP
    status」改为「原始错误码」（飞书 body `code` 或 HTTP 非 2xx 合成 status；与 `RawResponse.code`
    同为双域共槽）。`code: ErrorCode` / `endpoint` / `message` / `source` / `ctx` 保留。
    `Display` 打印 `raw_code`。`Response::decode` 传 `raw.code` 原值，去掉 `as u16`。
  - **构造器签名 `u16` → `i32`**（#544）：自由函数 `api_error`、`CoreError::api` /
    `CoreError::api_error`、client 转发壳 `openlark_client::error::api_error`、prelude 宏
    `api_err!`、`ErrorBuilder::status(u16)` → `ErrorBuilder::raw_code(i32)` 同步改收完整
    `i32`，经 `ErrorCode::from_code(raw_code)` 不截断分类。
  - **retry 谓词切 `ErrorCode` variant**（#545，行为等价回归）：`CoreError::is_retryable` /
    `retry_delay` 对 `Api` 不再匹配 `raw_code` 数值范围，改 `self.code().is_retryable()`
    （覆盖 `TooManyRequests` + 5xx 族）。延迟公式保持 `1 << attempt.min(5)` 秒，**不**换成
    `suggested_retry_delay`（后者对 429 固定 60s）。HTTP 合成 429/5xx 仍可重试；飞书业务码
    仍不可重试。
  - **删除死映射**（#546）：`ErrorCode::from_feishu_code(i32) → Option`（`from_code` 飞书臂的
    子集复刻）与 `openlark_client::error::from_feishu_response`（测试外零调用，内含第三份
    category→status magic）。三条路径收敛为一条：`ErrorCode::from_code(raw_code)`。
  - **迁移（before → after）**：

    ```rust
    // 1) 读字段：status → raw_code / code
    // before
    if let CoreError::Api(api) = &err {
        let _ = api.status; // u16 截断垃圾（99991663 → 49263）
    }
    // after
    if let CoreError::Api(api) = &err {
        let raw = api.raw_code;                 // i32 原样：99991663
        let kind = api.code;                    // ErrorCode::TenantAccessTokenInvalid
        assert_eq!(kind, ErrorCode::TenantAccessTokenInvalid);
        let _ = raw;
    }

    // 2) 构造：api_error / CoreError::api* / api_err! 参数 u16 → i32（勿再 as u16）
    // before
    let _ = api_error(99991663u32 as u16, "/open-apis/...", "token invalid", None);
    // after
    let _ = api_error(99991663, "/open-apis/...", "token invalid", None);

    // 3) ErrorBuilder：.status(u16) → .raw_code(i32)
    // before
    let _ = ErrorBuilder::new(BuilderKind::Api).status(404).message("not found").build();
    // after
    let _ = ErrorBuilder::new(BuilderKind::Api).raw_code(404).message("not found").build();

    // 4) from_feishu_code 删除 → from_code（未知为 Unknown，非 None）
    // before
    // let opt: Option<ErrorCode> = ErrorCode::from_feishu_code(code);
    // after
    let kind = ErrorCode::from_code(code); // 未知 → ErrorCode::Unknown

    // 5) from_feishu_response 删除 → core/client api_error 或 CoreError::Api
    // before
    // let err = openlark_client::error::from_feishu_response(...);
    // after
    let err = openlark_core::error::api_error(raw_code, endpoint, message, request_id);
    ```

- **hr/attendance：`user_daily_shift` 族 3 API 字段对齐飞书官网 schema（#533）**：
  `batch_create`（`shifts`→`user_daily_shifts`[{group_id,shift_id,month,user_id,day_no,is_clear_schedule}]，加可选 `operator_id`）、
  `batch_create_temp`（`TempShift`→`user_tmp_daily_shifts`[{group_id,user_id,date,shift_name,punch_time_simple_rules[{on_time,off_time}]}]）、
  `query`（`start_date`/`end_date`(i64)→`check_date_from`/`check_date_to`(i32 yyyyMMdd)，`user_ids` 改必填）。
  ⚠️ 原 `date` 为 i64 时间戳，官网实为 `month`/`day_no`/`date` 的 int32（yyyyMM/yyyymmdd）；响应 items schema 官网未完整给出，透传 `Value`。
  **迁移**：`UserDailyShift`/`TempShift`→`UserTmpDailyShift` 字段重构、`QueryRequest::new` 签名变（详见各 API docPath）。

- **hr/attendance：`user_task_remedy` 族 2 API 字段对齐飞书官网 schema（#533）**：
  `create`（`original_time`/`remedy_time`(i64)→`remedy_date`(i32 yyyyMMdd)/`punch_no`/`work_type`/`remedy_time`(string `yyyy-MM-dd HH:mm`)，删臆测的 `original_time`）、
  `query`（`user_id`/`start_time`/`end_time`/分页→`user_ids`(必填)/`check_time_from`/`check_time_to`(string 秒级时间戳)/可选 `check_date_type`/`status`）。
  响应 items schema 官网未完整给出，透传 `Value`。
  **迁移**：`CreateRequest::new` / `QueryRequest::new` 签名变；`RemedyRecord` 删除（响应透传 `Value`）。

- **hr/attendance：`leave_accrual_record/patch` 字段对齐飞书官网 schema（#533）**：
  `record_id`/`remaining_days` → 必填 `leave_granting_record_id`/`employment_id`/`leave_type_id`/`reason`(Vec<{lang,value}>)+可选 `time_offset`/`expiration_date`/`quantity`。
  `leave_id` 改为 path 参数（原 `record_id` 同时作 path+body，官网 body 无 record_id）。响应 `record` object schema 未完整给出，透传 `Value`。
  **迁移**：`PatchRequest::new` 签名变（`leave_id` path + 4 必填 + `reason`）；新增 `LangText`。

- **hr/attendance：`user_approval/query` 字段对齐飞书官网 schema（#533）**：
  `user_id`/`approval_type`/`start_time`/`end_time`/分页 → 必填 `user_ids`/`check_date_from`/`check_date_to`(i32 yyyyMMdd)+可选 `check_date_type`/`status`/`check_time_from`/`check_time_to`。
  响应 `user_approvals` items schema 未完整给出，透传 `Value`。
  **迁移**：`QueryRequest::new` 签名变；`UserApproval` 删除（响应透传）。

- **hr/attendance：`user_stats_view/update` 字段对齐飞书官网 schema（#533）**：
  `view_id`/`name`/`field_ids`/`is_default` → 必填嵌套 `view: { view_id, stats_type, user_id, items[{code, child_items[{code,value}]}] }`；`user_stats_view_id` 作为 path 参数。
  响应 `view` object schema 未完整给出，透传 `Value`。
  **迁移**：`UpdateRequest::new` 签名变（path id + `UserStatsView`）；新增 `UserStatsView`/`UserStatsViewItem`/`ChildItem`。

- **hr/attendance：`approval_info/process` 请求/响应字段对齐飞书官网 schema（#527，parent #526）**：
  原请求体发 `approval_instance_id`/`result`/`comment`、响应为扁平
  `success`/`approval_instance_id`，与飞书官网当前 schema 不符，真实调用被服务端拒绝
  （必填字段缺失 / 字段名错误）。本地 wiremock 测试因 mock 抄自错误实现而全绿，掩盖了 drift。
  对齐官网（详情接口 `apiSchema`）：请求体必填 `approval_id`/`approval_type`/`status`
  （删臆测的 `comment`），响应改嵌套 `approval_info: { approval_id, approval_type, status }`。
  **迁移**：`ProcessRequest::new(config, approval_instance_id, result)` + `.comment(..)`
  → `ProcessRequest::new(config, approval_id, approval_type, status)`；
  `ProcessResponse { success, approval_instance_id }`
  → `ProcessResponse { approval_info: ApprovalInfo { approval_id, approval_type, status } }`。

- **hr/attendance：`archive_rule/del_report` 请求/响应字段对齐飞书官网 schema（#528，parent #526）**：
  原请求体发 `archive_rule_id`/`employee_ids`/`stat_dates`、响应 `success`/`deleted_count`，
  与飞书官网当前 schema 不符，真实调用被拒（缺必填 `month`/`operator_id`）。本地 wiremock 测试
  因 mock 抄自错误实现而全绿，掩盖了 drift。对齐官网（详情接口 `apiSchema`）：请求体必填
  `month`/`operator_id`/`archive_rule_id`（可选 `user_ids`），响应 `data` 为空对象
  （删臆测的 `success`/`deleted_count`）。
  **迁移**：`DelReportRequest::new(config, archive_rule_id, employee_ids, stat_dates)`
  → `DelReportRequest::new(config, month, operator_id, archive_rule_id).user_ids(..)`；
  `DelReportResponse { success, deleted_count }` → `DelReportResponse {}`（官网 `data` 为空对象）。

- **hr/attendance：`archive_rule/upload_report` 请求/响应字段对齐飞书官网 schema（#529，parent #526）**：
  原请求体发 `archive_rule_id`/`reports`（嵌套 `employee_id`/`stat_date`(i64 时间戳)/`field_data`/`field_id`）、
  响应 `success`/`inserted_count`/`updated_count`/`failed_count`/`failed_employee_ids`，与飞书官网当前 schema
  不符，真实调用被拒。对齐官网（详情接口 `apiSchema`）：请求体必填 `month`/`operator_id`/`archive_rule_id`
  + 嵌套 `archive_report_datas: [{ member_id, start_time, end_time, field_datas: [{ code, value }] }]`
  （⚠️ 原 `stat_date` 是 i64 时间戳，官网实为 `start_time`/`end_time` 的 `yyyyMMdd` 字符串），
  响应改 `invalid_code`/`invalid_member_id`。
  **迁移**：`UploadReportRequest::new(config, archive_rule_id, reports)`
  → `new(config, month, operator_id, archive_rule_id).archive_report_datas(..)`；
  `ReportData`/`FieldData` → `ArchiveReportData`/`ArchiveFieldData`
  （`employee_id`→`member_id`、`stat_date`→`start_time`/`end_time`、`field_id`→`code`）；
  `UploadReportResponse { success, inserted_count, ... }` → `{ invalid_code, invalid_member_id }`。

- **core：删除 `auth::app_ticket::apply_app_ticket`（ADR-0002）**：
  全仓零外部调用者（仅 core 内 `http.rs::do_request` 触发 app_ticket 恢复时调用），
  却以 `pub` 暴露在公开 API 表面。鉴权 concern 浓缩进 `auth/` 时一并收口：恢复逻辑
  改为 `auth::app_ticket::recover_app_ticket_if_needed`（条件 `code==10012` + 动作）
  + `resend_app_ticket`（`UnifiedRequestBuilder` bootstrap 旁路），两者均 `pub(crate)`；
  `pub mod app_ticket` 一并收紧为 `pub(crate)`（删 `apply_app_ticket` 后模块无 pub 项，
  mod 路径不再对外可达，零实际影响）。
  **行为改进**：resend 不再走绕过 `UnifiedRequestBuilder` 的 ad-hoc `config.http_client().post()`
  路径，拿到标准 header/timeout；`Transport::do_request` 按名委托恢复、不再编码业务错误码。
  迁移：无外部消费者；曾直接调 `apply_app_ticket(config)` 的代码改由 `Transport::request`
  自动触发恢复，或（core 内部）`auth::app_ticket::resend_app_ticket`。

- **client：删除 speculative registry / traits / lazy 接口层（#471）**：
  移除零外部消费者的公开表面；client crate 只保留 capability catalog 的
  Client-construction 半边，不再维护 registry 诊断半边。
  - **删除**：`registry/`（`DefaultServiceRegistry` / `ServiceRegistry` /
    `ServiceEntry` / `ServiceMetadata` / `RegistryError` / `RegistryResult`）、
    `traits/`（`LarkClient` / `ServiceTrait` / `ServiceLifecycle`）、
    `lazy.rs`（`LazyService` / `LazyClientTrait`）、`client/error_handling.rs`
    （`ClientErrorHandling` trait）、`Client::registry()`、`error::registry_error()`、
    `From<RegistryError>`、catalog 的 5 个诊断字段
    （name/description/dependencies/provides/priority）、
    `expected_capability_names_from_features` oracle。
  - **保留**：catalog 的 Client 字段投影（`feature`/`field`/`ty`/`doc`/`init`）+
    `openlark-capability-unique` trybuild crate（字段唯一 / feature↔field 不漂移 /
    禁用 feature 不产字段，均编译期保证）。`mismatch_capability_name` UI 用例替换为
    `mismatch_feature_field`——`name` 字段移除后，漂移检查从 name↔field 升级为
    feature↔field（后者有 runtime 后果：字段被错误门控；#471 review P1）。
  - 4 个 tautological `catalog_contract_*` 测试（~430 行，单源 catalog 断言自身）
    替换为 1 个接线测试（`with_checked_core_config` 跑通 + 字段数 == feature 数）
    + 既有的 Client 公开字段顺序锁（#423，非 tautological）。
  - **迁移**：仅走 `client.<domain>` 字段访问的代码零影响；使用 `Client::registry()` /
    prelude 导出的 trait / `registry_error()` 的代码需移除这些调用。

- **core：`Transport::do_send` 收为 `pub(crate)`（#478）**：
  全仓零外部调用者（仅 core 内 `do_request` 调用 + 一处注释引用），却以 `pub`
  暴露在公开 API 表面。收紧后接口诚实反映「core 内部 HTTP 发送实现细节」，
  不再误导外部消费者当作稳定入口。纯可见性变更、无行为影响；唯一外部可观察
  效果是从公开 API 移除该函数。

- **core：删除 `AsyncApiClient` / `SyncApiClient` 死 trait seam（#504）**：
  `openlark-core::api::traits`（`AsyncApiClient` / `SyncApiClient` 两个 trait）
  全仓零 adapter、零调用方——没有 `impl`、没有泛型消费者、没有注入点。每个
  leaf 直接调 `Transport::request_typed`，不存在需要 client trait 抽象的第二条
  执行路径。整模块删除（含仅此一处需要的 `#![allow(async_fn_in_trait)]`）+
  `api::mod` 的 `pub use` + `api::prelude` glob（连带清除 crate 根 `prelude`
  的 re-export）。`Transport` 成为无歧义的唯一执行 module。
  - **不走废弃周期**：废弃周期唯一目的是预先警告下游调用方，而这两个 trait 全仓
    零消费者（无 `impl` / 无注入点）→ 无对象可警告；且本条目属未发布的 0.19 窗口
    （无已发布兼容性需保留）。先例：#471 删 speculative trait seam（同为零消费者
    直删、未援引例外条款）+ ADR-0001。
  - **迁移**：以上 trait 从未在 README / 示例 / 文档主推（仅经 `api::prelude`
    glob 暴露，无主推用法）；`use ...AsyncApiClient` / `impl AsyncApiClient`
    的代码需移除（仓内零引用）。`Transport::request_typed` / leaf builder /
    `api::prelude` 其余类型不受影响。

- **core：`Response::into_result` 删除，`decode` 收为唯一 finisher（#505）**：
  自 #486（`extract_response_data` 自由函数收敛为 `Response::decode`）起，
  `into_result` 生产零调用——仅 2 个错位的 `openlark-auth` 测试调用，且其一断言
  旧的「成功（code=0）无 data 误报为 api 错误」行为（#470 user-story-12 刻意修掉）。
  删除即收口二者在「成功 code=0 但无 data」上的设计分歧（`into_result` 返 `Api`、
  `decode` 返 `Validation`——后者才是真正的抽取失败语义）。`Response<T>` 只剩唯一
  finisher，正确行为由核心 `decode_*` 测试单点覆盖（auth crate 不再重复）。
  - **不走废弃周期**：零消费者公开方法 → 废弃周期无对象可警告；且属未发布 0.19 窗口。
    先例：#504（同型零消费者 seam 直删）+ #471。
  - **迁移**：`response.into_result()` 改为 `response.decode(context)`。leaf 请求走
    `Transport::request_typed`，不直接调 finisher，不受影响。

- **core：退役死 helper `ensure_success` + 修正 `request_typed` doc + #505 遗留清理（#506）**：
  `ensure_success`（无 `data` 接口的 `code==0` 成功判断 helper）自 #470 leaf 全量迁入
  `Transport::request_typed` 后生产零调用——删除/空成功类 API 改由响应类型的
  `ApiResponseTrait` 声明解码策略，经 `request_typed` / `Response::decode` 收口，不再走
  `request` + `ensure_success`。core 删 `api::helpers::ensure_success` + `api` 模块
  re-export 会让 9 个业务 crate 的 `common::api_utils` re-export shim 断编译，故 core
  删除与 9 shim 更新（workflow / communication / application / helpdesk / mail / docs /
  platform / meeting / cardkit，去 `ensure_success` re-export + 模块 doc 同步）于本条
  原子落绿。同步重写 `Transport::request_typed` doc 为「双入口分工」叙述（删除/空成功类
  API 走 `request_typed`；`Transport::request` 仅留给需要原始 `Response<T>` 的下载 / 自定义
  抽取路径），删除旧 doc「删除类 API 用 `request` + `ensure_success`」的谎言。
  - **不走废弃周期**：零消费者 helper（全仓 0 调用方）→ 废弃周期无对象可警告；且属未发布
    0.19 窗口。先例：#505（`into_result` 同型零消费者直删）。
  - **#505 遗留清理**：`tests/unit/auth/auth_validation_tests.rs`（未接线的死副本）删 2 个
    引用已删 `into_result` 的冗余测试 + 去 `Response` import（镜像 live 文件
    `crates/openlark-auth/tests/auth_validation_tests.rs`；整棵 `tests/unit/` 死树处置另案）；
    `ARCHITECTURE.md` 4 处 `into_result` 设计示意伪代码标注历史叙述。
  - **迁移**：`ensure_success` 从未在 README / 示例主推（仅经 `common::api_utils` re-export
    暴露）；使用 `crate::common::api_utils::ensure_success` 的代码需改走
    `Transport::request_typed`（由响应类型声明解码策略）。`serialize_params` 不受影响。

- **hr：删除 7 个 dead config-holder facade（#474）**：
  `Hire` / `Attendance` / `Corehr` / `Payroll` / `Performance` /
  `CompensationManagement` / `Ehr` 是纯 config holder（仅 `new()` + `config()`），
  命中 ADR-0001 五项判据的 0 项（无 feature 门控 / 无版本路由 / 无路径绑定 / 无扇出 /
  无真 helper）。删除 7 struct + `HrClient` 的 7 个 pub 字段 + 7 次 `config.clone()`
  样板。`Okr` 保留（有 `v2()` 真路由）。HR 全域统一为 config-direct 直路径
  （`client.hr.config()` 构造 leaf），消除「这个域用 fluent 还是直路径？」的歧义。
  - **迁移**：`client.hr.attendance` / `.corehr` / `.hire` 等字段访问改为
    `client.hr.config()` 直达 `Config` 构造 leaf 请求（lib.rs 文档的 canonical 写法）；
    仅走这些字段的 `.config()` 的代码改为 `client.hr.config()`。`client.hr.okr.v2()`
    不受影响。
  - 先例为 ADR-0001 docs crate 砍 5 个 config-holder 子客户端（#365）；HR 不在原
    ADR scope，本次把同判据延伸到 HR。

- **security：删除零消费者的风险评估装置（OpenSpec `2026-07-22-drop-security-risk-apparatus`）**：
  `SecurityErrorExt` / `SecurityEvent` / `SecurityErrorAnalyzer` +
  `analyze_security_risk` / `SecurityRiskAssessment` / `SecurityRiskLevel` /
  `SecurityRiskType` / `SecurityAction` / `ComplianceImpact` 全仓零生产调用者
  （仅 `error.rs` 自身测试使用），且不在 `lib.rs` / `prelude` re-export、无文档/示例
  指向。OpenLark 是库、无内建 telemetry/escalation sink，风险评估的唯一可能消费者是
  下游应用——零下游需求；保留即维护一条通往虚无的 hypothetical seam。整块删除。
  - **例外跳过废弃周期**（`PUBLIC_API_STABILITY_POLICY` line 141）：零消费者 + 非主推面
    → 废弃周期无对象可警告；先例 ADR-0001（v0.18 砍 pub 导航壳 + 迁移表）。连带移除
    `uuid` 依赖（仅 `SecurityEvent` 使用）。
  - **迁移**：以上类型从未在 prelude/示例主推；使用 `openlark_security::error::*` 中这些
    类型的代码需移除。`SecurityError` 别名 / `SecurityResult` / `SecurityClient` / ACS
    与安全合规叶子路径不受影响。
  - **注**：#477/#480 新增的 `SecurityRiskClassify` trait 同属 unreleased 且一并删除，
    对 0.19 消费者净零（从未发布）；原 `### Changed` 新增条目已随之移除。

- **hr：端点枚举 path-param 统一为 variant 携带（OpenSpec `2026-07-22-unify-hr-endpoint-path-params`）**：
  `api_endpoints.rs` 6 个端点从 Convention B（unit variant + URL 字面 `{}` + 叶子
  `.to_url().replace("{}", id)`）统一到 Convention A（`Variant(param) =>
  format!("/.../{param}")`，参数编译期检查）：`AttendanceApiV1::{UserFlowGet,
  FileDownload, LeaveAccrualRecordPatch, LeaveEmployExpireRecordGet, UserStatsViewUpdate}`
  + `FeishuPeopleApiV1::ProcessFormVariableDataGet`。B 丢类型安全、`{}` 是魔法串、
  叶子可能忘记 `.replace` 致坏 URL 静默发出；A 让缺参成编译期错误。
  - **行为逐字不变**：URL 字符串前后相同，6 个 wiremock e2e 测试不变即过。
  - **例外跳过废弃周期**（policy line 141 + ADR-0001 先例）：pub variant 形态 unit→tuple
    是 breaking，但 0 外部消费者（外部用 leaf builder）+ 行为保持 → 废弃周期无对象。
  - **迁移**：直接构造这些 variant（如 `AttendanceApiV1::UserFlowGet`）的代码需改为传参
    （`UserFlowGet(id)`）；走 leaf builder 的代码零影响。
  - **非目标**：不做全量 macro 深化（532 arm）或不采纳 `API_PATH_PREFIX`（另案）。

- **security：删除 `SecurityErrorBuilder` / `map_feishu_security_error` 0 消费者死代码（#500）**：
  `openlark-security/src/error.rs` 里两块 pub-but-undocumented 死代码——
  `SecurityErrorBuilder`（~20 个 domain 味错误构造器）与 `map_feishu_security_error`
  （飞书码映射）——全仓 0 外部调用者（仅 error.rs 自身测试互调），不在 `lib.rs` /
  `prelude` re-export、无文档/示例。security 叶子经 `Transport::request_typed →
  Response::decode → CoreError` 构造错误，复用 core 通用构造器，不走领域 builder。
  删除二者 + 4 个专属测试；`SecurityError = CoreError` 别名与 `SecurityResult` 保留
  （re-export 不变）。`dead-code-lint-hygiene` spec 的活面场景同步修正（#500 落实其
  「零消费者 pub 面 SHALL 删除」requirement）。
  - **不走废弃周期**（policy line 141 + ADR-0001 先例）：0 消费者 + 未文档化 + 非主推面
    （不在 prelude re-export）→ 废弃周期无对象可警告；且属未发布 0.19 窗口。先例：
    #504 / #505 / #506（同型零消费者 seam 直删）+ #471。
  - **迁移**：`use ...SecurityErrorBuilder` / `map_feishu_security_error(...)` 的代码需
    改用 core 通用构造器（`openlark_core::error::validation_error` 等）；仓内零引用。

- **client：ws 端点发现收口到 core `Transport`，`WsClientError` variant 收并（ADR-0003）**：
  ws_client 建连前的端点发现 POST 此前手搓一条绕过 `Transport` 的 reqwest 出口（自建
  client + 手解析 code/msg/data 信封 + 自带错误映射），是 ADR-0002 刚从 auth 拔掉的
  `fetch_token_via_http` 同形残留。收口到 `Transport::request_typed`（None-token
  bootstrap）：自动获得 tracing span / feishu_code 映射 / request_id；显式声明 `[None]`
  token 类型，避免默认路径拉取并附加多余 access token。WebSocket 升级（tungstenite）
  作为合理第二传输，保持独立。
  - **`WsClientError` 变更**：移除 `ServerError{code,message}` / `ClientError{code,message}`
    两 variant（端点发现独占、零外部消费者）；`RequestError` 负载由 `reqwest::Error`
    换为 `CoreError`（透传 request_id，旧 variant 不带）。`UnexpectedResponse` 与全部
    WS 会话 variant（`ConnectionClosed` / `WsError` / `HandlerPanicked` / `BacklogFull` /
    `InvalidStateTransition` / `ProstError` / `MalformedControlFrame` / `InvalidFrameMethod`）不动。
  - **删除**：端点发现的私有信封类型、`map_ws_api_error`（magic `1000040343` 拆分）、
    `extract_endpoint_response`（被 `Transport` 的 `RawResponse` + `Response::decode` 吸收）；
    openlark-client 不再直接依赖 `reqwest`（`cargo machete` 清点；仍作 core 传递依赖存在，
    `Cargo.lock` 与 msrv pinned lockfile 已同步）。
  - **行为改进**：端点业务错误（code!=0）现带 `request_id`（从 `X-Tt-Logid` 头提取）；
    端点 POST 与所有 Transport 响应一致地受 `Config::max_response_size` 守护（旧手搓路径
    无此守护；默认 100MB 对真实用户无影响，仅影响把上限设到小于端点 bootstrap 响应 ~200
    字节的极端值）。`full_session_oversized_frame_is_rejected` 的测试上限从 64 抬到 512
    （须大于端点 bootstrap 响应、仍远小于 4096 测试帧，测试意图不变）。
  - **不走废弃周期**（ADR-0001 / #504 先例）：被删 variant 零外部消费者 + 未发布 0.19 窗口。
  - **迁移**：`match` `WsClientError::ServerError` / `ClientError` /
    `RequestError(reqwest::Error)` 的代码改为 `RequestError(CoreError)`（仓内零引用）。

### Changed

- **process：退役 OpenSpec 工作流**：移除 `openspec/` 目录（24 capability specs + 39 archived changes + `config.yaml`，359 文件 / 15.5k 行）。审计确认 23/24 specs 的不变式已被 CI 机械化强制（ci.yml：cargo doc / clippy×3 / machete / token-contract / api-contracts / reqwest-boundary / dead-code-allows / missing-docs；`service-registry-validation.yml`；`workspace.lints`）或属已完成的历史记录（git + CHANGELOG 保留）；唯一无 CI 门禁的 `workspace-dependency-policy` 迁移为 AGENTS.md NOTES 一条 bullet；stale 的 `no-unused-deprecated`（断言 auth 保留已删的 deprecated 方法）直接删。OpenSpec 无 CI 强制、近期工作（#504–#507 / #513 / #500）已改走直 PR + CHANGELOG，保留只会持续漂移（如 `dead-code-lint-hygiene` stale scenario、AGENTS.md 断链）。**非破坏**：纯 process/文档，无 Rust 公开 API 改动。

- **hr：域无关 HR 原语提升到 crate root（#473）**：
  `I18nText` / `FlexibleText` / `IdNameObject` / `CodeNameObject` /
  `PaginatedResponse<T>` / `CatalogItem` / `LocalizedLabel` 这 7 个域无关原语
  从 `hire::hire::common_models`（1270 行）迁至新模块 `common::shared_models`
  （crate root），canonical 路径改为 `openlark_hr::common::shared_models::*`。
  `hire` 反过来从此处 import；6 个兄弟域（attendance/corehr/payroll/performance/
  compensation/ehr）按需 opt-in 即可获得 typed i18n，不再侧向伸手进 hire 子树或
  退回 `serde_json::Value`。先例为 `okr::okr::v2::common::models` 跨叶消重（#336）。
  - **非破坏（0.18）**：序列化形状逐字不变；`hire::hire::common_models` 经
    `#[deprecated]` 按名再导出这 7 个类型，保留一个过渡周期。0.19 已删除该
    alias（见上方 Breaking / #556）。

- **docs：API 实现模板修正 `extract_response_data` → `Transport::request_typed` doc-drift（#507）**：
  `docs/api-implementation-template.md` 仍教人 import + 调用 #486 已删的自由函数
  `extract_response_data`（模板早已坏）。改为展示真实 leaf 形态
  `Transport::request_typed(req, &config, Some(option), "中文名")`（与 `okr/objective/get`、
  `tasklist` 等现网 leaf 一致），删掉对应 import 与检查点项。`error-context-policy.md`
  引用的 operation *字符串* `"extract_response_data"`（由 `Response::decode` 经
  `set_operation` 发出）准确，不动。纯文档，无代码/rustdoc 改动。

## [0.18.0] - 2026-07-20

> WebSocket 公开 API 破坏性变更随 **0.18.0** workspace 版本一并发出（见下 Breaking）。

### Changed

- **client：收缩 registry / 删除 FeatureLoader（#437 / #423）**：
  `Client::registry()` 仅保留 listing / lookup / presence / 依赖图与不可变
  `ServiceMetadata`（name/version/description/dependencies/provides/priority）。
  移除 `get_service_typed`、`update_service_status`、`unregister_service`、
  `ServiceStatus`、条目 `instance` / 时间戳，以及空的 legacy catalog 与
  `FeatureLoader` 旁路初始化；bootstrap 只走 capability catalog。去掉
  仅服务于假 lifecycle 的 `chrono` 依赖。

- **client：剩余业务域迁入编译期能力目录（#436 / #423）**：
  `hr` / `ai` / `workflow` / `platform` / `application` / `helpdesk` / `mail` /
  `analytics` / `user` 亦由统一 `capability` catalog 生成；legacy
  `registry/catalog` 业务条目清空。修正 **AI** 诊断 `dependencies` 为 `["auth"]`，
  与 Cargo `ai = ["auth", ...]` 一致（不再误报 `communication`）。
  `Client::registry()` listing 与 catalog / Client 字段集合一致。

- **client：foundational 域迁入编译期能力目录（#435 / #423）**：
  `auth` / `communication` / `docs` / `cardkit` / `meeting` / `security` 的
  Client 字段与 registry 诊断元数据改由统一 `capability` catalog 生成，不再维护
  Client/registry 双声明。禁用 feature 时两处均不产生字段或 entry。

- **client：编译期能力目录 tracer（#434 / #423）**：新增 `capability` catalog，
  以 `bot` 为 tracer 起步；随后 #435/#436 将全部业务域迁入同一目录（见上）。
  启用对应 feature 时 Client 字段与 `registry.has_service` 一致；禁用时两处均无。

- **core：加深 `Transport::request` 请求执行（#422 / #430–#433）**：
  - 内部收敛为 `request_execution` 深模块（构建 + 认证 + 解码）；删除纯委托
    `ReqTranslator` 与一行式 `HeaderBuilder`。
  - `ApiResponseTrait` 增加 `requires_payload` / `from_binary` / `from_text` /
    `from_custom`；`ResponseFormat::Text|Custom` 不再静默走 Data 路径；Binary
    不再 `TypeId` 猜测。
  - **行为（0.18 可能波及业务 crate）**：Data/Flatten 在业务 `code==0` 时：
    - 缺少可解析的必需 payload → `Err`（不再 `Ok(data: None)`）。
    - 无 `data` 字段时**仅**通过 `ApiResponseTrait::empty_success()` 提供空成功
      （删除类空 struct 显式 `Some(Self {})`）；**不再**用「能否反序列化 `{}`」探测。
    - 无体成功请用 `()`（`requires_payload() == false`）。
  - 契约测试仅经 `Transport::request` + wiremock。
  - **decode 收尾（Codex review #451）**：`ResponseFormat::as_label` 收为
    `pub(crate)`；Binary/Text/Custom 先识别 HTTP 非 2xx 与业务错误 envelope，
    不再伪装 `code:0`；保留 `X-Request-Id` 等请求标识；Text 使用严格 UTF-8。

### Security

- **规范 Config 构造路径 + ACS/Compliance 迁移 + 旧壳最终收口（#444 / #445 / #446 / #447 + codex re-review）**：
  统一使用 `openlark_core::config::Config`（完整保留 token_provider、headers、timeout、retry 等）。
  - `SecurityClient::new(config: Config)` 为唯一公开构造入口（符合 CLIENT_NAMING_CONVENTION）。
  - SecurityServices 重复壳、SecurityConfig 及所有 legacy 转换已完全移除（P0 达成，无 shim）。
  - Projects 仅通过 Client 访问（顶层 re-export 收敛，强化 single-entry）。
  - 仅 `new` 存在；`from_config` 委托已删除。
  - 行为证据测试：provider/header 传播 + timeout/size 错误触发；测试避免读取存储 config 字段。
  - prelude / 文档 / CHANGELOG 统一到 canonical `new` 路径。
  **v0.18 破坏性变更**：删除 `SecurityConfig` 后，旧代码必须：
    `let cfg = Config::builder()... .build(); SecurityClient::new(cfg);`
  （或 root `client.security`）。

- **Client 构造统一校验 seam（#416 / #413）**：`ClientBuilder::build` 与
  `Client::with_core_config` 共用私有 `with_checked_core_config`——一律执行
  `Config::validate()`（凭据 / URL / Feishu·Lark 域名白名单 / retry）以及 Client
  特有的零超时拒绝（`req_timeout == Some(0)` 失败，`None` 允许）。修复
  `with_core_config` 此前可绕过域名白名单的 SSRF 缺口；非白名单域名须显式
  `allow_custom_base_url(true)`。删除 `client_build_config` 重复弱校验（#415 已将
  配置状态迁至 core `ConfigBuilder`）。校验文案以 core 规范为准（不保证与旧
  client 字符串逐字兼容）。

- **升级 anyhow 1.0.102 → 1.0.103**（修复 RUSTSEC-2026-0190）：1.0.102 的
  `Error::downcast_mut()` 在 `Error::context` 后调用时违反借用规则（UB）。patch 版本升级，
  无 breaking。CI security-audit（cargo-deny）恢复绿。

### Fixed

- **workflow Task v2 附件/评论契约对齐**：修正 7 个仍指向旧版
  `/tasks/{task_guid}/...` 路径的请求；附件上传改为官方
  `/attachments/upload` multipart 表单（`resource_type` / `resource_id` / `file`），
  评论更新改为 `PATCH /comments/{comment_id}` 与 `comment + update_fields` 嵌套请求体。
  同步补齐资源、分页、用户 ID 类型查询参数，并按飞书 Task v2 schema 重建附件与评论响应模型。

- **WebSocket 会话结果可观察（#426）**：`LarkWsClient::open` 在远端关闭或传输失败时
  通过 `Result` 返回 `ConnectionClosed` / `WsError`（此前会话几乎总是以
  `Ok(())` 结束）。新增本地 endpoint + WebSocket peer 的完整会话测试 seam。

- **WebSocket 数据帧单一会话路径（#427）**：分包组装 → 事件派发 → 同会话 sink
  写回；移除每帧临时 channel。完整会话测试覆盖多包乱序与缺包。

- **WebSocket 控制帧 / 心跳（#428）**：pong 经内部 `interpret_control_frame`
  解释并更新 ping 间隔；malformed pong / 非法会话状态经
  `MalformedControlFrame` / `InvalidStateTransition` 返回；心跳超时可测。

- **`allow_custom_base_url` 与构造入口一致性（#415–#416）**：Client 两条公开构造路径
  均完整传播自定义域名放行标志，并执行同一白名单规则。

- **`utils::create_config_from_env` 委托 core env 解释（#413 收尾）**：删除手写
  `OPENLARK_*` 二次解析，改为 `check_env_config` 预检 + `Config::from_env()`。
  与 `ConfigBuilder::load_from_env` / `ClientBuilder::from_env` 共用规则；未设
  `OPENLARK_ENABLE_LOG` 时与 core 一致默认为 `true`（此前该工具函数默认为 `false`）。

- **fix(platform)**: 移除 `openlark-platform` 四个 service（Admin/AppEngine/Directory/Spark）
  facade 与 intermediate 层多余的 `#[cfg(feature = "v1")]` 门控。此前 `default`/`full`
  feature 下 service 启用却暴露空壳 facade（四个 service 的全部 v1 API 实现被排除在标准构建外）。
  移除后 "service 启用 = API 可达"，与 hr/communication/meeting 一致。行为补全，非 breaking：
  仅让原本不可达的公开 API 变为可达，不移除任何符号。`v1` feature 保留（测试依赖）。

### Breaking

- **workflow Task v2 附件/评论旧契约移除**：
  `DeleteAttachmentRequest::new`、`GetCommentRequest::new`、
  `UpdateCommentRequest::new`、`DeleteCommentRequest::new` 不再接收服务端已移除的
  `task_guid` 路径参数；资源归属改由创建/列表/上传请求的 `resource_id` 表达。
  `AttachmentInfo` / `CommentItem` 及 create/get/update/delete 响应字段改为官方 v2
  envelope（如 `guid` / `id` / `comment` / `items`）。经导航 facade 调用时，
  `with_task(...)` 仍为 create/list/upload 注入任务资源 ID；get/update/delete 只需传附件或评论 ID。

- **client registry / FeatureLoader（#437）→ 0.18.0**：
  - 删除公开类型 `FeatureLoader`、`ServiceStatus`。
  - `ServiceRegistry` 只读：删除 `register_service` / `unregister_service` /
    `get_service_typed` / `update_service_status`（注册仅 `pub(crate)` 于
    `DefaultServiceRegistry`）。
  - `ServiceEntry` 仅含 `metadata`；`ServiceMetadata` 删除 `status` 字段。
  - `RegistryError` 删除只服务于已移除的运行时注册、依赖校验与
    `FeatureLoader` 路径的 `CircularDependency` / `MissingDependencies` /
    `InvalidFeatureFlag` 变体。
  - `list_services` 顺序稳定：`priority` 升序，同 priority 按 `name`。
  - 诊断请用 `has_service` / `get_service` / `list_services` /
    `get_dependency_graph`；能力真相来自 capability catalog。

  **严重正确性例外，跳过完整废弃周期**（对照
  `docs/PUBLIC_API_STABILITY_POLICY.md` Deprecation 策略：立即删除仅允许安全或
  **严重正确性**问题）。依据 parent #423：`get_service_typed` 在 instance 恒为
  `None` 时永不成功；`ServiceStatus` / `update_service_status` 与时间戳构成虚假
  lifecycle；`FeatureLoader` 与 Client 构造形成重复初始化入口并掩盖能力真相。
  上述三个 `RegistryError` 变体也仅表达这些已删除路径中的不可达状态；
  继续保留会系统性误导调用方（接口谎言），属严重正确性缺陷，故 0.18 与 WebSocket
  公开面收缩同档直接移除。**受影响范围**：直接构造或穷举匹配这些变体的代码。
  **迁移**：删除对 `FeatureLoader` / `ServiceStatus` /
  `get_service_typed` / `update_service_status` 的依赖；改用
  `client.registry().has_service` / `list_services` / `get_service`；从 `RegistryError`
  匹配中删除上述三个不可达分支，并仅处理保留的 lookup 错误。

- **WebSocket 公开面收缩（#429）与单一 Session（#421）→ 0.18.0**：`ws_client`
  仅 re-export `LarkWsClient` / `EventDispatcherHandler` / `EventHandler` /
  `WsClientError` / `WsClientResult` / `WsCloseReason` / `InvalidStateKind`。
  内部为单 `select!` 会话 + **串行** handler worker（`spawn_blocking`，保序）。

  **设计收缩，非常规废弃**（对照 `docs/PUBLIC_API_STABILITY_POLICY.md`：主动将
  实现渗漏移出 public API，属跨 minor 可接受的公开面收敛，而非安全/正确性紧急
  例外；0.18 直接移除而非先 `#[deprecated]`）。**迁移表**：

  | 旧 import | 替代 |
  |-----------|------|
  | `FrameHandler` / `FrameType` | 勿直接用；经 `LarkWsClient::open` |
  | `WebSocketStateMachine` / `ConnectionState` / `StateMachineEvent` | 内部；观察 `open` 的 `Result` |
  | `ClientConfig` / `EndPointResponse` / `WsEvent` | 内部 |
  | `open().await?` 期望常驻 | 匹配 `Err(ConnectionClosed{..})` 作为正常断开 |
  | 状态错误字符串匹配 | `Err(InvalidStateTransition { kind })` + `InvalidStateKind`（#428 可 match） |

  `InvalidStateKind` 为 #428「状态错误可 match」保留的公开枚举；配合
  `WsClientError::InvalidStateTransition`，勿依赖其 `Display` 文案做分支。

- **WebSocket 协议错误更严格**：malformed pong、未知 frame method 结束会话
  （`MalformedControlFrame` / `InvalidFrameMethod`）；另增 `HandlerPanicked` /
  `BacklogFull`。

- **#350 P9 接口形状撒谎修正（workflow + analytics；platform/user 已先行）**：
  - **workflow**：`approve_task`/`reject_task`/`resubmit_task` 原丢弃真实响应并恒返回
    `ApprovalTaskActionResult { success: true }`（`success: false` 永不达）。改为
    `SDKResult<()>`——成功/失败只由 `Result` 表达；删除 `ApprovalTaskActionResult`。
    飞书 approval v4 同意/拒绝/重提响应 data 为空，与 `()` 一致。**迁移**：
    `let r = service.approve_task(...).await?; r.success` → `service.approve_task(...).await?`。
  - **analytics**：
    1. 删除 `search/v2/query.rs` 与 `search/v2/user.rs` 恒 `Err` runtime stub
       （`QueryApi`/`UserSearchApi`/`SearchRequest`/`SuggestRequest`/`SearchUserRequest`）。
       无已验证飞书端点（与 #2fab71234 / #108 约束一致：不发明未验证端点）；setter 死值 +
       `execute()` 恒失败是接口撒谎。与 #308 删除 `Search`/`SearchV2` 门面死链同向收口。
       **迁移**：这些 stub 从未接线，不是其它 leaf 的别名——请改用已实现的 search leaf
       （`doc_wiki`/`schema`/`app`/`message`/`data_source`）。**用户搜索仍无 surface**。
    2. `AnalyticsService::new` 误导签名 `SDKResult<Self>` 但函数体永远 `Ok(...)` → 改为 `Self`
       （同 platform #373 / user #360）。**迁移**：`AnalyticsService::new(config)?` / client
       facade 去 `?`。
  - **platform / user（已合入）**：`PlatformService::new`（#373）、`UserService::new`（#360）
    误导 `SDKResult<Self>` → `Self`，不在本变更重复。

- **meeting_room 17 叶 `execute()` 返回类型 `Value` → typed Response**（#349）：
  `meeting_room/{building,room,country,district,freebusy,instance,summary}` 全部
  `execute()` / `execute_with_options()` 从 `SDKResult<serde_json::Value>` 改为 typed
  Response（如 `ListBuildingResponse` / `BatchGetFreebusyResponse` / `DeleteBuildingResponse`）。
  字段对齐飞书历史版文档 Response body example（该类文档为 GuideDocumentType，无结构化
  apiSchema）；无 `data` 的写操作（update/delete/instance reply）在缺省时返回
  `Default` 空响应。**v0.18 breaking**：调用方需按新 typed Response 取值，不可再按
  `resp["field"]` 索引。请求 body 仍为 `serde_json::Value`（后续可独立 typed）。

- **删除 `openlark-user` 幻影 `SystemStatusResource::get()` / `SystemStatusGetRequest`（#377）**：
  飞书 `personal_settings/v1/system_status` 仅有 6 个 API（batch_close / batch_open /
  create / delete / list / patch），无 `get`（"获取系统状态"对应 `list`）。既有
  `get` 实现 URL 畸形（双段 `personal-settings` + 连字符 + `/get` 后缀），调用即失败。
  直接移除 `get.rs`、`SystemStatusGetRequest`/`SystemStatusGetResponse`、以及
  `SystemStatusResource::get()` accessor；文档与契约测试改为 6 个真实构建器。
  **无迁移路径**：旧 `get` 对真实飞书本就 404；请改用 `list()` /
  `SystemStatusListRequest`。

- **删除 `openlark-helpdesk` 幻影/孤儿 API（#380）**：#351 helpdesk e2e catalog 核对发现
  (1) `faq/faq_image` 与 `faq/image` 生产代码完全重复且从未 re-export/挂到 `Faq`——删除孤儿
  `faq_image` 模块，保留 `image`（含 wiremock e2e）；(2) `notification/list`
  （`GET /open-apis/helpdesk/v1/notifications`，`HelpdeskApiV1::NotificationList`）不在
  `api_list_export.csv` 的 8 个 notification 端点中，官方文档亦无 list——删除 list 源文件、
  `Notification::list()`、公开 re-export 与 endpoint 变体。**无迁移路径**：list 对真实飞书
  无 catalog/文档支撑；FAQ 图片请继续用 `Faq::image()`。

- **删除 `openlark-application` 幻影/残破 stub（#382）**：#351 e2e 化对照
  `api_list_export.csv` 发现约 56 个从未可用的 stub——path 多一层
  （`/open-apis/application/application/...`）、create/delete/patch 滥用 GET、
  或指向 catalog 不存在的端点（`applications/recommended`、`frequently_used`、
  `owner/transfer`、`app_versions/.../contacts_range`、
  `applications/{}/recommend_rules` 等），以及 3 个 method 错误的重复壳
  （`message_push_overview` GET 壳、两处 `contacts_range` GET 壳）。
  批量移除 v1/v6 下对应目录与 `AppApiV1` 幻影 endpoint 枚举；正确实现保留在
  `v6/application/` 资源树及 `app_badge` / `app_recommend_rule` / `scope`。
  **无迁移路径**：旧 path/method 对真实飞书本就 404 或语义错误，调用方应改用
  catalog 对齐的 v6 类型。

### Changed

- **hr attendance 39 真实端点占位测试 → wiremock e2e**（#351 第 15 批，P4 hr attendance）：
  attendance/v1 全子域（group/shift/user_flow/user_task/user_approval/user_daily_shift/
  user_setting/user_stats_*/file/archive_rule/leave_*/approval_info 39）占位 roundtrip →
  wiremock 端到端。覆盖 path 参数 builder、必填 list/date 校验、以及 enum path 中字面 `{}`
  的 `.replace` 行为。域级 mod.rs 聚合占位删除。hire/feishu_people 按子域后续 PR。
  **非 breaking**：纯测试替换/新增。

- **hr okr 37 真实端点占位测试 → wiremock e2e**（#351 第 14 批，P4 hr okr）：
  okr/v1（progress_record/period/period_rule/image/okr/review/user 12）+ okr/v2 全子域
  （category/cycle/objective/key_result/alignment/indicator 25）占位 roundtrip → wiremock 端到端。
  v2 含 Arc<Config> + path builder + `execute(body: Value)` 形态；`user/okr/list` 按代码实际
  path（`/users/{id}/okrs`，非 enum 的 user_okrs/list）mock。域级 mod.rs 聚合占位删除。
  **非 breaking**：纯测试替换/新增。

- **hr performance 21 真实端点占位测试 → wiremock e2e**（#351 第 13 批，P4 hr performance）：
  performance/v1（semester/stage_task/review_data 4）+ performance/v2 全子域（activity/
  additional_information*/indicator/metric_*/question/review_*/reviewee/user_* 17）
  占位 `serde_json` roundtrip → wiremock 端到端。模式同 PR A（Config 非 Arc + enum to_url +
  enable_token_cache(false)）。域级 `mod.rs` 聚合占位删除。okr/attendance/hire/feishu_people
  按子域后续 PR。**非 breaking**：纯测试替换/新增。

- **hr ehr/payroll/compensation 35 真实端点占位测试 → wiremock e2e**（#351 第 12 批，P4 hr PR A）：
  ehr/v1（employee list + attachment get 2）+ payroll/v1 全子域（acct_item/cost_allocation_*/
  datasource/datasource_record/paygroup/payment_activity*/payment_detail 12）+
  compensation/v1 全子域（archive/change_reason/indicator/item*/lump_sum_payment/plan/
  recurring_payment/social_* 21）占位 `serde_json` roundtrip → wiremock 端到端。
  模式：Config 非 Arc + `XxxApiV1` enum `to_url()` + `response.data.ok_or_else` +
  `.enable_token_cache(false)`。已有真实 builder/validation 测试的文件（attachment get、
  social_plan query、datasource_record save）保留并追加 e2e；三域 `mod.rs` 聚合占位测试删除。
  performance/okr/attendance/hire/feishu_people 留后续 PR。**非 breaking**：纯测试替换/新增。

- **docs 清除 38 个 Potemkin 丢弃式测试 + 15 wiremock e2e**（#351 第 11 批，P3 docs PR A）：
  baike（entity extract/match 2）+ ccm/drive（export_task/file version/import_task/media/permission/member 13）
  共 15 文件，每文件含 `let _ = request.execute().await` + `assert!(result.is_ok())` 的 Potemkin 丢弃式——调 execute
  但丢弃返回值，只断言"线程没 panic"（Config 指向真实飞书无凭证，execute 实际返 Err 被丢弃 → 假绿）。
  删除这些假绿测试，保留真实 builder/validation 测试，加 wiremock e2e（Config 非 Arc + enum + extract_response_data）。
  这是 #351 issue 标题「→ test_runtime 端到端」点名的核心反模式（test_runtime 是 Potemkin 封装）。
  e2e 暴露 latent bug（按代码实际行为处理）：`batch_get_tmp_download_url` execute 手拼重复 query
  （core HashMap 不支持重复 key），url `?` 被 Transport encode 成 `%3F`。docs 的 ~107 roundtrip 占位留后续 PR。
  **非 breaking**：纯测试替换。

- **workflow 清除 8 个占位 serde_json roundtrip 测试**（#351 第 10 批，P3 workflow）：
  7 个 `v2/*/models.rs`（纯聚合 struct，0 execute）删除整个 `mod tests` 块；`service.rs` 删除 2 个
  roundtrip 占位保留 4 个真实 builder/action 测试。workflow crate 特殊现状：endpoint 普遍已有
  `test_*_url`（`to_url()` 断言）+ builder 测试（334 测试，部分覆盖 URL 拼装与 builder），**非 roundtrip 占位**，
  故本批只清 roundtrip；endpoint 的完整 wiremock e2e（execute → Transport → 响应解析）作为后续议题。
  **非 breaking**：纯测试删除。

- **platform directory/admin/mdm/tenant/trust_party 32 真实端点占位测试 → wiremock e2e**（#351 第 9 批，P3 platform PR B）：
  directory/v1（department/employee/collaboration_rule 15）+ admin/v1/badge·password（6）+ mdm（3）+ tenant/v2（2）+
  trust_party/v1（4）占位 → wiremock 端到端。admin/v1 audit·users 是显式 stub（PlatformConfig + business_error
  "尚未接入"），删占位保留 stub 测试。common/mod.rs 聚合占位删除。至此 **platform crate 占位测试 0 残留**
  （PR A+B 合计 76 endpoint e2e）。e2e 暴露 latent bug：`tenant/product_assign_info/query.rs` execute 手工
  `url.push('?')` 拼 query 与 Transport 不兼容（应用 `.query()` 方法），测试简化不设 query 参数，bug 留后续。
  **非 breaking**：纯测试新增 + stub 占位删除。

- **platform app_engine/apaas 44 真实端点占位测试 → wiremock e2e**（#351 第 9 批，P3 platform PR A）：
  app_engine/apaas/v1 全子域（application/audit_log/environment_variable/flow/function/object/record/
  record_permission/role + approval_instance/approval_task/user_task + workspace）占位 `serde_json`
  roundtrip → wiremock 端到端。模式：Config 非 Arc + url 字符串 + `response.data.ok_or_else`。
  e2e 覆盖 query 拼装（手工 `params.push`）、POST body 透传、强类型 Response 嵌套 struct 断言。
  directory/admin/mdm/tenant/trust_party 留 PR B。**非 breaking**：纯测试新增。

- **meeting calendar/v4 + meeting_room 40 真实端点占位测试 → wiremock e2e**（#351 第 8 批，P3 meeting PR B）：
  calendar/v4 全子域（calendar / event / exchange_binding / freebusy / setting / timeoff_event）+
  meeting_room 全子域（building / freebusy / instance / room / summary）占位 `serde_json` roundtrip →
  wiremock 端到端。calendar 用 `CalendarApiV4` enum + `to_url()`；meeting_room 用常量 path。
  4 个聚合文件（calendar responses.rs/responses_new.rs、common/chain.rs、meeting_room responses.rs）
  纯 struct 占位测试删除。至此 **meeting crate 占位测试 0 残留**（PR A+B 合计 90 endpoint e2e）。
  e2e 暴露 latent bug（按代码实际行为 mock，不修）：calendar `primary.rs` enum 注 GET 但 execute POST、
  meeting_room 多处 path 单复数不一致 + update 用 POST 非 PATCH。**非 breaking**：纯测试新增。

- **meeting vc/v1 视频会议 50 真实端点占位测试 → wiremock e2e**（#351 第 8 批，P3 meeting PR A）：
  vc/v1 全子域（export/meeting/participant/report/reserve/reserve_config/room/room_level/
  room_config/scope_config/resource_reservation_list）占位 `serde_json` roundtrip → wiremock 端到端。
  vc 统一模式：`VcApiV1` enum + `to_url()` + `extract_response_data` + Config 非 Arc + query 断言。
  信封按 Response struct（裸 Value/强类型单层、`GetDailyReportResponse` 内含 `data` 双层）。
  e2e 暴露 2 个 latent bug（本次按代码实际行为 mock，不修）：`export/download` 硬编码 path 缺 task_id 参数
  （飞书真实 `:task_id/download`）、`get_active_meeting` path 与 enum 不一致（`get_active_meeting` vs `active_meeting`）。
  calendar/v4 + meeting_room 留 PR B。**非 breaking**：纯测试新增 + execute 未动。

- **mail 34 真实端点占位测试 → wiremock e2e + 修 7 个丢弃响应 bug**（#351 第 7 批，P3 mail）：
  mailgroup 的 `patch` / `alias-delete` / `member-delete` / `manager-batch_create` / `manager-batch_delete` /
  `permission_member-delete` / `permission_member-batch_delete`（7 个）execute 用
  `let _resp = ...; Ok(XxxResponse { data: None })` 丢弃响应，修成 `extract_response_data(response, ...)`。
  34 个 API 文件（user_mailbox / mailgroup / public_mailbox / user 全子域）占位 `serde_json` roundtrip →
  wiremock 端到端。mail crate 健康（catalog 107 端点 vs 代码 116 文件，幻影少；无衍生清理 issue）。
  **非 breaking**：丢弃响应修复使行为变正确；e2e 测试纯新增。

- **application 36 真实端点占位测试 → wiremock e2e + 修 27 个丢弃响应 bug**（#351 第 6 批，P3
  application）：`v6/application`（23）/ `v5`（2）/ `v6` 非 app（2）的 `execute_with_options` 用
  `let _resp = Transport::request(...).await?; Ok(XxxResponse { data: None })` 丢弃响应（永远返回空
  data），修成 `resp.data.ok_or_else(|| validation_error(...))`。36 个经 catalog 核对为真实端点的
  API 文件：占位 `serde_json` roundtrip 测试 → wiremock 端到端（Builder → execute → Transport →
  mock → 断言 data + path）。`v1/` + `v6` 非 application 子域 ~60 残破 stub（双 `application/` path
  + create/delete 用 GET）归 #382（v0.18 清理）。**非 breaking**：丢弃响应修复使行为变正确（旧返回
  空 data，无可依赖）；e2e 测试纯新增。

- **ADR 0001 导航壳重设计执行完成**（10 crate / 12 PR：#353-#366）：bot/meeting/mail/helpdesk/analytics/
  user/platform-facade/docs/cardkit/application/workflow 全部按 5 项判定落地（细节见各 PR 及
  `docs/adr/0001-navigation-shell-redesign.md` 执行记录）。platform inception 折叠按 ADR 硬约束 line 105
  （「不改模块树…module 重组作为后续独立议题」）另案 #367。**本条为 ADR 状态/执行记录文档更新，非 breaking**。

- **application v1/app 补齐 4 个声明却未接线的端点（ADR 0001 阶段4）**：
  `application/application/v1/app/mod.rs` 声明了 `create`/`delete`/`list`/`patch` 4 个 `pub mod`
  （leaf builder 已存在）但 `App` struct 只暴露 `get()`。补 `App::create()`/`delete()`/`list()`/`patch()`
  accessor，对齐 `get()` 形态（`new(Arc<Config>)`）。**非 breaking**：纯 additive accessor，leaf 不变。

- **platform `mdm`/`tenant`/`trust_party` 宣布 flat-by-design（ADR 0001 阶段2 facade 缺口收口）**：
  这 3 个域叶子 `new(Config)` 无路径参数（对照 spark `SparkAppService.patch(app_id)` 路径参数绑定，ADR
  判定 #3），加 Service 层会是纯转发 shell（反 ADR）。照 analytics 裁决宣布 flat：直路径访问
  （`crate::mdm::v1::*` 等），`PlatformService` 故意不暴露 accessor。lib.rs 模块文档补齐 7 域清单
  （原仅列 4 域）+ 3 域 mod.rs 加 flat-by-design 说明。**非 breaking**：纯文档，无 API 变更。

- **auth `AuthTokenProvider` 手搓 HTTP 改委托 Transport-based RequestBuilder**（#309）：
  `fetch_token_via_http`（绕过 `Transport` 直接 `config.http_client().post()` 手搓 reqwest + 手解析
  code/msg/token）改为委托 4 个既有 RequestBuilder（AppAccessTokenInternal/AppAccessToken/
  TenantAccessTokenInternal/TenantAccessToken，均经 `Transport::request`）。删除 ~50 行手搓逻辑 +
  4 个硬编码 path 字面量（改用 `AuthApiV3` enum）。恢复 `log_id`/request_id、feishu_code→ErrorCode
  映射、ResponseTracker 可观测性、`ERR_CODE_APP_TICKET_INVALID` 的 app-ticket 自动刷新。
  **非 breaking**：`fetch_token_via_http` 是私有方法，token 获取行为不变（同端点同 token），wiremock 测试全过。

- **Lint 清理**：移除全 workspace 392 处 `#[allow(dead_code)]`（376 处 cruft 删除 + 16 个
  不完整脚手架的死 `config` 字段改名为 `_config` + reserved 注释；跨 platform/ai/analytics/
  user/helpdesk/docs/application）。dead_code lint 信号重新生效。`_config` 均为私有字段，
  不影响公开 API。补全访问器/execute 的工作拆至 #274 / #275 / #276。
- **CI 防复发**：`lint` job 新增 `tools/check_no_dead_code_allows.sh` 检查，禁止非测试代码
  引入 `#[allow(dead_code)]`（本地 `just no-dead-code-allows`）；`#[expect(dead_code)]` 为
  受控的预期死代码豁免。闭环 #267。
- **Transport 边界 hygiene**：移除 12 个业务 crate（analytics/auth/bot/application/
  communication/mail/hr/docs/helpdesk/platform/user/workflow）未用的 `reqwest` 依赖声明，
  并清除这些 crate 的 `[package.metadata.cargo-machete] ignored` 列表里对应的 `"reqwest"`
  项（此前用 ignore 列表承认债务而非删除，是 `cargo machete` 假阴性根因）。
  业务 crate 经 core `Transport<T>` 发请求、源码 0 处直接使用 reqwest（#270 实证）。
  保留例外：`openlark-core`（抽象本体）/ `openlark-client`（装配 + websocket）/ `openlark-webhook`
  （by-design 连接池复用例外，见 ARCHITECTURE.md「Transport HTTP 边界」）。新增
  `tools/check_reqwest_boundary.sh` 守卫并接入 just 与 CI lint job 防回归。
  **非 breaking**：不改公开 API（业务 crate 无 re-export reqwest）。

- **analytics Search / SearchV2 / search() 标 `#[deprecated]`**（#308）：三层 `Arc<Config>`
  导航死胡同（Search → SearchV2 无真实 API 落地）标记 deprecated，note 指明替代路径
  （v2 已实现 leaf：`doc_wiki` / `schema` / `app` / `message` / `data_source` 的 `XxxRequest::new`）。
  配合 v0.18 deprecated 清理节奏，下个 breaking 窗口删除（#350 已删恒 `Err` 的 `query`/`user`
  stub）。**非 breaking**：仅 deprecation warning，旧调用仍可编译。
- **security：清理 12 个被 cargo-machete ignore 列表掩盖的死依赖（#467）**：
  `anyhow`/`async-trait`/`base64`/`hmac`/`log`/`rand`/`serde_repr`/`sha2`/`thiserror`/`tracing`/`url`/`urlencoding`
  从 `[dependencies]` 移除；清空 `[package.metadata.cargo-machete]` ignored 段；同步 `Cargo.lock` +
  `.github/msrv/Cargo.lock`（security crate 24→11 deps）。`hmac`/`sha2`/`base64` 在 #425 删
  `openlark-auth` 后成孤儿，其余为历史死依赖。**非 breaking**：不改公开 API。

### Breaking Changes

- **openlark-analytics 修 7 个 search/v2 + report 残缺 stub（#351 第 4 批）**：
  `data_source` delete/patch、`data_source.item` create/delete、`schema` delete/patch、`report.rule.view`
  remove 共 7 个 stub 原本残缺——`new(config)` 不收 id 且 URL 为字面 `{}`（无插值），对真实飞书必然 404、
  不可用。补 id 参数 + `format!` 路径插值，并加 wiremock 端到端覆盖（同 #374/#375/#376 食谱）。**breaking**：
  7 个 `XxxRequest::new(config)` → `new(config, id)`（`DeleteDataSourceItemRequest` 加 2 个 id）。**迁移**：
  调用方补传对应 id。全仓零外部消费者（workspace `cargo check --all-targets` 验证无跨 crate 引用；这些
  stub 此前不可用、无人调用）。

- **openlark-platform 修 `PlatformService::new` 误导签名（#350 P9 platform 子项）**：
  签名 `SDKResult<Self>` 但函数体永远 `Ok(...)`（接口撒谎——调用方据 `Result` 写的错误分支永不达）→ 改为 `Self`
 （非 `Result`，同 user #360 `UserService::new` 修正方向）。**breaking**：`PlatformService::new` 返回类型
 `SDKResult<Self>` → `Self`。**迁移**：`openlark-client` facade（`PlatformClient::new(...)?` → 去 `?`）+ 本 crate
 doctest / 6 个 unit test（`.unwrap()` → 去）已改；仓内零外部残留。

- **openlark-platform 折叠 3 个 module_inception（spark/admin/directory，ADR 0001 #367）**：
  `spark::spark`/`admin::admin`/`directory::directory` 三个同名 inception hop（各 3 行 `pub mod v1;`）折叠：
  `x/x/v1/` 上移到 `x/v1/`，删 inception hop + 空目录。路径 `crate::spark::spark::v1::*` → `crate::spark::v1::*`
 （admin/directory 同），13 处引用重连（src/ 6 + 本 crate 契约测试 7）。删 `lib.rs #![allow(clippy::module_inception)]`
 （3 个 inception 全清，allow 不再需要，是本次折叠的收口证据）。**breaking**：pub 模块路径命名空间移动——经
  `openlark::platform` re-alias，`openlark::platform::{spark::spark,admin::admin,directory::directory}::v1::*` 曾可达
 （v0.18 窗口，对照 #336/#340 okr/v2 迁移）；全仓零外部 FQN 消费者（8-agent 勘察 workflow 验证 SOUND）。
  leaf builder + 路径参数绑定层（`ApaasV1.application(ns).workspace(ws).table(id)`，app_engine/apaas 非同名 inception，未动）100% 保留。

- **openlark-cardkit 合并双导航树：砍死 strict 树 + 解决 CardElementResource 命名碰撞（ADR 0001 阶段3）**：
  cardkit 有两套并行导航树——门面链（common/chain.rs：`CardkitClient → CardkitV1Client → CardResource →
  CardElementResource`，`Arc<Config>` + async helpers）和 strict 死树（cardkit/cardkit/v1：`CardkitV1Service →
  CardService → strict CardElementResource`，`Config` by-value）。strict 树根 `CardkitV1Service::new()` 全仓零调用，
  门面直接调 leaf Request，strict 树是自封闭死循环。砍 strict 树 3 壳（`CardkitV1Service`/`CardService`/
  strict `CardElementResource`）+ `CardElementService` 别名；保门面 twin（disjoint 模块路径，rustc 层面从未碰撞，
  无需 rename）。门面目标链 `client.cardkit.v1.card.create(body)` 100% 保留。**breaking**：移除 pub
  `CardkitV1Service`/`CardService`/strict `CardElementResource`/`CardElementService` alias——全仓零外部引用
 （多 agent 勘察 + 双对抗 reviewer 共识 SOUND）；leaf builder（`*Request*`）+ 模块树不变。

- **openlark-docs 砍 5 个 config-holder 子客户端（ADR 0001 阶段3 扁平收口）**：
  `CcmClient`/`BaseClient`/`BitableClient`/`BaikeClient`/`MinutesClient`（common/chain.rs）是纯 config-holder
  （仅 `config()`，BaseClient 多一个 `bitable()` 路由），与 `DocsClient::config()` 等价冗余。砍 5 struct +
  `DocsClient` 的 `ccm`/`base`/`baike`/`minutes` 4 个 pub 字段，统一 `docs.config()` 直路径。原
  `docs.ccm.config()` / `docs.base.bitable().config()` → `docs.config()`。`DocsClient` ~15 个真 async helper
  （`search_bitable_records_all`/`find_wiki_node_by_path`/`folder_children_pager`/...）100% 保留。
  **breaking**：移除 5 pub struct + 4 pub 字段 + `BaseClient::bitable()`。**迁移**：`docs.ccm.config()` /
  `docs.base.bitable().config()` / `docs.baike.config()` → `docs.config()`；docs doctest/example、openlark-client
  facade doc + `docs_feature_contract` test 已改。

- **openlark-workflow 删 `service.task()`/`service.tasklist()` 冗余双入口（ADR 0001 阶段4）**：
  `WorkflowService::task()`/`tasklist()` 与 `service.v2().task()`/`service.v2().tasklist()` 等价（同
  `v2::task::Task` / `v2::tasklist::Tasklist` 类型），是绕过版本层的冗余捷径。ADR「双入口二选一，留版本化
  路径」：删捷径 accessor，统一经 `service.v2()` 版本路由层。原 `service.task().create()` /
  `service.tasklist().search()` → `service.v2().task().create()` / `service.v2().tasklist().search()`。
  **breaking**：移除 pub `WorkflowService::task()`/`tasklist()`。**迁移**：仅 `openlark-client` facade
  test + 本 crate 2 个捷径 test 用到，已改（test 改走 `.v2()` / 捷径 test 删除）；TaskV2 + leaf builder 不变。

- **openlark-user 砍 `PersonalSettingsResource` 中间层 + 修 `UserService::new` 误导签名（ADR 0001 阶段2）**：
  `PersonalSettingsResource`（personal_settings/mod.rs）是 1:1 单转发壳（仅 `system_status()` 一子资源，
  全仓零调用者）砍除；`UserService` 新增 `system_status()` 直达 `SystemStatusResource`（7 个真实构建器）。
  原 `service.personal_settings().system_status().list()` → `service.system_status().list()`。
  同时修 `UserService::new` 误导签名：签名 `SDKResult<Self>` 但函数体永远 `Ok(...)`（#350 P9 接口撒谎）→
  改为 `Self`（非 Result）。**breaking**：移除 pub `PersonalSettingsResource` + `personal_settings()` accessor；
  `UserService::new` 返回类型 `SDKResult<Self>` → `Self`。**迁移**：仓内仅 `openlark-client` facade
  （`UserClient::new(...)?` → 去 `?`）+ 本 crate doctest/test 受影响；`SystemStatusResource` + 7 leaf builder 不变。

- **openlark-analytics 删 deprecated `Search`/`SearchV2`/`search()` 死链（ADR 0001 阶段2 扁平收口）**：
  `AnalyticsService::search()` → `Search` → `SearchV2` 三层 `Arc<Config>` 纯转发死胡同（`SearchV2` 仅持 `_config`
  无任何 accessor；真实 search API 经直路径 `crate::search::search::v2::<resource>::XxxRequest::new(Arc<Config>)`
  访问）。收口为方案 B 扁平：删 pub `Search`/`SearchV2` struct + `AnalyticsService::search()` accessor（#308 已铺
  `#[deprecated]`，本次落地删除）。**breaking**：移除 pub `Search`/`SearchV2` + `search()`。**迁移**：仓内零外部引用
  （client/tests.rs 的 `.search()` 属 workflow tasklist，非本 crate）；`v2::*` leaf builder API 与模块树不变。

- **openlark-helpdesk 砍 `Helpdesk` 域层转发壳 + 统一 v1() accessor（ADR 0001 阶段2）**：
  `Helpdesk`（helpdesk/helpdesk/mod.rs）纯转发壳（仅 `v1()`，全仓零调用者）砍除。`HelpdeskService` 移除
  `helpdesk()`（→Helpdesk 壳）+ `ticket()` 单独快捷（11 资源中仅 1 个有快捷，访问深度不一致），统一为
  `v1()` → `HelpdeskV1`（ticket/agent/category/faq 等 11 资源扇出）。原 `service.helpdesk().v1().ticket()` /
  `service.ticket()` → `service.v1().ticket()`。**breaking**：移除 pub `Helpdesk` + `helpdesk()`/`ticket()`
  accessor。**迁移**：仓内零外部引用；`HelpdeskV1` + leaf builder API 不变。

- **openlark-mail 砍 `Mail` 域层转发壳 + 统一 v1() accessor（ADR 0001 阶段2）**：
  `Mail`（mail/mail/mod.rs）纯转发壳（仅 `v1()`，全仓零调用者）砍除。`MailService` 移除 `mail()`（→Mail 壳）
  + `mailgroup()` 单独快捷（5 资源中仅 1 个有快捷，访问深度不一致），统一为 `v1()` → `MailV1`（mailgroup/
  public_mailbox/user/user_mailbox/multi_entity 扇出 5）。原 `service.mail().v1().mailgroup()` /
  `service.mailgroup()` → `service.v1().mailgroup()`。**breaking**：移除 pub `Mail` + `mail()`/`mailgroup()`
  accessor。**迁移**：仓内零外部引用；`MailV1` + leaf builder API 不变。

- **openlark-meeting 砍 chain.rs 7 空壳 + 修文档谎言（ADR 0001 阶段1 重灾区）**（#353）：
  `common/chain.rs` 的 `CalendarClient`/`CalendarV4Client`/`CalendarResourceClient`/`MeetingRoomClient`
  + `VcRoomResourceClient`/`VcMeetingResourceClient`/`VcReserveResourceClient` 7 个纯转发空壳
  （承诺资源却零方法——字段暗示 room/meeting/reserve/calendar API 却未接线，真实 builder 经 strict 路径
  `crate::vc::vc::v1::<resource>::*` / `crate::calendar::*` 访问）全砍。`MeetingClient.calendar`/`.meeting_room`
  + `VcV1Client.room`/`.meeting`/`.reserve` 字段移除。保留唯一接线的 `VcNoteResourceClient`（get/subscribe/unsubscribe）。
  修文档谎言：`client.meeting.vc.v1.room.create()`（`VcRoomResourceClient` 空壳无 create）→ 实际可达的 `note.get()`。
  Config 内部 Arc-wrapped（clone O(1)，非深拷贝），无需改 Arc。**breaking**：移除 pub 字段 + 7 空壳 struct。
  **迁移**：仓内零外部引用（仅 client/tests.rs 测 note.*，照过）；leaf builder + VcNote API 不变。

- **openlark-bot 删 `Bot`/`V4`/`BotResource` 3 纯转发壳 + `search_bot()` 直达 leaf**（#354，ADR 0001 阶段1）：
  4 层壳包裹唯一 1 个 API（search），`service.bot().v4().bot().search()` 段名重复 4 跳 → `service.search_bot()` 1 跳。
  删 `Bot`/`V4`/`BotResource` struct（保 `pub mod` 模块树维持 leaf 路径）；`BotService` 加 `search_bot()` 直达
  `SearchBotRequest`（保留 `feature=v4` 门控）。**breaking**：移除 pub `Bot`/`V4`/`BotResource`。**迁移**：仓内零外部引用，
  leaf `SearchBotRequest` API 不变（strict-path 用户零影响），v0.17.x 预发布。

- **`serialize_params` / `extract_response_data` / `ensure_success` 下沉 `openlark_core::api`（canonical）+ ai common 私有化 + `api_url!` 去 macro_export**（#330）：
  通用 HTTP 管道 helper 此前在 10 个业务 crate 各有一份 `common/api_utils.rs`（locality 失守），
  现统一到 `openlark_core::api::{serialize_params, extract_response_data, ensure_success}`（rich 诊断：
  operation/resource/request_id）。10 crate 的 `common::api_utils` 改 re-export core canonical（签名不变，
  调用点零改动）；workflow/docs 保留各自域专用的 `missing_response_data_error`/`request_serialization_error`，
  meeting 保留 `validate_required_field`。`openlark-ai` 的 `pub mod common` 改私有（HTTP helper 不再公开泄漏）；
  各 crate `api_url!` 宏移除 `#[macro_export]`（零生产调用，语义等同 `format!`）。**breaking**：
  `openlark_ai::common::*` 不再公开；`api_url!` 宏不再 export。**迁移**：仓内零外部引用，v0.17.x 预发布。

- **openlark-application 删 dead `Application` wrapper + 补 v5/v6/v7/workplace accessor + 独立 feature 门控**（#312）：
  删除死 pass-through `Application` wrapper（service.rs 已直接构造 `ApplicationV1`，wrapper 零引用）。
  `ApplicationService` 补 `v5()/v6()/v7()/workplace()` accessor（对齐 `v1()` 模式，使「统一入口」名副其实），
  新增 entry struct `ApplicationV5`/`ApplicationV7`/`WorkplaceV1`（+ resource 层）收敛真实请求构建器
  （workplace 仅 v1，`workplace()` 直返 `WorkplaceV1`，不引入单版本中间层）。
  v5/v6/v7 在 Cargo.toml 各自独立 feature 门控（不再搭 `v1` feature 车编译/消失——修 pre-existing bug），
  新增 `workplace` feature；版本入口形状统一为 entry struct。**breaking**：移除 pub `Application` wrapper；
  v5/v6/v7 模块不再随 `v1` 自动启用，需显式 `features=["v5"]` 等。**迁移**：仓内零外部引用，v0.17.x 预发布。

- **openlark-user 删 settings/preferences stub 链 + 补 `personal_settings()` accessor**（#311）：
  删除 `SettingsService` / `PreferencesService` / `SettingsV1` / `PreferencesV1` 及 7 个
  `*Request::execute` business_error stub（始终未接真实端点），同步删除 `settings` / `preferences`
  / `settings-core` / `preferences-core` / `v1` feature 及 `default` / `full` / `user` / `all-user`
  组合别名（无 CI matrix / 下游引用，零 ripple）。门面 `UserService` 改补 `personal_settings()`
  accessor → `PersonalSettingsResource` → `system_status()` 收敛 7 个真实 system_status 请求构建器
  （此前须写 `personal_settings::personal_settings::v1::system_status::*` 三重嵌套全路径）。
  README `openlark-user` 行由「✅ 完成 9 API 用户设置」校正为「7 API 个人设置 system_status」。
  **breaking**：移除 pub stub 类型 + feature。**迁移**：仓内零外部引用，v0.17.x 预发布；外部若有
 消费改用 `UserService::personal_settings().system_status()` 访问真实 system_status。

- **okr/v2 25 叶 `execute()` 返回类型 `Value` → typed Response**（#328）：`objective::get` /
  `cycle::list` / `key_result::patch` 等 25 个叶子的 `execute()` / `execute_with_options()` 返回
  从 `SDKResult<serde_json::Value>` 改为 typed Response（如 `SDKResult<GetObjectiveResponse>`），
  字段对齐飞书 OKR v2 官方文档（每叶 `docPath`）。填补 okr/v2「可导航但全无类型」缺口，与另 7 域
  一致收敛到「可导航 + typed」。**breaking**：公开 API 源码级返回类型变更，消费方需改接收类型
  （`Value` → `GetObjectiveResponse` 等）。**迁移**：okr/v2 为零外部引用的导航终点（#327/#328
  已确认），v0.17.x 预发布，影响可控；外部若有消费按新 typed Response 改类型即可。深嵌套字段
  （富文本/备注）的 typed 化见下条 #339。

- **okr/v2 `content` / `notes` 深嵌套字段 `Value` → typed `ContentBlock`**（#339）：`Objective.content` /
  `Objective.notes` / `KeyResult.content` / `KeyResultProgress.content` / `Progress.content` 共 5 个
  `Option<serde_json::Value>` + TODO 字段改为 `Option<ContentBlock>`。`ContentBlock`（14 struct 树：
  blocks → paragraph|gallery → textRun|docsLink|mention → style/color/link/...）从飞书 apiSchema
  `objectName=content_block` 派生，定义在 `common/models.rs` 被 5 字段共享（#336 消重所赐，改一处）。
  判别联合 tag 用 `String`（非 enum）容忍飞书未来新增 block 类型。**breaking**：公开 Response 字段
  类型变更（`Option<Value>` → `Option<ContentBlock>`），消费方读这些字段需改类型。**迁移**：okr/v2
  仓内零外部引用，v0.17.x 预发布，影响可控。至此 okr/v2 grep `Option<serde_json::Value>` 残留为 0。

- **okr/v2 跨叶共享 domain struct 路径统一到 `common::models`**（#336）：`Objective`/`ObjectiveOwner`、
  `Indicator`/`IndicatorOwner`/`IndicatorUnit`、`KeyResult`/`KeyResultOwner`、`Alignment`/`AlignmentOwner`
  9 个 struct 跨 11 叶 byte-identical 重复（#328 typed Response 产物），各只在
  `openlark-hr::okr::okr::v2::common::models` 定义一次；叶子改
  `use crate::okr::okr::v2::common::models::<Struct>;` 显式具名引用（非 glob——repo clippy
  `wildcard_imports` + CI `-D warnings` 会 deny glob）。per-leaf Response wrapper（`GetObjectiveResponse`
  等）保持 inline。纯机械重构，反序列化零变化（4 canonical struct byte-identical 验证）。
  **breaking**：9 struct 公开路径 `<leaf>::<Struct>` → `common::models::<Struct>`（D3 clean break，不留
  `pub use` re-export）。**迁移**：okr/v2 仓内零外部引用（#327/#328 已确认），v0.17.x 预发布；外部若有
  消费按新路径改 import 即可。为 #339 深字段 typed 化扫清 Shotgun Surgery（改一处而非 N 处）。

- **删除 ai 4 个死外导航 struct**（#329）：`DocumentAi` / `OpticalCharRecognition` /
  `SpeechToText` / `Translation` 被 service.rs 的 `*Client` 穿透绕过（pub 声明承诺导航实则无接收者），
  各自带自构造测试（Potemkin）。删除 struct + impl + 自测，保留 `pub mod v1`（真实 API，service.rs
  经 `*Client.v1()` 访问）。**迁移**：零消费方（service.rs 用 `*Client`，不引用导航 struct），删除
  strictly safe。区别于 #275（v1 内层孤儿），同属 ai-crate untangle。

- **删除 `openlark-security::models` Potemkin 层**（#326）：models/（~1085 行：acs.rs /
  security_and_compliance.rs / common.rs + PageRequest / Status 等死类型）零消费——src/acs/ 与
  src/security/（真实实现）从不 import models::*，74 处 execute() 返 Value，4 处 typed 返回用
  API 文件本地类型。唯一 live 类型 `SecurityConfig` carve-out 到 `src/config.rs`。删 794 行契约测试
  （serde 自洽，无 HTTP mock，给死类型盖"CI 绿=活着"戳）。prelude glob → 显式 `SecurityConfig`。
  **迁移**：零消费方，删除 strictly safe。

- **删除 `openlark-protocol` 幻影 crate**（#325）：仓内 protocol 是已发布 crates.io
  `lark-websocket-protobuf`（同作者 ZoOL）的死壳复制品——零 import（除自测），现网 WS 栈全用
  外部 `lark_websocket_protobuf`。删除整 crate（workspace members + workspace dep + core optional
  dep / `websocket` feature / cargo-machete ignore + CI `test_openlark_protocol_missing_docs` 脚本 +
  release publish 步骤 + `.github/msrv/Cargo.lock` 同步）。**迁移**：WebSocket 用户无感知（已用
  `lark-websocket-protobuf`，deletion test 全绿）。crates.io `openlark-protocol` 0.17.0 由 owner
  后续 `cargo yank` + 文档 deprecate（第 2 步，owner 决策）。

- **webhook 统一发送管道 + `WebhookClient` 改薄 wrapper**（#310）：提取共享 `post_payload`
  helper（validate / sign / POST / deserialize），消除 `SendWebhookMessageRequest::execute` 与
  `WebhookClient::send` 的 ~40 行逐字重复。`SendWebhookMessageRequest` 增 `.raw(Value)` +
  `.with_client(reqwest::Client)`（解除 shared_client 限制）。`WebhookClient` 改为 Request 的薄
  wrapper（`send` 委托 `Request::raw + with_client + execute`）。**breaking**：移除 `WebhookClient`
  的 5 个 inline-json 构造器（`send_text` / `send_post` / `send_image` / `send_file` / `send_card`）。
  **迁移**：`client.send_text(url, text)` → `SendWebhookMessageRequest::new(url).text(text).execute()`
  或 `client.send(url, json!({"msg_type":"text","content":{"text":text}}))`。

- **移除 `trait_system` 死 seam 及三处复制宏**（#301 死码清理，归 #277/#299 系列）：
  `openlark-core::trait_system`（`Service` + `ExecutableBuilder` trait）及 `impl_executable_builder!` /
  `impl_executable_builder_owned!` / `impl_full_service!` 等 `#[macro_export]` 宏，全仓**零调用零实现**
  （唯一实现是 core 的 `#[cfg(test)]` mock）。`openlark-docs` / `openlark-meeting` / `openlark-hr` 各自
  复制的 `macros.rs` 同样零调用。所有业务请求 builder 一律用 inherent `execute`，从不走 trait 分发。
  **迁移**：无需迁移——这些 trait/宏从未被内部或外部调用（全仓 grep 零命中），删除是 strictly safe
  的清理。pre-1.0、minor bump 足矣。

- **移除 `openlark-client::types` 孤儿类型层**（#302 死码清理）：
  `openlark-client/src/types/`（`ApiResponse` trait + `ApiResponseData` / `PaginatedResponse` /
  `RequestOptions` + auth 的 `AccessToken` / `TokenInfo` 等 9 个 pub 项）是与 `core::http::Transport`
  和 `openlark-auth` 真实类型平行竞争的孤儿层——全仓（含 client 自身）**零引用**，且其信封形状
  `{data, success, ...}` 无法解析真实飞书 `{code, msg, data}` 响应。删除整个 `types/` 模块。
  **迁移**：无需迁移——零消费方，删除 strictly safe。pre-1.0、minor bump。

- **移除 webhook `robot/v1/models.rs` 死模型集**（#305 死码清理）：
  `TextMessage` / `CardMessage` / `MessageContent` 三类型无 send path（send 管道
  自包含于 `crate::models`），从 prelude 与 robot/v1/mod 移除。**迁移**：无需迁移——
  这些类型本就无法发送，零消费方。prelude 移除 3 类型，minor breaking。

- **移除 `openlark-auth` 死 feature + 死依赖**（#306 死码清理）：
  `[features]` 段 6 feature（cache / encryption / monitoring / oauth / token-management /
  advanced-cache）门控 0 行代码（auth src 零 `cfg(feature)`），却拉入 ring / sha2 / hmac /
  pbkdf2 / url / criterion 死依赖。删 `[features]` + 死依赖 + cargo-machete ignored 对应 6 项。
  cache token_provider 实现保留（不用 `cfg(feature)`）。**迁移**：无需迁移——feature 从未
  被代码门控，删除 strictly safe。

- **openlark-core 移除 `tracing-init` / `otel` feature 及直接依赖**（#277 inner-attribute 收尾）：
  `openlark-core` 的 `tracing-init` 与 `otel` feature 仅门控已删的 `observability.rs` 死代码（0 引用），移除。
  连带删 4 个直接依赖（`opentelemetry`、`opentelemetry_sdk`、`opentelemetry-otlp`、`tracing-opentelemetry`）
  与 `tracing-subscriber` 直接引用（根 `[workspace.dependencies]` 同步；`tracing-subscriber` 仍可能作为
  `tracing-test` 的传递依赖出现）。`testing` feature **保留**并解耦为 `testing = []`（不再拉 `tracing-init`，
  因 `pub mod testing` 被 hr/docs 测试大量使用）。`observability` 模块现仅保留被 `response_handler` 使用
  的 `ResponseTracker`。根 crate `openlark` 的 `otel = ["openlark-core/otel"]` 转发 feature 同步移除。
  **迁移**：若启用过 `tracing-init`/`otel` feature，直接从 `Cargo.toml` 移除即可，无行为变化
  （原 feature 只编译死代码）。`tracing` 本体与其他 feature 不受影响。

- **platform app_engine 请求类型统一 RequestBuilder**（#271 app_engine 批，软 breaking，**最后一批**）：
  openlark-platform app_engine/apaas 子系统 51 个请求 builder XxxBuilder → XxxRequestBuilder，
  旧名作 #[deprecated] alias。**本批完成 #271 全部 platform crate 统一**。


- **platform directory 请求类型统一 RequestBuilder**（#271 directory 批，软 breaking）：
  openlark-platform directory 子系统 21 个请求 builder XxxBuilder → XxxRequestBuilder（Collaboration/Department/Employee 系列），旧名作 #[deprecated] alias。


- **platform admin 请求类型统一 RequestBuilder**（#271 admin 批，软 breaking）：
  openlark-platform admin 子系统 14 个请求 builder XxxBuilder → XxxRequestBuilder（Badge/Grant/Stat/AuditInfo/ResetPassword 系列），旧名作 #[deprecated] alias。


- **platform 小批请求类型统一 `RequestBuilder` 后缀**（#271 platform 批 1，软 breaking）：
  openlark-platform 的 trust_party/mdm/tenant/spark 子系统 12 个请求 builder `XxxBuilder`
  重命名为 `XxxRequestBuilder`（含 `UserAuthDataRelationBind/Unbind`、`Collaboration*`、
  `CountryRegion*`、`DirectoryUserIdConvert`、`TenantQuery`、`AssignInfoListQuery`、
  `VisibleOrganization`），旧名作 `#[deprecated]` type alias 保留至 v1.0。

- **application+docs 请求类型统一 `RequestBuilder` 后缀**（#271 批次，软 breaking）：
  openlark-application 的 3 个（`AccessDataSearchBlock`/`AccessDataSearchCustom`/`AccessDataSearchWorkplace`）
  与 openlark-docs 的 1 个（`PatchFormFieldQuestion`）请求 builder `XxxBuilder` 重命名为
  `XxxRequestBuilder`，旧名作 `#[deprecated]` type alias 保留至 v1.0。body 模型不动；
  `RecordFieldsBuilder`（真 builder）不动。迁移：`XxxBuilder` → `XxxRequestBuilder`。

- **auth 请求类型统一 `RequestBuilder` 后缀**（#271 pilot，软 breaking）：openlark-auth 的
  12 个请求类型 builder `XxxBuilder` 重命名为规范 `XxxRequestBuilder`，旧名作 `#[deprecated]`
  type alias 保留至 v1.0（调用方用旧名仍可编译，仅 deprecation warning）。涉及
  `AppAccessToken`/`AppAccessTokenInternal`/`AppTicketResend`/`Authorization`/`IdentityCreate`/
  `OidcAccessToken`/`OidcRefreshAccessToken`/`RefreshUserAccessTokenV1`/`TenantAccessToken`/
  `UserAccessTokenV1`/`UserInfo`/`VerificationGet` 各 `Builder` → `RequestBuilder`；
  `TenantAccessTokenInternalRequestBuilder` 已是目标形式（不动）。body 模型（`XxxRequest`）不动。
  `AuthorizationUrlBuilder`（URL builder）不动。迁移：`XxxBuilder` → `XxxRequestBuilder`。
  方向说明：原拟「→Request」，实证发现 5/13 撞 body 模型名，改「→RequestBuilder」对齐 helpdesk。
  v1.0 移除 alias。

- **Removed deprecated wiki Params**：移除 `SearchWikiParams` / `ListWikiSpacesParams` /
  `CreateWikiSpaceParams` / `MoveDocsToWikiParams`（deprecated since 0.16.0）→ 用对应
  `XxxRequest` 流式 Builder。无生产用法（仅兼容测试，一并删除）。关联 #268（B）。

- **Removed deprecated im::im 嵌套别名**：移除 `im::im` 旧嵌套路径别名（deprecated since 0.15.0）→ 迁移
  `im::im::v1` / `im::im::v2` → `im::v1` / `im::v2`。关联 #278（F）。

- **Removed deprecated tenant_access_token legacy 链**：移除 `TenantAccessTokenBuilder`
  的 `app_id`/`app_secret`/`app_ticket` 旧链式入口及两步换取逻辑（deprecated legacy
  chain）→ 迁移：先 `AppAccessTokenBuilder` 取 `app_access_token`，再
  `TenantAccessTokenBuilder::new(config).app_access_token(..).tenant_key(..)`。关联 #278。

- **Removed docs deprecated 方法**：移除 `RecordFieldValue::to_value()`（deprecated since 0.15.0，→ 直接用 `RecordFieldValue` 类型）与 `impl_required_builder!` 宏生成的 `new()`（deprecated since 0.5.0，→ 用 `builder()`）。均零调用/dead。关联 #278（D+C 子集）。

- **Removed deprecated 兼容访问器**：移除 `Hr` 的 8 个 service 访问器方法
  （`attendance()`/`corehr()`/`compensation()`/`payroll()`/`performance()`/`okr()`/`hire()`/`ehr()`）
  与 `SearchV2` 的 `query()`/`user()` 未接线存根（deprecated since 0.15.0）。迁移：

  | 旧（移除） | 新 |
  |---|---|
  | `hr.attendance()` / `corehr()` / ... | `hr.attendance` / `hr.corehr` / ...（字段访问） |
  | `search_v2.query()` | 用 `doc_wiki` / `schema` / `app` / `message` surface |
  | `search_v2.user()` | 无 surface（user-search 未实现）；`UserSearchApi` 经完整路径可达，`execute()` 显式返回未接线错误 |

  `QueryApi`/`UserSearchApi` 类型保留（仅移除便捷存根访问器）。关联 #268。

- **Removed** `openlark_client::Config` / `ConfigBuilder` / `ConfigSummary` (deprecated
  since 0.17.0). All functionality is merged into `openlark_core::config::Config`. The
  root crate `openlark::Config` now re-exports `openlark_core::config::Config` directly.
- **`Client::with_config(client::Config)`** removed — use `Client::with_core_config(core::Config)`
  or `Client::builder()`.
- **`From<client::Config> for Result<Client>`** removed.
- **WebSocket** `LarkWsClient::open` now takes `Arc<openlark_core::config::Config>`
  (was `Arc<openlark_client::Config>`).

### Migration: `client::Config` → `core::Config`

| v0.17 (`openlark_client::Config`) | v0.18 (`openlark_core::config::Config`) |
|---|---|
| `timeout: Duration` (default 30s) | `req_timeout: Option<Duration>` (default `None` = never timeout) |
| `headers: HashMap` | `header: HashMap` (singular) |
| `Config::builder().build()` → `Result<Config>` (validates) | `Config::builder().build()` → `Config` (no validation); call `.validate()` explicitly |
| `Config::from_env()` | `Config::from_env()` (now on core; same `OPENLARK_*` vars) |
| `Client::with_config(cfg)` | `Client::with_core_config(cfg)` |
| `config.app_id` (public field) | `config.app_id()` (accessor; `ConfigInner` fields are `pub(crate)`) |
| base_url whitelist SSRF (client-only) | preserved via `Config::validate()` + `allow_custom_base_url` |

Set `.allow_custom_base_url(true)` on the builder to use a non-whitelisted base_url
(known domains: `*.feishu.cn`, `*.larksuite.com`, `*.larkoffice.com`).

### Added

- `openlark_core::config::Config::validate()` + `is_known_base_url()` — base_url whitelist
  SSRF protection migrated from client (previously client-only).
- `openlark_core::config::Config::from_env()` / `load_from_env()` — env-var loading migrated
  from client; `OPENLARK_TIMEOUT` (seconds) now maps to `req_timeout(Some(Duration))`.
- `openlark_core::config::ConfigSummary` + `Config::summary()` — redacts `app_secret`.
- `openlark_core::config::ConfigInner.allow_custom_base_url` field + builder method.
- **workflow：approval/v4 审批事件订阅（#466）**：补齐 4 个 leaf——
  `POST/DELETE /open-apis/approval/v4/instances/subscription`（订阅/退订审批实例状态变更）、
  `POST/DELETE /open-apis/approval/v4/tasks/subscription`（订阅/退订审批任务状态变更）。
  `ApprovalApiV4` enum 增 4 variant（InstanceSubscribe/Unsubscribe、TaskSubscribe/Unsubscribe）。
  每个 leaf 用 `serde_json::Value` 透传 body/response（subscription 官方文档为 SPA 动态渲染、
  字段无法静态抓取，不臆测），配 wiremock 端到端测试断言 method/path/body。
- **communication：im/v1 消息协作 message_cot（#454）**：补齐 3 个 leaf——
  `POST /open-apis/im/v1/message_cot`（create）、
  `POST /open-apis/im/v1/message_cot/complete/:cot_id`（complete，cot_id 必填路径参数）、
  `PUT /open-apis/im/v1/message_cot`（update / COT 事件写入）。Value 透传 + wiremock 端到端。

## [0.17.0] - 2026-05-30

### Breaking Changes

- **Removed** all v0.15.0 deprecated crate re-exports (`open_lark::openlark_client`,
  `open_lark::openlark_core`, `open_lark::openlark_auth`, etc.)
- **Removed** all v0.15.0 deprecated `*Client` type aliases from root crate
  (`AuthClient`, `DocsClient`, `HrClient`, etc.). Use `client.auth`, `client.docs`,
  `client.hr` field access instead.
- **Cleaned** root `prelude` — no longer exports deprecated `*Client` aliases
- **Cleaned** root and `openlark-client` preludes — no longer export deprecated
  `openlark_client::Config`; use `CoreConfig` or `Client::builder()` instead.
- **`Client.config()` now returns `&openlark_core::config::Config`** (was `&openlark_client::Config`).
  Access fields via methods: `client.config().app_id()`, `client.config().base_url()`, etc.
- **Migration**: Replace `use open_lark::AuthClient` → access via `client.auth` field
  or use `open_lark::auth` module namespace directly. Replace `client.config().app_id`
  → `client.config().app_id()` (method call, not field access)

### Deprecated

- `openlark_client::Config` — planned for removal after the migration window.
  Use `Client::builder()` or `openlark_core::config::Config` directly.

### Added

- `SecurityClient` struct in `openlark-security` — proper wrapper with `Deref`
  to `SecurityServices` (replaces `Arc<SecurityServices>` alias)
- `XxxClient` type aliases in all business crates for consistent naming:
  `WorkflowClient`, `PlatformClient`, `ApplicationClient`, `HelpdeskClient`,
  `MailClient`, `AnalyticsClient`, `UserClient`
- `[package.metadata.docs.rs]` configuration for complete documentation generation
- `docs/CLIENT_NAMING_CONVENTION.md` — naming convention documentation

### Changed

- `openlark-core` no longer enables `testing` feature by default. Crates using
  `openlark_core::testing` in tests must add `openlark-core = { features = ["testing"] }`
  to their `[dev-dependencies]`.
- All business crate `XxxClient` types now exported from source crates instead of
  defined as type aliases in `openlark-client`

### Removed

- `#![allow(async_fn_in_trait)]` from `openlark-client` (MSRV 1.88 no longer needs it)

### Compatibility

#### Typed APIs

#### Helpers & Convenience Methods

#### Breaking Changes

#### Deprecations

#### Migration Notes

### Added

### Changed

### Fixed

## [0.16.1] - 2026-05-20

### Added

- **feat(api)**: 同步 70 个新增飞书 API catalog 条目，并补齐 application v7、docs drive/minutes、HR corehr v2、IM reaction、mail v1、meeting v1、spark v1 等 typed SDK 模块。
- **coverage(api)**: 将 application、communication、docs、hr、mail、meeting、platform 等相关 crate 的 strict API 覆盖率恢复到 0 missing APIs。

### Changed

- **build(deps)**: 放宽 `uuid` 与 `serde_with` 的精确版本锁定，降低下游依赖解析冲突风险。

## [0.16.0] - 2026-05-10

### 🔄 变更

- **style(fmt)**: 统一代码格式化，修复多个文件的格式问题
- **docs(docPath)**: 为 260+ 个 API 文件补充 docPath 官方文档链接
- **refactor(api)**: 删除 explorer/permission v2 的函数式 API，统一使用 Builder 模式
- **refactor(api)**: 统一 platform/helpdesk 40 个文件的 execute() 委托模式，消除代码重复
- **refactor(validate)**: 统一 44 个文件的必填字段校验，使用 validate_required! 宏替换手工校验
- **refactor(types)**: 替换 calendar v4 的 serde_json::Value 为强类型结构体
- **fix(exports)**: 补充 5 个 mod.rs 文件的模型显式导出
- **fix(url)**: 修复 exchange_binding/get.rs 的 API 端点路径拼写错误
- **ci**: 修复 clippy 警告和文档注释缺失
- **build(deps)**: 升级安全相关依赖（tokio-tungstenite、url、reqwest）
- **build(rust)**: 对齐 Rust 2024 / MSRV 1.88

### 🐛 修复

- **fix(ci)**: 修复 CI 持续失败问题（clippy 警告、格式问题）
- **fix(security)**: 添加 max_response_size / ResponseTooLarge HTTP 与 WebSocket 响应大小限制
- **fix(security)**: Token/PII 日志脱敏
- **fix(security)**: path 参数 percent-encoding 安全修复
- **fix(code)**: 生产代码与测试代码 unwrap() 清理
- **fix(auth)**: AuthTokenProvider 多租户缓存 key 修复

## [0.15.0] - 2026-04-05

### 🔄 变更

- **release(root)**: 将工作区版本与根 crate 文案切换到 `0.15.0`
- **docs(release)**: 新增 `0.15` 迁移指南、public API 稳定性策略与正式版发布清障清单
- **ci(examples)**: 为根 README 对齐示例与主推 examples 增加编译校验入口
- **build(metadata)**: 修正 crates.io 元数据中的仓库与文档链接

### 🐛 修复

- **fix(release)**: 修复 GitHub Release 对 RC tag 一律标为正式版的问题
- **fix(docs)**: 修复多个 crate README 中错误的 crate 名、仓库链接和过期版本示例

## [0.15.0-rc.2] - 2026-03-26

### 🔄 变更

- **refactor(root)**: 将 `openlark` 收敛为唯一官方入口 crate，直接导出 `Client`、`ClientBuilder`、`Config`、`RequestOption`、`CoreError` 等高频类型
- **refactor(features)**: 重构根 crate feature 模型，移除面向用户的 `client`/`protocol` 心智，统一为业务 feature、技术 feature 与组合 feature
- **refactor(client)**: 将 `openlark-client` 明确为高级入口，不再作为普通用户的默认接入方式
- **docs(examples)**: 统一 README 和主 examples 到 `openlark` 根入口，修复 `workflow` 示例门槛与实际依赖不一致问题
- **build(lints)**: 将 `workspace.lints` 真正落到各成员 crate，统一工作区 lint 配置

## [0.15.0-rc.1] - 2026-03-17

### ✨ 新增功能

- **feat(webhook)**: 集成 openlark-webhook 模块到工作空间（8 个 API）
  - 自定义机器人、Webhook 事件处理
- **feat(hr)**: 实现 462 个 API (Wave 1-5)，涵盖招聘、CoreHR、考勤、薪酬等模块，总计 562 个 API
- **feat(workflow)**: 完成 workflow 模块 100% API 覆盖（117 个 API）
  - TASK v1 剩余 28 个 API、TASK v2 剩余 24 个 API
  - APPROVAL v4 16 个 API
  - BOARD 模块命名规范修复
- **feat(platform)**: 完成 openlark-platform Transport API 迁移（102 个 API）
- **feat(ai)**: 完成 openlark-ai 模块 27 个 API 实现
- **feat**: 实现缺失的 bizTag API（100% 覆盖）
- **feat(examples)**: 新增长连接 WebSocket Echo 示例并补充测试
- **feat(core)**: 新增测试基础设施模块（testing）
  - `test_runtime()` - 安全的测试运行时
  - `assert_res_ok!`, `assert_err_contains!` 等断言宏
- **feat(client)**: 新增 LazyService 延迟初始化工具
- **docs**: 添加 AGENTS.md 项目知识库

### 🔄 变更

- **refactor(docs)**: 简化 API 入口设计，删除 Service 层，统一 Request 模式
- **refactor(docs)**: 将 glob 重导出转换为显式导出（258 → 7 处）
- **perf(docs)**: 优化 Config 传递，使用 `Arc<Config>` 替代 `Config`
- **refactor(meeting)**: 统一 Request 模式，删除冗余 RequestBuilder
- **refactor(hr)**: 统一架构并添加 feature gating 支持
- **refactor(core)**: 为 testing 模块添加 feature gate
- **refactor(core)**: 清理未使用的空 features，将测试依赖移动到 dev-dependencies
- **refactor**: 实现显式导出系统，消除 251+ 个通配符导出
- **style(security)**: 修复命名规范异常，替换硬编码 URL，统一代码风格

### 🐛 修复

- **fix(core)**: 统一 validate_required 语义，支持字符串 trim
- **fix(docs)**: 修复 sheets_v2 数据读取 API 路径
- **fix(docs)**: 修复 Arc<Config> 类型不匹配错误
- **fix(docs)**: 修复 explorer v2 模块编译错误和导出问题
- **fix(hr)**: 添加 CoreHR 缺失的 API 端点定义并修复语法错误
- **fix**: 修复 no-default-features 编译错误
- **fix**: 修复多个 crate 的代码风格和导出
- **fix(examples)**: 修复 examples 编译错误
- **fix(ci)**: 修复 Coverage 工作流覆盖率收集问题（多次迭代修复）

### 🧪 测试

- 大幅提升测试覆盖率至 ~47%
- 为所有主要模块添加测试：docs、workflow、platform、cardkit、hr、meeting、auth、core
- 为 workflow v1/v2 模块添加完整测试套件
- 迁移 44 个测试文件到新框架，消除 144 处 `Runtime::new().unwrap()`

## [0.15.1] - 2025-11-20

### 🔄 架构优化 - openlark-docs 链式调用支持与 API 覆盖率更新

#### ✅ 核心能力增强

- **🔗 openlark-docs 完整链式调用支持** - 通过 openlark-client 提供流畅的链式调用体验
  - **DocsClient 集成** - Client 结构体包含 DocsClient 字段，启用 `docs` feature 即可使用
  - **完整链式调用路径** - `client.docs.ccm.drive.v1()`, `client.docs.ccm.sheets.v3()`, `client.docs.base.bitable()` 等
  - **类型安全** - 编译时验证所有链式调用路径

#### 📊 openlark-docs API 覆盖率验证

- **✅ 254 个 API，100% 完成** - 全面验证 openlark-docs 的 API 实现情况
  - **✅ 零未完成标记** - 无 TODO/FIXME/unimplemented! 标记
  - **✅ 代码质量优异** - 所有实现文件经过验证，零编译警告

#### 📈 模块实现状态详情

| 模块 | API 数量 | 已实现 | 未实现 | 完成率 |
|------|---------|--------|--------|--------|
| **CCM** | 174 | 174 | 0 | 100% |
| **BASE** | 49 | 49 | 0 | 100% |
| **BAIKE** | 27 | 27 | 0 | 100% |
| **MINUTES** | 4 | 4 | 0 | 100% |

#### 🏗️ 架构优化

- **链式调用架构** - DocsClient 通过字段链式访问所有子服务
  - **模块化设计** - ccm, base, baike, minutes 清晰的功能分层
  - **类型安全接口** - 提供服务访问器方法，如 `client.docs.ccm.drive.v1()`
  - **配置透传** - 支持从 DocsClient 获取底层服务

#### 📋 文档与示例

- **链式调用文档** - 详细的链式调用路径和使用示例
- **API 验证报告** - `docs/API_COVERAGE_REPORT.md` 提供详细的实现状态
- **模块级文档** - 每个 AGENTS.md 提供模块特定的使用指南

#### 🔧 技术债务清理

- **零未完成标记** - 扫描所有 API 文件，无 TODO/FIXME/unimplemented! 标记
- **代码质量优秀** - 所有实现文件通过编译和 lint 检查
- **架构清晰** - 严格的模块划分和命名规范

#### 📊 性能与质量

- **编译性能** - 默认功能 0.6s，全功能验证 0.37s
- **零警告构建** - 所有模块通过 clippy 检查
- **测试覆盖** - 核心功能完整测试覆盖
