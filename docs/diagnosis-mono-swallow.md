# 诊断报告：Mono 带工具调用回合回复被吞（第二意见）

> **基线**：工作目录 `/Users/darkhorse/Developer/workbench-diag2`，分支 `diag/mono-swallow`，提交 `41aea008`（`release: 1.0.1`）。
> **范围**：纯代码诊断（未修改代码、未运行 `cargo`）。
> **第二意见核心结论**：
> 1. **在 `41aea008` 代码库中存在明确、可 100% 复现的“带工具回合永久吞掉 assistant 正文”缺陷**：最核心根因是 `TranscriptView::mono_prose_hidden` 在同回合存在后置 `tool`/`reasoning` 时**永久隐藏**前面已完成的 `assistant` 正文（而系统提示词 `mono::instructions` 明确指示 Mono 在写完回复后调用 `memory.add`），并与 `run_turn_using` 开局插入的空 `assistant("")` 占位行叠加，直接击穿“首段豁免”并破坏 `mono_spoke()`，导致全回合正文蒸发、页面只剩签名头与大片空白。
> 2. **关键负向取证（版本/客户端差异预警）**：在 `41aea008` 全仓库（GPUI 桌面端 `crates/`、React 前端 `src/`、移动端 `mobile/` 及全部 git 历史）中，**均不存在**渲染于助手位置的「圆形 `?` 空气泡」组件/图标，也**不存在**名为 `quotes` 的结构体字段或 JSON 键。若用户截图确实出现了这两个元素，需优先核对实测运行的实际客户端/分支/二进制版本（见第 3、4 节）。

---

## 1. 完整链路（事件 → 存储 → 重建 → 渲染）

### 1.1 Mono 回合发起与上下文注入
1. **入队与持久化**：用户在 Mono 对话发送消息 → `Conversation::send_follow_up`（`crates/monocode-gpui/src/conversation.rs:903-916`）发出 `mono::Submitted` → `Monos::enqueue`（`crates/monocode-gpui/src/monos/mod.rs:921-942`）将 `Message` 写入 `mono.outbox` 并调用 `Roster::save` 落盘到侧库 `monocode.db.gpui.sqlite3` 的 `settings` 表（key = `"mono-roster"`，`crates/monocode-core/src/mono.rs:286-291`、`crates/monocode-core/src/store/shared.rs:478-498`、`crates/monocode-core/src/store/shared/settings.rs:26,73-87`）。
2. **派发回合**：`Monos::dispatch`（`crates/monocode-gpui/src/monos/mod.rs:943-1032`）确认 `persisted_messages` 后调用 `Conversation::mono_dispatch`（`crates/monocode-gpui/src/conversation/mono.rs:192-258`）→ `launch_prompt`（`crates/monocode-gpui/src/conversation.rs:1038-1547`）。注意 `conversation.rs:1175-1183` 在 `settings.mono.is_some()` 时跳过乐观 `submit_prompt`。
3. **后台启动与空 `assistant` 占位行**：工作线程 `run_turn_using`（`crates/monocode-gpui/src/runtime.rs:169-267`）：
   - `Store::load` 加载窗口内历史（`runtime.rs:169`）；
   - 追加 `user`（或 `mono-system`）行及附件清单（`runtime.rs:179-198`）；
   - **在 Provider 输出任何 token 之前，立即调用 `transcript.begin("assistant")`（`runtime.rs:200`）插入一条空文本的 `assistant("")` 占位行**；
   - 立即通过 `write_rows_with_message`（`runtime.rs:204-209`）落盘，写回合元信息到 `agent-settings:<id>`（`runtime.rs:226`、`crates/monocode-gpui/src/runtime/persistence.rs:110-122`），并向 UI 发送首帧 `Update`（`runtime.rs:230-267`）。
4. **Mono 文件与提示词注入**：
   - 文件布局位于 `<app_data>/monos/<mono_id>/{SOUL.md, MEMORY.md, habits.json, heartbeat.json, memory/*.md}`（`crates/monocode-core/src/mono/files.rs:6-15,226-242`）；
   - `runtime.rs:443-491` 加载上述文件并结合 `mono::instructions`（`crates/monocode-core/src/mono.rs:368-401`）拼装规则与 `<monocode_context>`，回合成功后将摘要 hash 写入 `settings` 表的 `mono-context:<session_id>`（`runtime.rs:450,913-921`）。

### 1.2 工具调用（tool call start / result）与 `chat.card` / `artifacts.write`
1. **App 桥接通道**：Provider 通过 stdio MCP 服务器 `monocode_app`（工具名 `app`，`crates/monocode-core/src/mono/bridge.rs:276-396`）或 CLI `monocode-gpui app ACTION --json ...` 经本地环回 TCP 连回 `mono::bridge::Server`（`bridge.rs:72-181`）。
2. **Provider 事件流解析**：各 Provider 解析 `tool` 开始/更新/完成与文本/思考帧，输出统一的 `Event::{BeginAssistant, Text, Reasoning, Tool, Done, ...}`：
   - Codex：`crates/monocode-core/src/provider.rs:657-740,1181-1286`（`codex_tool`）；
   - Claude：`crates/monocode-core/src/provider.rs:787-977`（`stream_event` / `assistant` / `user.tool_result` / `result`）；
   - ACP（Antigravity/Devin/Hermes 等）：`crates/monocode-core/src/provider/acp.rs:896-1068`；
   - Pi / OMP：`crates/monocode-core/src/provider/pi.rs:485-594`；
   - OpenCode：`crates/monocode-core/src/provider/opencode/events.rs:342-376,890-960`。
