//! GeneralPage and UpdateRow.
use crate::notifications::updater::{self, Action};
use crate::settings::{
    SettingsView,
    widgets::{primary_button, secondary_button},
};
use crate::theme::*;
use gpui::{AnyElement, Context, FontWeight, div, prelude::*, px};

impl SettingsView {
    pub(super) fn general_page(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let p = self.prefs.clone();
        let alerts = vec![
            self.row(
                Some("sounds"),
                true,
                "提示音",
                Some("在有活动、回合完成和有更新时播放提示音。".into()),
                vec![
                    self.toggle("sounds", "提示音", p.sounds, false, cx, |this, on, cx| {
                        this.update(cx, |p| p.sounds = on)
                    }),
                ],
            ),
            self.row(
                Some("notifications"),
                false,
                "通知",
                Some("在提醒到期、智能体完成或需要你输入时提醒你。".into()),
                {
                    let mut controls = self.notification_permission_controls(cx);
                    controls.push(self.toggle(
                        "notifications",
                        "通知",
                        p.notifications,
                        false,
                        cx,
                        |this, on, cx| {
                            this.update(cx, |p| p.notifications = on);
                            if on {
                                this.probe_notification_permission(true, cx);
                            }
                        },
                    ));
                    controls
                },
            ),
        ];
        let mut workspace = vec![
            self.row(
                Some("file-tabs"),
                true,
                "文件标签页",
                Some("选择文件在哪里打开。".into()),
                vec![self.segmented(
                    "file-tabs",
                    "文件标签页",
                    &p.file_tabs,
                    &[("pane", "聊天旁边"), ("workspace", "顶部栏")],
                    cx,
                    |this, v, cx| this.update(cx, |p| p.file_tabs = v.into()),
                )],
            ),
            self.row(
                Some("file-word-wrap"),
                false,
                "自动换行",
                Some("长行自动换行以适应编辑器宽度。".into()),
                vec![self.toggle(
                    "file-word-wrap",
                    "自动换行",
                    p.file_word_wrap,
                    false,
                    cx,
                    |this, on, cx| this.update(cx, |p| p.file_word_wrap = on),
                )],
            ),
            self.row(
                Some("tab-animations"),
                false,
                "标签页动画",
                Some("标签页打开和关闭时显示动画。".into()),
                vec![self.toggle(
                    "tab-animations",
                    "标签页动画",
                    p.tab_animations,
                    false,
                    cx,
                    |this, on, cx| this.update(cx, |p| p.tab_animations = on),
                )],
            ),
            self.row(
                Some("notes"),
                false,
                "笔记",
                Some("在项目导航中显示笔记。用 @note 引用已保存的笔记。".into()),
                vec![
                    self.toggle("notes", "笔记", p.notes, false, cx, |this, on, cx| {
                        this.update(cx, |p| p.notes = on)
                    }),
                ],
            ),
        ];
        if cfg!(target_os = "macos") {
            workspace.push(self.row(
                Some("quick-composer"),
                false,
                "快捷输入框",
                Some(format!(
                    "在任意应用中按 {} 呼出。按 Return 在后台开始会话；按 ⌘Return 则直接打开它。可在“快捷键”中更改此快捷键。",
                    super::keybindings::quick_composer_label(&p)
                ).into()),
                {let mut controls=Vec::new();if let Some(error)=&self.ctx.quick_error{controls.push(super::super::widgets::note(error.clone()));}controls.push(self.toggle(
                    "quick-composer",
                    "快捷输入框",
                    p.quick_composer,
                    false,
                    cx,
                    |this, on, cx| this.update(cx, |p| p.quick_composer = on),
                ));controls},
            ));
        }
        workspace.push(self.row(
            Some("search-panel"),
            false,
            "以命令面板形式搜索",
            Some(
                "将搜索以悬浮面板的形式显示在当前工作之上，而不是打开一个带独立标签页的页面。"
                    .into(),
            ),
            vec![self.toggle(
                "search-panel",
                "以命令面板形式搜索",
                p.search_panel,
                false,
                cx,
                |this, on, cx| this.update(cx, |p| p.search_panel = on),
            )],
        ));
        workspace.push(self.row(
            Some("working-agents"),
            false,
            "工作中的智能体",
            Some("显示所有项目中正在进行的聊天。已完成的聊天会保留到你打开为止。".into()),
            vec![self.toggle(
                "working-agents",
                "工作中的智能体",
                p.working_agents,
                false,
                cx,
                |this, on, cx| this.update(cx, |p| p.working_agents = on),
            )],
        ));
        workspace.push(self.row(
            Some("action-opens-terminal"),
            false,
            "运行操作时显示终端",
            Some(
                "运行操作时打开终端。关闭后，操作在后台运行。".into(),
            ),
            vec![self.toggle(
                "action-opens-terminal",
                "运行操作时显示终端",
                p.action_opens_terminal,
                false,
                cx,
                |this, on, cx| this.update(cx, |p| p.action_opens_terminal = on),
            )],
        ));
        workspace.push(self.row(
            Some("terminal-placement"),
            false,
            "终端",
            Some("新终端在哪里打开：停靠在聊天下方、作为会话侧栏中的一个标签页（专注布局），或作为标题栏中的独立标签页。".into()),
            vec![self.segmented(
                "terminal-placement",
                "终端",
                p.terminal_placement(),
                &[("bottom", "底部"), ("panel", "侧栏"), ("title", "标题栏")],
                cx,
                |this, v, cx| this.update(cx, |p| p.set_terminal_placement(v)),
            )],
        ));
        if cfg!(target_os = "windows") {
            workspace.push(self.row(
                Some("close-to-tray"),
                false,
                "关闭到托盘",
                Some("关闭窗口时将其隐藏到系统托盘而不是退出，这样运行中的智能体可以继续工作。可从托盘图标重新打开，并在其菜单中真正退出。关闭此项后，关闭窗口即结束该窗口。".into()),
                vec![self.toggle(
                    "close-to-tray",
                    "关闭到托盘",
                    p.close_to_tray,
                    false,
                    cx,
                    |this, on, cx| this.update(cx, |p| p.close_to_tray = on),
                )],
            ));
        }
        let version = crate::notifications::updater::version();
        let about = vec![
            self.row(
                Some("update"),
                true,
                div()
                    .flex()
                    .items_baseline()
                    .gap_2()
                    .child("版本")
                    .child(
                        div()
                            .font_family(crate::fonts::mono())
                            .text_size(px(12.))
                            .font_weight(FontWeight::NORMAL)
                            .text_color(content(0.45))
                            .child(version),
                    ),
                Some(
                    cx.try_global::<updater::Shared>()
                        .and_then(|shared| updater::status(&shared.0, cx))
                        .unwrap_or_else(|| {
                            "查看发行说明，并检查应用和智能体的更新。".into()
                        })
                        .into(),
                ),
                vec![
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            secondary_button("whats-new", "新功能", false, false)
                                .child("新功能")
                                .on_click(cx.listener(|_, _, _, cx| {
                                    cx.emit(crate::settings::SettingsEvent::WhatsNew)
                                })),
                        )
                        .child(
                            secondary_button(
                                "check-harness-updates",
                                "检查智能体程序更新",
                                false,
                                false,
                            )
                            .child("检查智能体程序更新")
                            .on_click(cx.listener(|_, _, _, cx| {
                                cx.emit(crate::settings::SettingsEvent::CheckHarnessUpdates)
                            })),
                        )
                        .child(self.app_update_button(cx))
                        .into_any_element(),
                ],
            ),
        ];
        vec![
            self.group(None, true, "提醒", None, None, alerts),
            self.group(None, false, "工作区", None, None, workspace),
            self.group(None, false, "关于", None, None, about),
        ]
    }
}
impl SettingsView {
    /// Check for updates, or once one is found, install it in place.
    fn app_update_button(&self, cx: &mut Context<Self>) -> AnyElement {
        let updater = cx
            .try_global::<updater::Shared>()
            .map(|shared| shared.0.clone());
        match updater.as_ref().map(|u| updater::action(u, cx)) {
            Some(Action::Install(version)) => {
                let label = format!("更新到 {version}");
                let mut ink = shell_fill();
                ink.a = 1.;
                primary_button("check-updates", label.clone(), false)
                    .child(icon("arrow-down-circle", 14.).text_color(ink))
                    .child(label)
                    .on_click(move |_, _, cx| {
                        if let Some(updater) = &updater {
                            updater::install(updater, cx)
                        }
                    })
                    .into_any_element()
            }
            Some(Action::Busy(label)) => {
                secondary_button("check-updates", label.clone(), false, true)
                    .child(icon("loader", 14.).text_color(content(0.7)))
                    .child(label)
                    .into_any_element()
            }
            Some(Action::Check) | None => {
                secondary_button("check-updates", "检查更新", false, false)
                    .child(icon("refresh-cw", 14.).text_color(content(0.7)))
                    .child("检查更新")
                    .on_click(cx.listener(|_, _, _, cx| {
                        cx.emit(crate::settings::SettingsEvent::CheckAppUpdates)
                    }))
                    .into_any_element()
            }
        }
    }
}
