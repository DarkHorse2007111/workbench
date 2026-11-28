//! Regressions from a Mono chat (林克) where a quoted follow-up, a provider
//! handoff and a trailing tool step left the reply blank. The rows mirror the
//! saved session: user (quoted) → empty assistant → providerHandoff tool →
//! full answer → reasoning step → next user message.
use super::*;
use gpui::TestAppContext;

fn row(role: &str, text: &str) -> Row {
    Row {
        role: role.into(),
        text: text.into(),
        first: true,
        sent_at: None,
    }
}

fn handoff() -> String {
    let mut call = ToolCall::new("provider-handoff", monocode_core::tool::HANDOFF);
    call.input = r#"{"from":"Gemini 4 Carbon"}"#.into();
    call.state = ToolState::Completed;
    serde_json::to_string(&call).unwrap()
}

const ANSWER: &str = "我马上查看后台子代理存下的记录。\n\n核查结果已经全部整理完：两版草稿如下。";

fn mono(cx: &mut TestAppContext) -> gpui::Entity<TranscriptView> {
    cx.update(|cx| cx.set_reduce_motion(true));
    cx.new(|_| {
        let mut view = TranscriptView::new();
        view.mono_mode("invader", 0x459cf7, "林克");
        view
    })
}

/// The assistant prose the transcript draws for the message at `at`.
fn prose(view: &TranscriptView, at: usize) -> String {
    view.rows
        .iter()
        .filter(|r| r.key.0 == at)
        .filter_map(|r| match &r.body {
            Body::Markdown(md) => Some(markdown::row_text(md)),
            Body::Plain(t) => Some(t.to_string()),
            _ => None,
        })
        .collect()
}

#[gpui::test]
fn a_reply_after_a_tool_call_and_before_a_trailing_step_shows_whole(cx: &mut TestAppContext) {
    let view = mono(cx);
    view.update(cx, |view, cx| {
        view.patch(
            0,
            vec![
                row("user", "久留米呢"),
                row("assistant", "我已经并行启动了两个 Pro 子代理。"),
                row("user", "> 我已经并行启动了两个 Pro 子代理。\n\n结果呢"),
                row("assistant", ""),
                row("tool", &handoff()),
                row("assistant", ANSWER),
                row("reasoning", "🔧 运行命令：ls"),
                row("user", "？"),
                row("assistant", "怎么啦？"),
            ],
            cx,
        );
        assert!(
            !view.mono_prose_hidden(5),
            "the settled run's answer must not be folded into its work"
        );
        let shown = prose(view, 5);
        assert!(
            shown.contains("我马上查看后台子代理存下的记录。"),
            "{shown:?}"
        );
        assert!(
            shown.contains("两版草稿如下。"),
            "the whole answer renders: {shown:?}"
        );
        assert!(
            prose(view, 3).trim().is_empty(),
            "the empty handoff row draws no bubble"
        );
        assert!(!view.mono_prose_hidden(8));
    });
    // Settling a live run rebuilds from the final rows and keeps the answer.
    view.update(cx, |view, cx| {
        view.streaming(true, cx);
        view.patch(9, vec![row("user", "再给我发一遍")], cx);
        view.patch(10, vec![row("assistant", "")], cx);
        view.patch(11, vec![row("tool", &handoff())], cx);
        view.patch(12, vec![row("assistant", ANSWER)], cx);
        view.patch(13, vec![row("reasoning", "🔧 读取：a.md")], cx);
        view.streaming(false, cx);
        assert!(!view.mono_prose_hidden(12));
        assert!(prose(view, 12).contains("两版草稿如下。"));
    });
}

#[gpui::test]
fn interim_prose_before_later_words_still_folds_into_the_work(cx: &mut TestAppContext) {
    let view = mono(cx);
    view.update(cx, |view, cx| {
        view.patch(
            0,
            vec![
                row("user", "查一下"),
                row("reasoning", "想一想"),
                row("assistant", "先看看文件。"),
                row("tool", &handoff()),
                row("assistant", "中间的话。"),
                row("tool", &handoff()),
                row("assistant", "最终答案。"),
            ],
            cx,
        );
        assert!(!view.mono_prose_hidden(2), "the opening sentence shows");
        assert!(
            view.mono_prose_hidden(4),
            "commentary between steps stays in the trail"
        );
        assert!(!view.mono_prose_hidden(6), "the final answer shows");
    });
}

#[gpui::test]
fn a_lone_card_event_never_leaves_an_empty_frame(cx: &mut TestAppContext) {
    let view = mono(cx);
    view.update(cx, |view, cx| {
        view.patch(
            0,
            vec![
                row("user", "发个卡片"),
                row("mono-card", "{}"),
                row("mono-card", "not json"),
                row("mono-card", "  "),
                row("mono-card", r#"{"type":"habit","title":"每天背单词"}"#),
            ],
            cx,
        );
        let cards: Vec<_> = view
            .rows
            .iter()
            .filter(|r| (1..=4).contains(&r.key.0))
            .map(|r| match &r.body {
                Body::MonoCard(v) => format!("card {}", v["title"]),
                Body::Plain(t) => format!("plain {t}"),
                _ => "other".into(),
            })
            .collect();
        assert_eq!(
            cards,
            vec![
                format!("plain {CARD_UNREADABLE}"),
                format!("plain {CARD_UNREADABLE}"),
                "card \"每天背单词\"".to_string(),
            ],
            "unreadable cards say so, blank ones draw nothing"
        );
    });
}

#[gpui::test]
fn a_quoted_prompt_keeps_the_users_words_out_of_the_quote(cx: &mut TestAppContext) {
    let view = mono(cx);
    view.update(cx, |view, cx| {
        view.patch(
            0,
            vec![
                row("user", "久留米呢"),
                row("assistant", "我已经并行启动了两个 Pro 子代理。"),
                row("user", "> 我已经并行启动了两个 Pro 子代理。\n\n结果呢"),
                row("assistant", "结果在这里。"),
            ],
            cx,
        );
        let message = view.messages.iter().find(|m| m.start == 2).unwrap();
        assert_eq!(
            message.quote.as_deref(),
            Some("我已经并行启动了两个 Pro 子代理。")
        );
        let bubble = prose(view, 2);
        assert_eq!(
            bubble.trim(),
            "结果呢",
            "the bubble holds only the user's words"
        );
        assert!(
            view.messages
                .iter()
                .find(|m| m.start == 0)
                .unwrap()
                .quote
                .is_none()
        );
    });
}