3. **`run_turn_using` 写入内存 `Transcript.rows`**（`crates/monocode-gpui/src/runtime.rs:633-911`）：
   - `Event::BeginAssistant`（`695-705`）：仅在末尾不是空 `assistant` 时追加新 `assistant` 行；
   - `Event::Text`（`706-713`）：末尾不是 `assistant` 时先 `begin("assistant")`，再按 2048B/12 行切块追加（`crates/monocode-core/src/transcript.rs:6,57-90`）；
   - `Event::Reasoning`（`714-724`）：末尾不是 `reasoning` 时先 `begin("reasoning")` 再 `append`；
   - `Event::Tool`（`725-742`）：按 `tool.id` 在 `tool_rows` 索引新建或原地覆写 `role = "tool"` 行。**若工具调用发生在任何正文之前，`rows` 即形成 `[user, assistant(""), tool, ..., assistant("正文")]`——开头的空 `assistant("")` 滞留在 `turn` 起点**。
4. **`chat.card` / `artifacts.write` 卡片延迟投递链路**：
   - `Monos::app_call_ready`（`crates/monocode-gpui/src/monos/host.rs:599-717`）用 `mono::cards::parse`（`crates/monocode-core/src/mono/cards.rs:9-86`）校验参数，在 `settings` 表记录幂等回执 `mono-app-receipt:<session>:<hash>`（`host.rs:69-89`），随后调用 `Monos::hold_card`（`crates/monocode-gpui/src/monos/cards.rs:520-526`）；
   - 对于 Mono 主对话（非 `self.running` habit 运行），`hold_card` **并不立刻写进 transcript**，而是把 `"mono-card:{json}"` 推入 `mono.pending_reports` 并保存到 `mono-roster`（`monos/cards.rs:523-525`、`host.rs:657-658,711-712`）；
   - 直到本回合结束（`conversation.rs:1457-1528` 将 `busy = false`、`transcript.streaming(false)` 并发出 `SessionChanged`），`Monos::dispatch`（`crates/monocode-gpui/src/monos/mod.rs:973-1015`）才在 `ready_for_external` 成立后逐条调用 `Conversation::mono_post("mono-card", text, cx)`（`crates/monocode-gpui/src/conversation/mono.rs:316-353`）追加 `role = "mono-card"` 行。

### 1.3 存储层（`monocode.db` + `monocode.db.gpui.sqlite3` + `monos/*`）
1. **流式防抖与终态落盘**：`PendingSave::flush`（`crates/monocode-gpui/src/runtime/persistence.rs:8,45-86`，默认 650ms 节流、边界事件立即刷盘）和回合收尾（`runtime.rs:1014-1054`）调用 `Store::write_rows`（`crates/monocode-core/src/store.rs:770-821`）→ `Store::shared_write_rows`（`crates/monocode-core/src/store/shared.rs:1185-1253`）。
2. **乐观快照校验与 block 合并**：
   - `shared_write_rows` 校验 `HistoryRevision`（`shared.rs:1195-1205`），不匹配则直接报错拒绝覆盖；
   - `blocks::merge`（`crates/monocode-core/src/store/shared/blocks.rs:436-530`）先用 `blocks::project` 展开已有 blocks，将增量 `Row` 覆盖/追加后再回写为 JSON blocks；
   - 索引型 Mono 写入 `monocode.db` 的 `mono_blocks`/`mono_turns` 窗口（`crates/monocode-core/src/store/shared/window.rs:19-70`、`shared.rs:1040-1048`），非索引会话写入 `sessions.blocks_json`（`shared.rs:1050`）。
3. **关键序列化/反序列化语义**：
   - `blocks::project_content`（`blocks.rs:154-168`）：当 `role == "assistant"` 且 `text.is_empty()` 且 `!block["monoCard"].is_object()` 时**不会丢弃**，仍投影为 `Row { role: "assistant", text: "", first: true }`。因此 `runtime.rs:200` 产生的空 `assistant("")` 会永久落盘并在重开应用后再次出现。
   - `blocks::update`（`blocks.rs:257-271`）将 `mono-card` 存为 `{"role":"assistant","text":"","monoCard":{...}}`；重读时 `project_content` 跳过其空文本，`project_block`（`blocks.rs:214-223`）再把它投影为 `role: "mono-card"` 元数据行。

