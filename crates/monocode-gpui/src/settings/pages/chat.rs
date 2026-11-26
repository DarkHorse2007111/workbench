//! ChatPage.
use crate::settings::SettingsView;
use gpui::{AnyElement, Context};

impl SettingsView {
    pub(super) fn chat_page(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let p = self.prefs.clone();
        let transcript = vec![
            self.row(
                Some("transcript-layout"),
                true,
                "对话记录布局",
                Some("以全宽或右对齐聊天气泡的形式显示提示词。".into()),
                vec![self.segmented(
                    "transcript-layout",
                    "对话记录布局",
                    &p.transcript_layout,
                    &[("full", "全宽"), ("chat", "聊天气泡")],
                    cx,
                    |this, v, cx| this.update(cx, |p| p.transcript_layout = v.into()),
                )],
            ),
            self.row(
                Some("anchor-prompts"),
                false,
                "将提示词固定在顶部",
                Some("将新提示词放在顶部，回复显示在下方。".into()),
                vec![self.toggle(
                    "anchor-prompts",
                    "将提示词固定在顶部",
                    p.anchor_prompts,
                    false,
                    cx,
                    |this, on, cx| this.update(cx, |p| p.anchor_prompts = on),
                )],
            ),
            self.row(
                Some("paced-reveal"),
                false,
                "平滑显示文字",
                Some("逐步显示收到的文字。".into()),
                vec![self.toggle(
                    "paced-reveal",
                    "平滑显示文字",
                    p.paced_reveal,
                    false,
                    cx,
                    |this, on, cx| this.update(cx, |p| p.paced_reveal = on),
                )],
            ),
            self.row(
                Some("collapse-tool-groups"),
                false,
                "折叠工具组",
                Some("始终收起工具组，即使它们正在运行。点击工具组可查看其中的步骤。".into()),
                vec![self.toggle(
                    "collapse-tool-groups",
                    "折叠工具组",
                    p.collapse_tool_groups,
                    false,
                    cx,
                    |this, on, cx| this.update(cx, |p| p.collapse_tool_groups = on),
                )],
            ),
            self.row(
                Some("fold-finished-work"),
                false,
                "收起已完成的工作",
                Some("将已完成回复中的工具调用收起到一行工作摘要下。关闭后，文字和工具组保持内联显示。".into()),
                vec![self.toggle(
                    "fold-finished-work",
                    "收起已完成的工作",
                    p.fold_finished_work,
                    false,
                    cx,
                    |this, on, cx| this.update(cx, |p| p.fold_finished_work = on),
                )],
            ),
        ];
        let composer = vec![
            self.row(
                Some("follow-up"),
                true,
                "后续消息行为",
                Some("将后续消息排队到当前回合结束，或立即插话引导当前回合。".into()),
                vec![self.segmented(
                    "follow-up",
                    "后续消息行为",
                    &p.follow_up,
                    &[("queue", "排队"), ("steer", "插话引导")],
                    cx,
                    |this, v, cx| this.update(cx, |p| p.follow_up = v.into()),
                )],
            ),
            self.row(
                Some("model-controls"),
                false,
                "模型控件",
                Some("在模型选择器旁边显示模型选项，而不是放在模型菜单里。".into()),
                vec![self.segmented(
                    "model-controls",
                    "模型控件",
                    &p.model_controls,
                    &[("menu", "菜单内"), ("beside", "旁边")],
                    cx,
                    |this, v, cx| this.update(cx, |p| p.model_controls = v.into()),
                )],
            ),
            self.row(
                Some("composer-autocorrect"),
                false,
                "自动纠正",
                Some("对提示词进行拼写检查和自动纠正。".into()),
                vec![self.toggle(
                    "composer-autocorrect",
                    "自动纠正",
                    p.autocorrect,
                    false,
                    cx,
                    |this, on, cx| this.update(cx, |p| p.autocorrect = on),
                )],
            ),
        ];
        let editor = vec![self.row(
            Some("format-on-save"),
            true,
            "保存时格式化",
            Some("保存前用 Prettier 格式化受支持的文件。".into()),
            vec![self.toggle(
                "format-on-save",
                "保存时格式化",
                p.format_on_save,
                false,
                cx,
                |this, on, cx| this.update(cx, |p| p.format_on_save = on),
            )],
        )];
        let review = vec![self.row(
            Some("diff-view"),
            true,
            "差异视图",
            Some("在编辑器中或在合并的差异视图中审查更改。".into()),
            vec![self.segmented(
                "diff-view",
                "差异视图",
                &p.diff_view,
                &[("editor", "编辑器"), ("unified", "统一视图")],
                cx,
                |this, v, cx| this.update(cx, |p| p.diff_view = v.into()),
            )],
        )];
        let extras = vec![
            self.row(
                Some("composer-mascot"),
                true,
                "输入框吉祥物",
                Some("智能体工作时显示项目吉祥物。".into()),
                vec![self.toggle(
                    "composer-mascot",
                    "输入框吉祥物",
                    p.composer_mascot,
                    false,
                    cx,
                    |this, on, cx| this.update(cx, |p| p.composer_mascot = on),
                )],
            ),
            self.row(
                Some("empty-session"),
                false,
                "空会话",
                Some("搅动抖动墨迹、玩个小游戏，或者保持空白。".into()),
                vec![self.segmented(
                    "empty-session",
                    "空会话",
                    &p.empty_session,
                    &[("ink", "墨迹"), ("games", "游戏"), ("none", "关")],
                    cx,
                    |this, v, cx| this.update(cx, |p| p.empty_session = v.into()),
                )],
            ),
        ];
        vec![
            self.group(None, true, "对话记录", None, None, transcript),
            self.group(None, false, "输入框", None, None, composer),
            self.group(None, false, "编辑器", None, None, editor),
            self.group(None, false, "代码审查", None, None, review),
            self.group(None, false, "其他", None, None, extras),
        ]
    }
}
