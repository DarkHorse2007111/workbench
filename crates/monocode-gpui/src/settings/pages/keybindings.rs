//! React's command names, defaults, scopes, filter and shortcut recorder.
use crate::{
    settings::{Preferences, SettingsView},
    theme::*,
};
use gpui::{AnyElement, Context, FontWeight, Role, div, prelude::*, px};
#[derive(Clone, Copy)]
pub(crate) struct Binding {
    pub command: &'static str,
    pub keys: &'static str,
    pub when: &'static str,
    pub fixed: bool,
}
pub(crate) const BINDINGS: &[Binding] = &[
    Binding {
        command: "App: Settings",
        keys: "⌘,",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "App: Search",
        keys: "⌘K",
        when: "始终",
        fixed: false,
    },
    #[cfg(target_os = "macos")]
    Binding {
        command: "App: Focus Prompt",
        keys: "⌘L",
        when: "当前聊天或会话",
        fixed: false,
    },
    Binding {
        command: "App: Go to File",
        keys: "⌘P",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "App: Command Palette",
        keys: "⌘⇧P",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "App: Find in Files",
        keys: "⌘⇧F",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "App: Open Project",
        keys: "⌘O",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "App: New Window",
        keys: "⌘⇧N",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "App: Quick Composer",
        keys: "⌘⇧Space",
        when: "任何位置",
        fixed: false,
    },
    Binding {
        command: "App: Toggle Sidebar",
        keys: "⌘B",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "App: Toggle Session Sidebar",
        keys: "⌘⇧B",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "App: Switch Model",
        keys: "⌘.",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "App: Toggle Mono",
        keys: "⌘I",
        when: "有 Mono 的项目",
        fixed: false,
    },
    Binding {
        command: "Composer: Toggle Workspace",
        keys: "⌘⇧G",
        when: "草稿会话的输入框",
        fixed: false,
    },
    Binding {
        command: "View: Reload",
        keys: "⌘⇧R",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "View: Zoom In",
        keys: "⌘+",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "View: Zoom Out",
        keys: "⌘-",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "View: Reset Zoom",
        keys: "⌘0",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "Tab: New",
        keys: "⌘T",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "Tab: Close Others",
        keys: "⌘⌥T",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "Tab: Close All",
        keys: "⌘⇧W",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "Tab: Next",
        keys: "⌘⇧]",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "Tab: Previous",
        keys: "⌘⇧[",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "Tab: Cycle Next",
        keys: "⌃Tab",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "Tab: Cycle Previous",
        keys: "⌃⇧Tab",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "Tab: Back",
        keys: "⌘[",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "Tab: Forward",
        keys: "⌘]",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "Tab: Activate 1–8",
        keys: "⌘1 … ⌘8",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "Tab: Activate Last",
        keys: "⌘9",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "Session: Archive",
        keys: "⌘⇧A",
        when: "sessionFocus && !overlay",
        fixed: false,
    },
    Binding {
        command: "Session: Stop",
        keys: "Esc",
        when: "sessionBusy && !terminalFocus",
        fixed: true,
    },
    Binding {
        command: "Session: Previous",
        keys: "⌘⇧↑",
        when: "!overlay && (!textFocus || emptyComposer)",
        fixed: false,
    },
    Binding {
        command: "Session: Next",
        keys: "⌘⇧↓",
        when: "!overlay && (!textFocus || emptyComposer)",
        fixed: false,
    },
    Binding {
        command: "Session: Previous in Current Tab",
        keys: "⌘↑",
        when: "!overlay && (!textFocus || emptyComposer)",
        fixed: false,
    },
    Binding {
        command: "Session: Next in Current Tab",
        keys: "⌘↓",
        when: "!overlay && (!textFocus || emptyComposer)",
        fixed: false,
    },
    Binding {
        command: "Project: Previous",
        keys: "⌘⇧←",
        when: "!overlay && (!textFocus || emptyComposer)",
        fixed: false,
    },
    Binding {
        command: "Project: Next",
        keys: "⌘⇧→",
        when: "!overlay && (!textFocus || emptyComposer)",
        fixed: false,
    },
    Binding {
        command: "Project: Move Back",
        keys: "⌘⌥⇧←",
        when: "!overlay && (!textFocus || emptyComposer)",
        fixed: false,
    },
    Binding {
        command: "Project: Move Forward",
        keys: "⌘⌥⇧→",
        when: "!overlay && (!textFocus || emptyComposer)",
        fixed: false,
    },
    Binding {
        command: "Pane: Close",
        keys: "⌘W",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "Pane: Split Right",
        keys: "⌘D",
        when: "!editorFocus",
        fixed: false,
    },
    Binding {
        command: "Pane: Split Down",
        keys: "⌘⇧D",
        when: "!editorFocus",
        fixed: false,
    },
    Binding {
        command: "Pane: Focus Left",
        keys: "⌘⌥←",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "Pane: Focus Right",
        keys: "⌘⌥→",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "Pane: Focus Up",
        keys: "⌘⌥↑",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "Pane: Focus Down",
        keys: "⌘⌥↓",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "Terminal: New",
        keys: "⌘`",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "Terminal: New Tab",
        keys: "⌘⇧`",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "Terminal: Toggle Dock",
        keys: "⌘J",
        when: "始终",
        fixed: false,
    },
    Binding {
        command: "Editor: Find",
        keys: "⌘F",
        when: "editorFocus",
        fixed: false,
    },
    Binding {
        command: "Editor: Replace",
        keys: "⌘⌥F",
        when: "editorFocus",
        fixed: false,
    },
];
/// The Chinese name a command is shown under. `Binding::command` itself is
/// the persisted preference key other modules look up, so it stays English.
pub(crate) fn command_label(command: &'static str) -> &'static str {
    match command {
        "App: Settings" => "应用：设置",
        "App: Search" => "应用：搜索",
        "App: Focus Prompt" => "应用：聚焦输入框",
        "App: Go to File" => "应用：转到文件",
        "App: Command Palette" => "应用：命令面板",
        "App: Find in Files" => "应用：在文件中查找",
        "App: Open Project" => "应用：打开项目",
        "App: New Window" => "应用：新建窗口",
        "App: Quick Composer" => "应用：快捷输入框",
        "App: Toggle Sidebar" => "应用：切换侧边栏",
        "App: Toggle Session Sidebar" => "应用：切换会话侧栏",
        "App: Switch Model" => "应用：切换模型",
        "App: Toggle Mono" => "应用：切换 Mono",
        "Composer: Toggle Workspace" => "输入框：切换工作区",
        "View: Reload" => "视图：重新加载",
        "View: Zoom In" => "视图：放大",
        "View: Zoom Out" => "视图：缩小",
        "View: Reset Zoom" => "视图：重置缩放",
        "Tab: New" => "标签页：新建",
        "Tab: Close Others" => "标签页：关闭其他",
        "Tab: Close All" => "标签页：全部关闭",
        "Tab: Next" => "标签页：下一个",
        "Tab: Previous" => "标签页：上一个",
        "Tab: Cycle Next" => "标签页：循环切换到下一个",
        "Tab: Cycle Previous" => "标签页：循环切换到上一个",
        "Tab: Back" => "标签页：后退",
        "Tab: Forward" => "标签页：前进",
        "Tab: Activate 1–8" => "标签页：激活第 1–8 个",
        "Tab: Activate Last" => "标签页：激活最后一个",
        "Session: Archive" => "会话：归档",
        "Session: Stop" => "会话：停止",
        "Session: Previous" => "会话：上一个",
        "Session: Next" => "会话：下一个",
        "Session: Previous in Current Tab" => "会话：当前标签页中的上一个",
        "Session: Next in Current Tab" => "会话：当前标签页中的下一个",
        "Project: Previous" => "项目：上一个",
        "Project: Next" => "项目：下一个",
        "Project: Move Back" => "项目：向前移动",
        "Project: Move Forward" => "项目：向后移动",
        "Pane: Close" => "窗格：关闭",
        "Pane: Split Right" => "窗格：向右拆分",
        "Pane: Split Down" => "窗格：向下拆分",
        "Pane: Focus Left" => "窗格：聚焦左侧",
        "Pane: Focus Right" => "窗格：聚焦右侧",
        "Pane: Focus Up" => "窗格：聚焦上方",
        "Pane: Focus Down" => "窗格：聚焦下方",
        "Terminal: New" => "终端：新建",
        "Terminal: New Tab" => "终端：新建标签页",
        "Terminal: Toggle Dock" => "终端：切换终端面板",
        "Editor: Find" => "编辑器：查找",
        "Editor: Replace" => "编辑器：替换",
        _ => command,
    }
}
pub(super) fn quick_composer_label(p: &Preferences) -> String {
    p.keybindings
        .get("App: Quick Composer")
        .and_then(|s| s.clone())
        .map(|s| shortcut_label(&s))
        .unwrap_or_else(|| "⌘⇧Space".into())
}
/// A command's shortcut as shown, honoring the user's rebinding; `None`
/// once they have disabled it.
pub(crate) fn command_shortcut(p: &Preferences, command: &str) -> Option<String> {
    match p.keybindings.get(command) {
        Some(Some(s)) => Some(shortcut_label(s)),
        Some(None) => None,
        None => {
            let keys = BINDINGS.iter().find(|r| r.command == command)?.keys;
            Some(if cfg!(target_os = "macos") {
                keys.into()
            } else {
                keys.replace('⌘', "Ctrl+")
                    .replace('⇧', "Shift+")
                    .replace('⌥', "Alt+")
                    .replace('⌃', "Ctrl+")
            })
        }
    }
}
pub(crate) fn shortcut_label(shortcut: &str) -> String {
    let parts: Vec<_> = shortcut.split('-').collect();
    let mut label = String::new();
    for part in parts {
        label.push_str(&match part {
            "cmd" => "⌘".into(),
            "ctrl" => if cfg!(target_os = "macos") {
                "⌃"
            } else {
                "Ctrl+"
            }
            .into(),
            "alt" => if cfg!(target_os = "macos") {
                "⌥"
            } else {
                "Alt+"
            }
            .into(),
            "shift" => if cfg!(target_os = "macos") {
                "⇧"
            } else {
                "Shift+"
            }
            .into(),
            "space" => "Space".into(),
            "up" => "↑".into(),
            "down" => "↓".into(),
            "left" => "←".into(),
            "right" => "→".into(),
            "tab" => "Tab".into(),
            key => key.to_uppercase(),
        });
    }
    label
}
impl SettingsView {
    pub(super) fn keybindings_page(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let query = self.keybinding_query.trim().to_lowercase();
        let rows: Vec<_> = BINDINGS
            .iter()
            .filter(|r| cfg!(target_os = "macos") || r.command != "App: Quick Composer")
            .filter(|r| {
                format!(
                    "{} {} {} {}",
                    command_label(r.command),
                    r.command,
                    self.binding_label(r),
                    r.when
                )
                    .to_lowercase()
                    .contains(&query)
            })
            .copied()
            .collect();
        let action = div()
            .flex()
            .items_center()
            .gap_3()
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(content(0.4))
                    .child(format!(
                        "{} {}",
                        rows.len(),
                        if rows.len() == 1 {
                            "个快捷键"
                        } else {
                            "个快捷键"
                        }
                    )),
            )
            .child(
                div()
                    .h(px(28.))
                    .w(px(176.))
                    .flex()
                    .items_center()
                    .gap_2()
                    .rounded_md()
                    .border_1()
                    .border_color(content(0.1))
                    .px_2()
                    .child(icon("search-01", 14.))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .child(self.keybinding_filter.clone()),
                    ),
            )
            .into_any_element();
        let mut children = vec![
            div()
                .flex()
                .items_center()
                .border_b_1()
                .border_color(content(0.1))
                .bg(content(0.05))
                .px_4()
                .py_2()
                .text_size(px(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(content(0.4))
                .child(div().min_w_0().flex_1().child("命令"))
                .child(div().w(px(160.)).flex_shrink_0().child("快捷键"))
                .child(div().w(px(112.)).flex_shrink_0().child("生效条件"))
                .into_any_element(),
        ];
        if rows.is_empty() {
            children.push(super::super::widgets::note("没有匹配的快捷键"));
        }
        for row in rows {
            let command = row.command;
            let recording = self.recording.as_deref() == Some(command);
            let modified = self.prefs.keybindings.contains_key(command);
            let disabled = self.prefs.keybindings.get(command) == Some(&None);
            let label = if recording {
                if self.recording_preview.is_empty() {
                    "请按键…".into()
                } else {
                    self.recording_preview.clone()
                }
            } else {
                self.binding_label(&row)
            };
            children.push(
                div()
                    .h(px(44.))
                    .flex()
                    .items_center()
                    .border_b_1()
                    .border_color(content(0.05))
                    .px_4()
                    .text_size(px(12.))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_color(content(if disabled { 0.45 } else { 1. }))
                            .child(command_label(command)),
                    )
                    .child(
                        div()
                            .w(px(160.))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .gap(px(2.))
                            .child(
                                div()
                                    .id(gpui::SharedString::from(format!("shortcut-{command}")))
                                    .debug_selector(move || format!("shortcut-{command}"))
                                    .role(if row.fixed { Role::Label } else { Role::Button })
                                    .aria_label(format!(
                                        "更改“{}”的快捷键",
                                        command_label(command)
                                    ))
                                    .h(px(24.))
                                    .w(px(112.))
                                    .flex()
                                    .items_center()
                                    .truncate()
                                    .rounded_md()
                                    .border_1()
                                    .border_color(if recording {
                                        accent_color()
                                    } else {
                                        content(0.15)
                                    })
                                    .px(px(6.))
                                    .font_family(crate::fonts::mono())
                                    .text_size(px(11.))
                                    .text_color(content(if disabled {
                                        0.35
                                    } else if row.fixed {
                                        0.6
                                    } else {
                                        0.8
                                    }))
                                    .child(label)
                                    .when(!row.fixed, |d| {
                                        d.cursor_pointer().hover(|s| s.bg(content(0.1))).on_click(
                                            cx.listener(move |this, _, window, cx| {
                                                this.recording = Some(command.into());
                                                this.recording_preview.clear();
                                                this.recording_error = None;
                                                window.focus(&this.recorder_focus, cx);
                                                cx.notify();
                                            }),
                                        )
                                    }),
                            )
                            .when(modified, |d| {
                                d.child(
                                    div()
                                        .id(gpui::SharedString::from(format!("reset-{command}")))
                                        .debug_selector(move || format!("reset-shortcut-{command}"))
                                        .role(Role::Button)
                                        .aria_label(format!(
                                            "重置“{}”的快捷键",
                                            command_label(command)
                                        ))
                                        .p_1()
                                        .rounded_md()
                                        .cursor_pointer()
                                        .hover(|s| s.bg(content(0.1)))
                                        .child(icon("rotate-ccw", 14.))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.update(cx, |p| {
                                                p.keybindings.remove(command);
                                            })
                                        })),
                                )
                            }),
                    )
                    .child(
                        div()
                            .w(px(112.))
                            .flex_shrink_0()
                            .truncate()
                            .font_family(crate::fonts::mono())
                            .text_size(px(11.))
                            .text_color(content(0.4))
                            .child(row.when),
                    )
                    .into_any_element(),
            );
        }
        if let Some(error) = &self.recording_error {
            children.push(
                div()
                    .px_4()
                    .py_2()
                    .text_size(px(11.))
                    .text_color(gpui::rgb(0xf87171))
                    .child(error.clone())
                    .into_any_element(),
            );
        }
        vec![self.group(None,true,"快捷键",Some("点击某个快捷键即可录制新的按键。录制时按 Delete 可停用它。".into()),Some(action),children)]
    }
    fn binding_label(&self, row: &Binding) -> String {
        command_shortcut(&self.prefs, row.command).unwrap_or_else(|| "已停用".into())
    }
    pub(in crate::settings) fn record_key(
        &mut self,
        key: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) {
        let Some(command) = self.recording.clone() else {
            return;
        };
        cx.stop_propagation();
        if key.key == "escape" || key.key == "tab" {
            self.recording = None;
            cx.notify();
            return;
        }
        if matches!(
            key.key.as_str(),
            "platform" | "control" | "alt" | "shift" | "function"
        ) {
            return;
        }
        let bare = !key.modifiers.platform
            && !key.modifiers.control
            && !key.modifiers.alt
            && !key.modifiers.shift;
        if bare && matches!(key.key.as_str(), "backspace" | "delete") {
            self.recording = None;
            self.update(cx, |p| {
                p.keybindings.insert(command, None);
            });
            return;
        }
        let shortcut = key.unparse();
        self.recording_preview = shortcut_label(&shortcut);
        if bare || (!key.modifiers.platform && !key.modifiers.control && !key.modifiers.alt) {
            self.recording_error = Some("请搭配 Command、Control 或 Option 键一起使用。".into());
            cx.notify();
            return;
        }
        if command == "Tab: Activate 1–8"
            && !matches!(
                key.key.as_str(),
                "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8"
            )
        {
            self.recording_error = Some("“标签页：激活第 1–8 个”需要使用 1 到 8 的数字键".into());
            cx.notify();
            return;
        }
        if let Some(other) = BINDINGS.iter().find(|r| {
            r.command != command
                && (default_shortcuts(r).contains(&shortcut)
                    || self
                        .prefs
                        .keybindings
                        .get(r.command)
                        .and_then(|s| s.as_ref())
                        == Some(&shortcut))
        }) {
            self.recording_error = Some(format!("已被“{}”占用", command_label(other.command)));
            cx.notify();
            return;
        }
        self.recording = None;
        self.recording_error = None;
        self.update(cx, |p| {
            p.keybindings.insert(command, Some(shortcut));
        });
    }
}

fn default_shortcuts(row: &Binding) -> Vec<String> {
    let shortcut = row
        .keys
        .replace(
            '⌘',
            if cfg!(target_os = "macos") {
                "cmd-"
            } else {
                "ctrl-"
            },
        )
        .replace('⌃', "ctrl-")
        .replace('⌥', "alt-")
        .replace('⇧', "shift-")
        .replace('↑', "up")
        .replace('↓', "down")
        .replace('←', "left")
        .replace('→', "right")
        .replace('+', "=")
        .to_lowercase();
    let chords = if shortcut.contains('…') {
        let prefix = shortcut.split('1').next().unwrap_or("");
        (1..=8).map(|i| format!("{prefix}{i}")).collect()
    } else {
        vec![shortcut]
    };
    chords
        .into_iter()
        .filter_map(|s| gpui::Keystroke::parse(&s).ok().map(|s| s.unparse()))
        .collect()
}