### 1.4 Transcript 重建与渲染
1. **UI 接收更新**：`Conversation::launch_prompt` 消费 `rx`（`crates/monocode-gpui/src/conversation.rs:1218-1537`）→ `transcript.patch(update.start, update.rows, cx)`（`1270`）；终态时再调用 `transcript.streaming(false, cx)`（`1504`）。
2. **行模型重建（`TranscriptView::patch_view` → `rebuild_rows`）**（`crates/monocode-gpui/src/transcript.rs:2928-3108,3114-3930`）：
   - `Body::WorkLine`（`3368-3409`）：在回合首个非 prompt/非卡片/非 reaction 行上生成，Mono 下由 `mono_turn_header`（`4929` → `1179-1288`）渲染吉祥物头像 + 名字 + 实时状态 ticker；
   - `<reaction>` 拦截（`3483-3484,3561-3582`）：以 `<reaction>` 开头的 `assistant` 行进入专属分支，不生成 `Body::Markdown`；
   - **Mono 隐藏过滤（`3583-3591`）**：`self.mono` 下，全部 `tool`/`reasoning` 行隐藏，且**凡是 `self.mono_prose_hidden(at) == true`（`1827-1862`）的 `assistant` 行一律跳过，不生成任何 `Body::Markdown`**；
   - `Body::MonoCard`（`3541-3553,3832-3843`）与 `Body::Launch`（`3844-3855`）：由 `monos::cards::render` / `launch`（`4909-4912` → `crates/monocode-gpui/src/monos/cards.rs:144-360`）渲染；
   - `Body::Actions`（`3858-3883`）：仅在 `end == turn_end` 且 `source[at].role != "mono-card"` 且非续跑时生成；
   - 分组排序与分割线（`3890-3917`）：按 `(group, !(pending || user), row.key)` 排序后调用 `mono_divider::insert`（`crates/monocode-gpui/src/transcript/mono_divider.rs:5-32`）；
   - 用户消息（`3690-3736,5282-5499`）：`Body::Plain` 在超 4 行或多块时截断并渲染 `Show more` / `Show less`（`5465`）。

---

## 2. 候选断点分析（7 个已验证断点）

### 断点 1（最高危）：`mono_prose_hidden` 在后置 `tool`/`reasoning` 出现时永久隐藏正文 + `runtime.rs:200` 空 `assistant("")` 击穿首段豁免
- **位置**：`crates/monocode-gpui/src/transcript.rs:1827-1862,3583-3586`；`crates/monocode-gpui/src/runtime.rs:200`；`crates/monocode-core/src/mono.rs:396`；`crates/monocode-core/src/store/shared/blocks.rs:154-159`。
- **触发条件与吞字机理**：
  1. `mono_prose_hidden(at)`（`transcript.rs:1857-1861`）规定：只要同回合内 `self.source[at + 1..end]` 存在任何 `r.first && matches!(r.role.as_str(), "tool" | "reasoning")`，函数**无视 `self.streaming`（即使回合早已结束、甚至重启重读 DB 后）永久返回 `true`**，直接跳过该 `assistant` 行的全部 `Body::Markdown`。
  2. **系统提示词主动制造该条件**：`crates/monocode-core/src/mono.rs:396` 明确指示 Mono：「*Keep useful facts through memory.add/replace/remove, saved **after you have written your reply** rather than before or in the middle of it*」。Mono 写完完整答复后再调用 `memory.add` / `chat.card` / `artifacts.write` / `sessions.start`（或模型尾部多出一条 `reasoning`），就必然在正文后面产生一个 `tool`/`reasoning` 行。
  3. **`runtime.rs:200` 空占位行顺带击穿“首段豁免”**：`transcript.rs:1845-1851` 原本想豁免回合里的第一段 `assistant`（条件：`self.source[turn..start].iter().all(|r| !r.first || r.role == "reasoning")`）。但由于 `runtime.rs:200` 在开局先塞了空 `assistant("")` 在 `rows[turn]`：只要模型先调工具（或先 `reasoning` 再调工具），真正的第一段 `assistant("完整答复")` 必然落在 `start > turn`，此时 `source[turn..start]` 包含 `rows[turn]`（`first == true && role == "assistant"`，不等于 `"reasoning"`），**首段豁免直接失效**！
  4. **最终视觉表现**：对于 `[user, assistant(""), tool_1, assistant("完整答复"), tool_2(memory.add/chat.card)]`（或 `[user, assistant(""), reasoning, tool_1, assistant("完整答复"), tool_2]`）：
     - `rows[turn]`（`assistant("")`）生成 `Body::WorkLine` 签名头，但 Markdown 渲染 0 行；
     - `tool_1`、`tool_2` 被 `3584` 隐藏；
     - `assistant("完整答复")` 被 `3585`（`mono_prose_hidden == true`）**永久隐藏**；
     - 助手位置只剩签名头（+ 可选卡片）与大片空白，完整答复彻底消失；且纯文字回合 `[user, assistant("完整答复")]` 因为没有后续 `tool`/`reasoning` 且直接复用 `rows[turn]`，完全正常！**完美吻合“纯文字正常、带工具调用就吞回复”现象**。

### 断点 2（高危）：`runtime.rs:200` 空 `assistant("")` 使 `mono_spoke()` 恒返回 `false`，导致 steer / 续跑回合吞掉前段正文
- **位置**：`crates/monocode-gpui/src/transcript.rs:431-453,1785-1820,1855-1856`；`crates/monocode-gpui/src/runtime.rs:200,664,682`。
- **触发条件与吞字机理**：
  - `mono_spoke(source, from, to)`（`transcript.rs:431-453`）扫描回合首个非 `reasoning` 行：当遇到 `rows[turn]`（空 `assistant("")`）时，第 `445` 行 `!text.is_empty()` 为 `false`，随后第 `449` 行**无条件置 `working = true`**，此后循环对本回合剩余的所有 `assistant` 行一律不再检查，最终返回 `false`。
  - 当用户在工具执行期间追加消息（`Event::FollowUp` steer，写入 `joined_turn: Some(*root_turn)`，`runtime.rs:682`）或触发 `mono-system` 续跑时，`mono_group_start`（`1799`）因 `!mono_spoke(...)` 将两轮并入同一组，进而 `mono_next_run_continues(turn, end)`（`1813-1820`）为 `true`，触发 `mono_prose_hidden` 第 `1855-1856` 行，把前一段已输出的 `assistant` 正文整段隐藏。

### 断点 3（中-高危）：`chat.card` / `artifacts.write` 延迟入库（`hold_card` → `pending_reports` → `mono_post`）引发快照冲突、掉盘或隐藏操作栏
- **位置**：`crates/monocode-gpui/src/monos/host.rs:599-717`、`crates/monocode-gpui/src/monos/cards.rs:447-526`、`crates/monocode-gpui/src/monos/mod.rs:973-1015`、`crates/monocode-gpui/src/conversation/mono.rs:262-294,316-353`、`crates/monocode-core/src/store/shared.rs:1195-1205`、`crates/monocode-gpui/src/transcript.rs:3858-3865`。
- **触发条件与吞字机理**：
  1. **并发写冲突致流式正文未落盘**：回合流式写入（`PendingSave::flush`）与 `mono_patch_card`（例如 `refresh_cards` 异步拉取 PR/session 状态后回写，`monos/cards.rs:508,515`）或另一窗口共享同一 `monocode.db`。一旦外部修改推进了存储内容，`shared_write_rows`（`shared.rs:1202-1205`）的 `HistoryRevision` 校验失败并拒写，本回合内存中的 assistant 文本未能落盘，重载后只剩开局落盘的空 `assistant("")` 占位。
  2. **`mono-card` 追尾抑制 `Body::Actions`**：`mono_post("mono-card", ...)` 把卡片行追加到回合末尾后，回合最后一行变成 `role == "mono-card"`；`transcript.rs:3860` 条件 `self.source[at].role != "mono-card"` 导致该回合不再生成 `Body::Actions`（复制/查看活动按钮消失，用户无法点击活动面板找回被隐藏的文本）。
  3. 附带协议漂移：`host.rs:626-630` 对 `chat.card(type="session")` 写入大写 `"Working"` / `"Saved"`，而 `monos/cards.rs:254-260` 仅匹配小写 `"working" | ...`，全部回退成 `"done"`。

### 断点 4（中危）：`<reaction>` 前缀分支吞掉含正文或格式不完整的回复
- **位置**：`crates/monocode-gpui/src/transcript.rs:3381,3483-3484,3561-3582`。
- **触发条件与吞字机理**：
  - 第 `3484` 行只要 `self.mono && role == "assistant" && text.trim().starts_with("<reaction>")` 就判定 `reaction = true`，进入第 `3561` 行的 `else if reaction` 分支（跳过 `Body::Markdown` 渲染）。
  - 但第 `3563-3567` 行又要求 `strip_suffix("</reaction>")` 且内部 ≤ 16 字符才挂角标。若模型先输出 `<reaction>👍</reaction>` 再紧跟正文，或标签未闭合/超长，既不渲染角标也不渲染 Markdown 正文，整条回复被完全吞掉。

### 断点 5（中-高危）：Provider 协议层在工具调用回合丢弃 `assistant` 文本
- **位置**：
  - Claude：`crates/monocode-core/src/provider.rs:789-792,832-875,958-966`；
  - Codex：`crates/monocode-core/src/provider.rs:701-708,1181-1200`；
  - OpenCode v2：`crates/monocode-core/src/provider/opencode/events.rs:353-375`。
- **触发条件与吞字机理**：
  1. **Claude `result` 兜底失效 & key 复用**：`provider.rs:959` 以 `if !self.begun` 决定是否从 `result` 帧回填文本；若工具调用前已发过一句开场白（`mono.rs:387` 明确要求这样做），`self.begun` 已为 `true`，工具调用后若因流式缺失仅在 `result` 带回最终答复，兜底被直接跳过。此外若缺少 `stream_event.message_start`，`self.claude_message` 不递增（`790`），工具前后多条 `assistant` 帧共用 dedup key `"0"`（`874`），`snapshot_remainder` 可能截断或合并错位。
  2. **Codex `turn/completed` 忽略 `agentMessage`**：`provider.rs:701-708` 遍历 `p["turn"]["items"]` 仅调用 `self.codex_tool`（`1195-1199` 忽略 `agentMessage`）。若工具后最终 `agentMessage` 丢失增量 delta / `item/completed`，回合结束不会从 `turn.items` 补回文本。
  3. **OpenCode v2 `backfill` 跳过早期序号**：`opencode/events.rs:369` 若 `ordinal <= last` 且该段未流式到达，直接 `continue`，漏掉工具调用前后的未送达文本段。

### 断点 6（中危）：`streaming` 未收尾或后台任务挂起时，`mono_prose_hidden` 持续隐藏整段回复
- **位置**：`crates/monocode-gpui/src/transcript.rs:1854,2669-2789`、`crates/monocode-core/src/provider.rs:968-976`、`crates/monocode-core/src/provider/acp.rs:908-914`、`crates/monocode-gpui/src/conversation.rs:1457-1504`。
- **触发条件与吞字机理**：
  - `mono_prose_hidden` 第 `1854` 行在 `self.streaming && at >= self.live_start && end == self.source.len()` 期间强制隐藏非首段正文，依赖 `conversation.rs:1504` 的 `streaming(false)` 才放行。
  - 当工具调用触发后台任务未收敛（如 Claude `claude_background`/`claude_pending` 非空不发 `Event::Done`，`provider.rs:968-976`；ACP `Stage::Background`，`acp.rs:908-914`）或 `monocode_app` 调用挂起时，`streaming` 长期为 `true`，正文始终被隐藏，界面只留头部和空白。

### 断点 7（中危）：空 `assistant("")` + 全隐藏正文下的占位渲染空洞
- **位置**：`crates/monocode-gpui/src/transcript.rs:1045-1068,3368-3409,3583-3591,3858-3883`。
- **触发条件与吞字机理**：
  - 当断点 1/2 触发时，`rows[turn]`（空 `assistant("")`）仍通过 `3368-3393` 产出 `Body::WorkLine`（Mono 签名头），随后 Markdown 解析空串产生 0 行；真实正文与工具行均被跳过；末尾 `Body::Actions` 在 `output.is_empty()` 时仅绘制一个小 `check` + 活动图标且默认 `opacity = 0`（hover 才显，`1045-1051`）。整体视觉即为「只有头部占位 + 大片空白」。

---

## 3. 「圆形 `?` 空气泡」来源核查

### 3.1 代码核查结论（`41aea008` 负向取证）
在当前仓库基线 `41aea008`（涵盖 GPUI 桌面端 `crates/monocode-gpui`、React 前端 `src/`、移动端 `mobile/` 及全部 git 历史）的 **Mono 对话渲染路径中，不存在任何渲染「圆形 `?` 空气泡」的组件、图标资源或分支**：

- **GPUI 图标资源全检**：`crates/monocode-gpui/assets/` 与 `crates/monocode-gpui/assets/hugeicons/` 下无任何 `help-circle` / `question` / `?` SVG 资源。
- **GPUI 源码全检**：`crates/monocode-gpui/src/transcript.rs` 与 `crates/monocode-gpui/src/monos/` 下没有任何将字符 `"?"` 作为 UI 气泡/占位渲染的分支；全 crate 仅 `/btw` 旁白特效 `crates/monocode-gpui/src/conversation/btw.rs:1768` 使用了飘散的 `"?"` 粒子（非消息气泡）。
- **React / Mobile 全检**：`src/shared/ui/icons.tsx:61,186` 导出的 `CircleHelp`（`HelpCircleIcon`）仅用于 PR 检查状态 `src/features/inbox/ui/InboxPrChecks.tsx:83` 与编排预览 `src/features/orchestration/ui/OrchestrationPreview.tsx:387`，从未进入 `AgentTranscript.tsx` 或任何 Mono 对话组件；`mobile/src/features/sessions/` 与 `mobile/modules/monocode-link/ios/` 中同样不存在助手位置的 `?` 气泡。

### 3.2 `41aea008` 中助手/消息位置实际存在的圆形或占位元素对照

| 位置与组件 | 渲染分支 | 视觉形态 | 与「圆形 `?` 空气泡」差异 |
| :--- | :--- | :--- | :--- |
| `mono_turn_header`（`crates/monocode-gpui/src/transcript.rs:1221-1288`）→ `monos::avatar::avatar`（`crates/monocode-gpui/src/monos/avatar.rs:43-135`） | `Body::WorkLine`（`transcript.rs:4929`） | 14px 像素吉祥物贴片 + Mono 名称；未知 mascot 回退到索引 1（`"ghost"`，`avatar.rs:44`） | **不是 `?`**；但正文被断点 1 吞掉后，它就是助手位置唯一可见元素 + 下方大片空白 |
| `monos::cards::choices` 未选标记（`crates/monocode-gpui/src/monos/cards.rs:57-66`） | `Body::MonoCard` 且 `type == "choices"` | 16px `rounded_full` 空心圆环（旁带选项文字） | 无 `?`，且带选项文本 |
| `reaction_badge`（`transcript.rs:1290-1323`）/ iOS `reactionBadge`（`mobile/modules/monocode-link/ios/TranscriptPresentation.swift:396-411`） | 助手回复精确匹配 `<reaction>...</reaction>`（`transcript.rs:3561-3582`） | 用户气泡左上角圆角/34px 圆形徽章 | 挂在**用户气泡**角标而非助手空位；仅当模型输出 `<reaction>?</reaction>` 或字体缺字回退为 `?` 时才出现 `?` |
| `mono_actions` 空输出态（`transcript.rs:1066-1067`） | `Body::Actions` 且 `output.is_empty()` | `check` + `list-bullet` 图标（hover 才显示） | 不是 `?`，非气泡 |
| `monos::cards::render` 兜底分支（`monos/cards.rs:269-359`） | `Body::MonoCard` 且 `type` 不在 `document/choices/session` | 圆角卡片 + `file` 图标 + 空标题 + `Open` 按钮 | 不是圆形 `?` 气泡 |

### 3.3 差异解释（第二意见关键判断）
结合第 4 节（`quotes` 字段在本仓同样完全不存在），最合理的解释有二：
1. **实测环境与 `41aea008` 存在客户端/分支错位**（高概率）：用户截图/报告来自另一前端/分支、上游未合并版本，或非本仓的 MonoCode 变体（该客户端有独立的 `quotes` 引用卡组件，并对未知/空助手块渲染圆形 `?` 占位图标）。
2. **若确认实测就是 `41aea008` 编译产物**：则助手空白由**断点 1/2** 直接导致，所谓“圆形 `?`”需核查截图原图是否为像素 `ghost` 头像（`avatar.rs:44`）、缺字 emoji 渲染的 `reaction_badge`，或是 `wip/hardcoded-zh` 之外的未提交改动。

---

## 4. 用户消息「带 `quotes` 字段进入引用卡（含「收起」）」核查

### 4.1 代码核查结论（`41aea008` 负向取证）
- 对 `diag/mono-swallow`（`41aea008`）全仓库执行精确搜索及全历史搜索（`git log --all -S '"quotes"'`）：**结果为空**。
- `crates/`、`src/`、`mobile/`、`host/` 中**不存在 `quotes` 结构体字段、JSON key、数据库列，也没有独立的“带「收起」的用户引用卡”组件**。

### 4.2 本仓 `41aea008` 中「引用」与「收起」的真实机制
1. **引用机制（纯文本 `> ` 前缀，不产生 `quotes` 字段）**：
   - GPUI 桌面端：点击助手操作栏 `Quote response`（`crates/monocode-gpui/src/transcript.rs:1127-1139`）或划词菜单（`crates/monocode-gpui/src/transcript/selection.rs:591-605`）→ `Conversation::mono_quote`（`crates/monocode-gpui/src/conversation/mono.rs:82-93`）→ `monocode_core::composer::append_selection_quote`（`crates/monocode-core/src/composer.rs:13-38`），将选中内容格式化为 `> ...\n\n` 纯文本写入输入框，最终作为普通 `role = "user"` 文本 block 存储。
   - React 前端：`src/features/sessions/model/quoteDraft.ts:52-61` + `src/features/monos/ui/MonoComposer.tsx:193-204`，同样拼为 `> ...\n\n` 纯文本。
   - 移动端：`mobile/src/app/mono/[monoId].tsx:236-242` 同样拼为 `> {quoted}\n\n{text}`；仅 iOS 原生列表 `mobile/modules/monocode-link/ios/TranscriptPresentation.swift:314-339` 会解析开头 `"> "` 到 `"\n\n"` 绘制单行圆角引用胶囊（无「收起」按钮）。
2. **「收起」（`Show less`）机制（超 4 行/多 chunk 自动折叠）**：
   - GPUI 桌面端 `crates/monocode-gpui/src/transcript.rs:3712-3724,5310-5321,5450-5474`：普通用户气泡（`Body::Plain`）在 `user_link.is_none()` 时，只要内容**超过 4 个折行**（`prompt_lines(&text, window) > 4`）或**超过单个存储 chunk**（`text_rows.len() > 1`，单块上限 2048B 或 12 行，`crates/monocode-core/src/transcript.rs:6,63-75`），就会在气泡底部显示 `Show more` / `Show less`（`transcript.rs:5465`；在本地参考分支 `wip/hardcoded-zh` 第 `5426` 行被汉化为 `展开` / `收起`）。
   - React 端（`src/features/sessions/ui/AgentTranscript.tsx:2821-2835`）与移动端（`mobile/src/features/sessions/TranscriptTurn.tsx:298-312`、`TranscriptPresentation.swift:355`）使用相同的 4 行截断 + `Show more`/`Show less`。
   - **注意**：GPUI 用户气泡 `Body::Plain` 使用纯文本 `StyledText`（`transcript.rs:5396-5420`），即使文本以 `> ` 开头也不会渲染为 Markdown 引用卡（只有助手 `Body::Markdown` 在 `transcript.rs:5267-5269` 渲染 `md.quote > 0` 的左边框引用）。
3. **跨版本/跨客户端兼容性提醒**：
   - 若外部进程/新版前端确实向 `monocode.db` 写入了 `block["quotes"]`，`41aea008` 的 `blocks::project_content`（`crates/monocode-core/src/store/shared/blocks.rs:113-175`）会完全忽略该字段；但反过来，如果另一个未在本仓的前端版本将长消息或特定消息包进了基于 `quotes` 字段的折叠引用卡，同时把 `41aea008` 产生的空 `assistant("")` / `monoCard` 块误渲染为圆形 `?` 气泡，就会一次性同时产生用户报告的全部 UI 症状。**开工改代码前，建议先确认复现机器上的二进制版本及 `monocode.db` 中该回合的原始 `block_json`**。

---

## 5. 最可能的 1–2 个根因、修复建议与回归测试

### 根因排序（基于 `41aea008` 实证代码）

#### 根因 1（P0，必然触发）：`mono_prose_hidden` 将后置 `tool`/`reasoning` 之前的正式回复永久隐藏 + 开局空 `assistant("")` 破坏首段豁免
- **证据链**：`runtime.rs:200`（插入空 `assistant("")`） + `blocks.rs:154-159`（持久化保留空 `assistant`） + `mono.rs:396`（提示词要求写完回复后调 `memory.add`） + `transcript.rs:1845-1861`（`mono_prose_hidden` 既因开头空 `assistant` 令首段豁免失效，又因尾随 `tool`/`reasoning` 永久隐藏正文）。
- **直接后果**：任何「先调工具 → 写完整回复 → 调 `memory.add`/`chat.card`/`artifacts.write`」或「先空占位 → 写回复 → 尾随 `tool`/`reasoning`」的 Mono 回合，在结束后及重启重读后，完整正文都会被 100% 吞掉。

#### 根因 2（P0/P1，强关联耦合）：空 `assistant("")` 污染 `mono_spoke()` 与 `blocks::project_content` + `mono-card` 追尾抑制 `Body::Actions`
- **证据链**：`transcript.rs:431-453`（`mono_spoke` 遇空 `assistant("")` 后把 `working` 置 `true` 导致恒返 `false`）→ `transcript.rs:1799,1813-1820,1855-1856`（steer/续跑吞掉前段正文）；以及 `transcript.rs:3860`（`mono-card` 追尾导致 `Body::Actions` 消失，无法打开活动面板）。
- *(辅助加固项)*：Provider 层 Claude `if !self.begun`（`provider.rs:959`）与 Codex `turn/completed` 忽略 `agentMessage`（`provider.rs:701-708`）也应一并补齐兜底，避免底层丢字。

---

### 修复建议（具体到函数与伪代码）

#### 修复 1：修正 `TranscriptView::mono_prose_hidden` 与 `mono_spoke`（`crates/monocode-gpui/src/transcript.rs`）
核心原则：
1. 跳过空白 `assistant("")` 占位行，不让它污染首段豁免与 `mono_spoke()`；
2. 回合结束后（非 streaming），**绝不能因为后面有 `tool`/`reasoning`（如 `memory.add`、`chat.card`、`artifacts.write`）就把回合内最后一段（或唯一一段）非空 `assistant` 正文隐藏**——至少必须保证每个有非空正文（非 `<reaction>`）的已完成 Mono 回合，其最终答复正文一定可见！

```rust
// 辅助函数：判断位于 `at` 的首行消息是否为非空、非 <reaction> 的助手正文
fn is_real_assistant_prose(source: &[Row], at: usize, limit: usize) -> bool {
    if source[at].role != "assistant" || !source[at].first {
        return false;
    }
    let end = (at + 1..limit)
        .find(|&i| source[i].first)
        .unwrap_or(limit);
    let text: String = source[at..end].iter().map(|r| r.text.as_str()).collect();
    let trimmed = text.trim();
    !trimmed.is_empty() && !trimmed.starts_with("<reaction>")
}

// 1) crates/monocode-gpui/src/transcript.rs: mono_spoke (L431-453)
pub(crate) fn mono_spoke(source: &[Row], from: usize, to: usize) -> bool {
    let mut working = false;
    let base = from.min(to);
    for (offset, row) in source[base..to].iter().enumerate() {
        let at = base + offset;
        if row.is_prompt() {
            working = false;
        } else if row.first && row.role != "reasoning" {
            if row.role == "assistant" {
                if is_real_assistant_prose(source, at, to) {
                    if !working {
                        return true;
                    }
                } else {
                    // 空 assistant("") 占位行或 <reaction> 不应提前把 working 置 true！
                    continue;
                }
            }
            working = true;
        }
    }
    false
}

// 2) crates/monocode-gpui/src/transcript.rs: mono_prose_hidden (L1827-1862)
fn mono_prose_hidden(&self, at: usize) -> bool {
    let end = (at + 1..self.source.len())
        .find(|&i| self.source[i].is_prompt())
        .unwrap_or(self.source.len());
    let turn = self.source[..at]
        .iter()
        .rposition(Row::is_prompt)
        .map_or(0, |prompt| prompt + 1);
    let internal = turn > 0 && self.source[turn - 1].role == "mono-system";
    let start = self.source[..=at]
        .iter()
        .rposition(|r| r.first)
        .unwrap_or(at);
    let complete = (start + 1..self.source.len()).any(|i| self.source[i].first)
        || !(self.streaming && start >= self.live_start);

    // 首段豁免：忽略空 assistant("") 占位行与 reasoning
    let before_has_real_work = (turn..start).any(|i| {
        let r = &self.source[i];
        r.first
            && r.role != "reasoning"
            && !(r.role == "assistant" && !is_real_assistant_prose(&self.source, i, start))
    });
    if !internal && !before_has_real_work {
        return !complete;
    }

    // 流式进行中：继续把工作期间的新正文暂隐在活动轨迹中
    let live_tail = self.streaming && at >= self.live_start && end == self.source.len();
    if live_tail {
        return true;
    }

    // 续跑合并：若后接已合并的 steer/continuation 且后面已有真实正文，才隐藏前段
    if self.source.get(end).is_some_and(|row| row.role == "user")
        && self.mono_next_run_continues(turn, end)
    {
        return true;
    }

    // 关键修复：仅当本回合后续还存在【另一段真实助手正文】时，
    // 才把前面的中间过渡语隐藏到活动面板；
    // 若 `start` 已是本回合最后一段真实助手正文，即使后面跟着 memory.add / chat.card / reasoning，
    // 也绝不能隐藏它！
    let has_later_real_prose = (at + 1..end).any(|i| is_real_assistant_prose(&self.source, i, end));
    if has_later_real_prose {
        return self.source[at + 1..end].iter().any(|r| {
            r.first
                && (matches!(r.role.as_str(), "tool" | "reasoning")
                    || (internal && r.role == "assistant"))
        });
    }
    false
}
```

#### 修复 2：清理或过滤空 `assistant("")` 占位行，避免落盘污染 + 修复 `mono-card` 屏蔽 `Body::Actions`
1. **`crates/monocode-gpui/src/runtime.rs:725-742`（与 `blocks.rs:154-159`）**：
   - 当 `Event::Tool` / `Event::Reasoning` 到达时，若末尾恰好是 `runtime.rs:200` 插入的空 `assistant("")`（且无其他内容），可在入队工具前将其就地替换为工具或由 `blocks::project_content`（`crates/monocode-core/src/store/shared/blocks.rs:154-159`）对非当前流式的空 `assistant("")` 历史块跳过投影（注意需保证 `blocks::merge` 的偏移一致性，因此优先在 UI 判定函数忽略空 `assistant`，并在回合收尾 `runtime.rs:1037` 前若存在孤立空 `assistant` 则只在不破坏行号或历史兼容前提下清理）。
2. **`crates/monocode-gpui/src/transcript.rs:3858-3883`（`Body::Actions`）**：
   - 将回合末尾 `Body::Actions` 的挂载位置从 `end == turn_end && source[at].role != "mono-card"` 改为挂载在回合最后一个非 `mono-card` 之前，或干脆允许在 `mono-card` 之后仍渲染 `Body::Actions`（让 `output` 汇总整轮可见正文），保证带卡片的回合依然可复制与查看活动记录。
3. **`crates/monocode-gpui/src/transcript.rs:3483-3484,3561-3582`（`<reaction>` 严格匹配）**：
   - 仅当 `text.trim()` **同时**满足 `starts_with("<reaction>")`、`ends_with("</reaction>")` 且内部字符数 `<= 16` 时才置 `reaction = true`，否则按普通 `Body::Markdown` 渲染，防止含正文或未闭合标签被吞。
4. **`crates/monocode-gpui/src/monos/host.rs:626-630`（`chat.card` 状态大小写对齐）**：
   - 将 `"Working"` / `"Saved"` 改为 `"working"` / `"done"`（或让 `monos/cards.rs:254-260` 兼容大小写）。

---

### 可写的回归测试（可直接落入对应 `#[cfg(test)]` 模块）

1. **测试 1（`crates/monocode-gpui/src/transcript.rs`）：开局空 `assistant("")` + 前置工具 + 完整回复 + 后置 `memory.add` 工具，回合结束后正文必须可见**
   - 构造 `source`：
     `[Row("user", "帮我查一下"), Row("assistant", ""), Row("tool", read_call), Row("assistant", "这是完整答复"), Row("tool", memory_add_call)]`
   - 设置 `view.mono_mode(...)`，`streaming(false)`；
   - 断言：`view.rows` 包含渲染 `"这是完整答复"` 的 `Body::Markdown(_)` 行，且 `mono_prose_hidden(3) == false`。
2. **测试 2（`crates/monocode-gpui/src/transcript.rs`）：前置开场白 + 工具 + 最终答复 + 后置 `chat.card`（`mono-card`），开场白与最终答复均不被吞，且保留 `Body::Actions`**
   - 构造 `source`：
     `[Row("user", "整理一下"), Row("assistant", "我这就去查"), Row("tool", lookup), Row("assistant", "中间过渡"), Row("tool", step2), Row("assistant", "最终结论"), Row("tool", chat_card_tool), Row("mono-card", card_json)]`
   - 断言：`"我这就去查"`（首段）与 `"最终结论"`（末段）均可见，中间过渡 `"中间过渡"` 可隐藏，且 `view.rows` 存在 `Body::Actions`。
3. **测试 3（`crates/monocode-gpui/src/transcript.rs`）：`mono_spoke` 在空 `assistant("")` 后紧跟工具与真实正文时的行为 + steer 场景不误吞前段正文**
   - 构造 `source`：`[Row("user", "A"), Row("assistant", ""), Row("assistant", "先回你一句")]`
   - 断言：`mono_spoke(&source, 1, 3) == true`；随后追加带 `joined_turn: Some(1)` 的 steer 用户消息时，不合并隐藏 `"先回你一句"`。
4. **测试 4（`crates/monocode-gpui/src/transcript.rs`）：`<reaction>` 后附正文或未闭合时不得吞掉正文**
   - 构造 `source`：`[Row("user", "收到吗"), Row("assistant", "<reaction>👍</reaction>\n\n收到，详细情况如下")]`
   - 断言：`view.rows` 包含 `Body::Markdown(_)`，正文未被丢弃。
5. **测试 5（`crates/monocode-core/src/store/shared/blocks.rs`）：经 `blocks::merge` + `blocks::project` 落盘重读含空 `assistant`、工具与 `mono-card` 的回合后，再交由 `TranscriptView` 渲染正文不丢失**
   - 验证存储往返（write → reload）后 `assistant` 正文与 `mono-card` 均完整保留，且配合修复 1 正常显示。
