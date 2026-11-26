//! AppearancePage, ChatBackgroundCard, workspace themes and AccentColorPicker.
use crate::popover::{Align, Anchor, Side, popover};
use crate::settings::{
    SettingsEvent, SettingsView, SliderKind, preferences::UI_SCALE_PERCENTS,
    widgets::secondary_button,
};
use crate::theme::*;
use gpui::{
    AnyElement, Context, Focusable, Role, SharedString, Window, div, linear_color_stop,
    linear_gradient, prelude::*, px, rgb,
};

/// ACCENT_COLOR_PRESETS, after the Default swatch.
pub(crate) const ACCENTS: [(u32, &str); 6] = [
    (0x4da3f5, "蓝色"),
    (0x8b5cf6, "紫罗兰"),
    (0xec4899, "粉色"),
    (0xef4444, "红色"),
    (0xf59e0b, "橙色"),
    (0x10b981, "绿色"),
];

const EFFECTS: [(&str, &str); 6] = [
    ("none", "无"),
    ("dither", "抖动"),
    ("ascii", "ASCII"),
    ("halftone", "半调"),
    ("scanlines", "扫描线"),
    ("gradient-blur", "雾化"),
];
fn effect_description(effect: &str) -> &'static str {
    match effect {
        "dither" => "用抖动调色板重新绘制图片。",
        "ascii" => "用黑底彩色字符重新绘制图片。",
        "halftone" => "用黑底彩色印刷网点重新绘制图片。",
        "scanlines" => "添加明显的横向扫描线纹理。",
        "gradient-blur" => "模糊图片并让它渐隐到下方背景中。",
        _ => "显示原始图片。",
    }
}

pub(crate) fn parse_hex(text: &str) -> Option<u32> {
    let hex = text.strip_prefix('#')?;
    (hex.len() == 6)
        .then(|| u32::from_str_radix(hex, 16).ok())
        .flatten()
}

/// Preview the palette's neutral tones and accent at a menu icon's 16px.
pub(crate) fn swatch(surface: u32, panel: u32, solid: u32, accent: u32) -> AnyElement {
    div()
        .relative()
        .size_4()
        .overflow_hidden()
        .rounded(px(4.))
        .border_1()
        .border_color(content(0.15))
        .bg(rgb(surface))
        .child(
            div()
                .absolute()
                .top(px(2.))
                .bottom(px(2.))
                .left(px(4.))
                .right(px(-1.))
                .rounded_l(px(2.))
                .border_1()
                .border_color(rgb(solid))
                .bg(rgb(panel)),
        )
        .child(
            div()
                .absolute()
                .top(px(5.))
                .left(px(7.))
                .size(px(5.))
                .rounded_full()
                .bg(rgb(accent)),
        )
        .into_any_element()
}

impl SettingsView {
    pub(super) fn appearance_page(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let p = self.prefs.clone();
        let inset = !self.ctx.classic;
        let light = p.theme == "light"
            || (p.theme == "system"
                && matches!(
                    cx.window_appearance(),
                    gpui::WindowAppearance::Light | gpui::WindowAppearance::VibrantLight
                ));
        let mut theme = vec![self.row(
            Some("theme"),
            true,
            "主题",
            Some("“跟随系统”会随操作系统的外观切换。".into()),
            vec![self.segmented(
                "theme",
                "主题",
                &p.theme,
                &[("system", "跟随系统"), ("dark", "深色"), ("light", "浅色")],
                cx,
                |this, v, cx| this.update(cx, |p| p.theme = v.into()),
            )],
        )];
        let options = crate::settings::palettes::PALETTES
            .iter()
            .map(|&(id, label, dark, pale)| {
                let palette = if light { pale } else { dark };
                (
                    id.to_owned(),
                    SharedString::from(label),
                    Some(swatch(
                        palette.surface,
                        palette.panel,
                        palette.solid,
                        palette.accent,
                    )),
                )
            })
            .collect();
        theme.push(self.row(
            Some("workspace-theme"),
            false,
            "工作区主题",
            Some("选择一套配色预设。".into()),
            vec![self.select(
                "workspace-theme",
                "工作区主题",
                &p.workspace_theme,
                options,
                Some(192.),
                cx,
                |this, v, cx| this.update(cx, |p| p.apply_workspace_theme(v)),
            )],
        ));
        #[cfg(target_os = "linux")]
        if cx.compositor_name() == "Wayland" {
            theme.push(self.row(
                Some("wayland-window-decorations"),
                false,
                "Wayland 窗口装饰",
                Some("显示合成器的窗口装饰。Monocode 的标题栏仍会保留。".into()),
                vec![self.toggle(
                    "wayland-window-decorations",
                    "Wayland 窗口装饰",
                    p.wayland_window_decorations,
                    false,
                    cx,
                    |this, on, cx| this.update(cx, |p| p.wayland_window_decorations = on),
                )],
            ));
        }
        let accent_picker = self.accent_picker(cx);
        theme.push(self.row(
            Some("accent-color"),
            false,
            "强调色",
            Some("用于输入框的发送按钮和你的消息气泡。".into()),
            vec![accent_picker],
        ));
        theme.push(self.row(
            Some("diff-colors"),
            false,
            "差异颜色",
            Some("“色盲友好”和“高对比度”用蓝色和橙色表示更改。".into()),
            vec![self.segmented(
                "diff-colors",
                "差异颜色",
                &p.diff_palette,
                &[
                    ("default", "默认"),
                    ("colorblind", "色盲友好"),
                    ("high-contrast", "高对比度"),
                ],
                cx,
                |this, v, cx| this.update(cx, |p| p.diff_palette = v.into()),
            )],
        ));
        let mut page = vec![self.group(None, true, "主题", None, None, theme)];
        let color = vec![
                self.row(
                    Some("hue"),
                    true,
                    "色相",
                    Some("窗口和主窗格表面的基础色相。".into()),
                    vec![self.slider(SliderKind::Hue, format!("{}°", p.theme_hue), false, cx)],
                ),
                self.row(
                    Some("saturation"),
                    false,
                    "饱和度",
                    Some("色相对界面的着色强度。设为零则保持中性。".into()),
                    vec![self.slider(
                        SliderKind::Saturation,
                        format!("{}%", p.theme_saturation),
                        false,
                        cx,
                    )],
                ),
                self.row(
                    Some("dark-lightness"),
                    false,
                    "深色模式亮度",
                    Some(if light {
                        "此项只影响深色模式。你的深色模式设置会保留。".into()
                    } else {
                        "深色主题的基础亮度。数值越低越暗；零为纯黑。".into()
                    }),
                    vec![self.slider(
                        SliderKind::DarkLightness,
                        format!("{}%", p.theme_dark_lightness),
                        light,
                        cx,
                    )],
                ),
            ];
        page.push(self.group(None, false, "颜色", None, None, color));
        let translucency = vec![
                self.row(
                    Some("sidebar-opacity"),
                    true,
                    "侧边栏不透明度",
                    Some("应用于项目栏和其他玻璃效果窗格。".into()),
                    vec![self.slider(
                        SliderKind::SidebarOpacity,
                        format!("{}%", p.sidebar_opacity),
                        light,
                        cx,
                    )],
                ),
                self.row(
                    Some("main-pane-glass"),
                    false,
                    "主窗格玻璃效果",
                    Some("把半透明效果延伸到会话和编辑器背后的主窗格。".into()),
                    vec![self.toggle(
                        "main-pane-glass",
                        "主窗格玻璃效果",
                        p.body_glass,
                        light,
                        cx,
                        |this, on, cx| this.update(cx, |p| p.body_glass = on),
                    )],
                ),
            ];
        page.push(self.group(
            None,
            false,
            "半透明",
            Some(if light {
                "半透明仅在深色模式下可用。".into()
            } else {
                "桌面透过 MonoCode 显示的程度。".into()
            }),
            None,
            translucency,
        ));
        page.push(self.chat_background_card(cx));
        let scale_options = UI_SCALE_PERCENTS
            .iter()
            .map(|percent| {
                (
                    percent.to_string(),
                    SharedString::from(format!("{percent}%")),
                    None,
                )
            })
            .collect();
        let mut layout = vec![
            self.row(
                Some("inset-layout"),
                true,
                "布局",
                Some("“经典”把所有内容放在一个侧边栏里。“专注”增加了项目切换器、工作区标签页和会话侧栏。".into()),
                vec![self.segmented(
                    "inset-layout",
                    "布局",
                    if inset { "focused" } else { "classic" },
                    &[("classic", "经典"), ("focused", "专注")],
                    cx,
                    |_, value, cx| cx.emit(SettingsEvent::NewLayout(value == "focused")),
                )],
            ),
            self.row(
                Some("interface-scale"),
                false,
                "界面缩放",
                Some("缩放整个界面。也可以使用 Ctrl+=、Ctrl+- 和 Ctrl+0（macOS 上为 Cmd）。".into()),
                vec![self.select(
                    "interface-scale",
                    "界面缩放",
                    &p.ui_scale.to_string(),
                    scale_options,
                    None,
                    cx,
                    |this, v, cx| {
                        if let Ok(v) = v.parse() {
                            this.update(cx, |p| p.ui_scale = v)
                        }
                    },
                )],
            ),
            self.row(
                Some("show-excluded-files"),
                false,
                "显示被排除的文件",
                Some("在文件浏览器中显示被 Git 排除的文件和文件夹，例如构建产物和依赖项。".into()),
                vec![self.toggle(
                    "show-excluded-files",
                    "显示被排除的文件",
                    p.show_excluded_files,
                    false,
                    cx,
                    |this, on, cx| this.update(cx, |p| p.show_excluded_files = on),
                )],
            ),
        ];
        if inset {
            layout.insert(
                1,
                self.row(
                    Some("new-layout-style"),
                    false,
                    "工作区样式",
                    Some(if cfg!(target_os = "macos") {
                        "选择圆角卡片式或占满高度的方正式工作区。按 ⌘⌥L 可在两者间切换。".into()
                    } else {
                        "选择圆角卡片式或占满高度的方正式工作区。按 Ctrl+Alt+L 可在两者间切换。".into()
                    }),
                    vec![self.segmented(
                        "new-layout-style",
                        "工作区样式",
                        if self.ctx.new_layout_boxy {
                            "boxy"
                        } else {
                            "rounded"
                        },
                        &[("rounded", "圆角"), ("boxy", "方正")],
                        cx,
                        |_, value, cx| cx.emit(SettingsEvent::NewLayoutBoxy(value == "boxy")),
                    )],
                ),
            );
        }
        page.push(self.group(None, false, "布局", None, None, layout));
        page
    }

    /// AccentColorPicker: Default plus six presets and a custom color.
    fn accent_picker(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let value = self.prefs.accent_color.clone();
        let preset = match &value {
            None => Some(0),
            Some(hex) => ACCENTS
                .iter()
                .position(|(c, _)| Some(*c) == parse_hex(hex))
                .map(|ix| ix + 1),
        };
        let custom = preset
            .is_none()
            .then(|| value.as_deref().and_then(parse_hex))
            .flatten();
        let weak = cx.weak_entity();
        let dot = |selected: bool, color: gpui::Hsla| {
            div()
                .size(px(14.))
                .rounded_full()
                .bg(color)
                .when(selected, |d| d.border_2().border_color(content(0.8)))
        };
        let colors: Vec<(gpui::Hsla, &'static str, Option<String>)> =
            std::iter::once((content(1.), "默认", None))
                .chain(
                    ACCENTS
                        .iter()
                        .map(|&(c, label)| (rgb(c).into(), label, Some(format!("#{c:06x}")))),
                )
                .collect();
        div()
            .w(px(192.))
            .relative()
            .child(self.accent_anchor.probe())
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_1()
                    .px(px(2.))
                    .children(
                        colors
                            .into_iter()
                            .enumerate()
                            .map(|(ix, (color, label, hex))| {
                                div()
                                    .id(("accent-color", ix))
                                    .debug_selector(move || format!("accent-color-{ix}"))
                                    .role(Role::Button)
                                    .aria_label(label)
                                    .aria_selected(preset == Some(ix))
                                    .size(px(20.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_full()
                                    .cursor_pointer()
                                    .child(dot(preset == Some(ix), color))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.accent_custom_open = false;
                                        let hex = hex.clone();
                                        this.update(cx, |p| p.accent_color = hex);
                                    }))
                            }),
                    )
                    .child(
                        div()
                            .id("accent-custom")
                            .role(Role::Button)
                            .aria_label("自定义颜色")
                            .aria_expanded(self.accent_custom_open)
                            .size(px(20.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .cursor_pointer()
                            .child(
                                div()
                                    .size(px(14.))
                                    .rounded_full()
                                    .overflow_hidden()
                                    .when(custom.is_some() || self.accent_custom_open, |d| {
                                        d.border_2().border_color(content(0.8))
                                    })
                                    .map(|d| match custom {
                                        Some(c) => d.bg(rgb(c)),
                                        None => d.bg(linear_gradient(
                                            135.,
                                            linear_color_stop(rgb(0xff4d4d), 0.),
                                            linear_color_stop(rgb(0x4d6bff), 1.),
                                        )),
                                    }),
                            )
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.accent_custom_open = !this.accent_custom_open;
                                if this.accent_custom_open {
                                    let text = this
                                        .prefs
                                        .accent_color
                                        .clone()
                                        .unwrap_or_else(|| "#4da3f5".into());
                                    this.accent_custom.update(cx, |i, cx| {
                                        i.set_text(text, cx);
                                        i.select_range(0..i.content.len(), cx);
                                    });
                                    window.focus(&this.accent_custom.focus_handle(cx), cx);
                                }
                                cx.notify();
                            })),
                    ),
            )
            .when(self.accent_custom_open, |d| {
                d.child(
                    popover(
                        "accent-custom-popover",
                        Anchor::Slot(self.accent_anchor.clone()),
                    )
                    .side(Side::Bottom)
                    .align(Align::End)
                    .width(248.)
                    .padding(8.)
                    .on_dismiss(move |_, cx| {
                        let _ = weak.update(cx, |this, cx| {
                            this.accent_custom_open = false;
                            cx.notify();
                        });
                    })
                    .child(
                        div()
                            .h(px(30.))
                            .px_2()
                            .flex()
                            .items_center()
                            .gap_2()
                            .rounded_md()
                            .border_1()
                            .border_color(content(0.1))
                            .child(
                                div()
                                    .size(px(14.))
                                    .flex_shrink_0()
                                    .rounded_full()
                                    .bg(rgb(custom.unwrap_or(0x4da3f5))),
                            )
                            .child(div().flex_1().min_w_0().child(self.accent_custom.clone())),
                    ),
                )
            })
            .into_any_element()
    }

    /// ChatBackgroundCard: the global image behind every chat pane.
    fn chat_background_card(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.prefs.clone();
        let image = p
            .chat_background
            .clone()
            .filter(|path| std::path::Path::new(path).is_file());
        let empty = p.chat_background_empty;
        let session = p.chat_background_session;
        let preview = div()
            .p_4()
            .child(
                div()
                    .overflow_hidden()
                    .rounded_lg()
                    .border_1()
                    .border_color(content(0.1))
                    .map(|d| match &image {
                        Some(path) => d.child(
                            div()
                                .relative()
                                .h(px(144.))
                                .child(
                                    crate::image_memory::preview(std::path::PathBuf::from(path))
                                        .size_full()
                                        .object_fit(gpui::ObjectFit::Cover)
                                        .opacity(empty as f32 / 100.),
                                )
                                .child(
                                    div()
                                        .absolute()
                                        .bottom_2()
                                        .left_2()
                                        .text_size(px(11.))
                                        .text_color(content(0.4))
                                        .child(format!("空聊天预览，可见度 {empty}%")),
                                ),
                        ),
                        None => d.child(
                            div()
                                .id("choose-chat-background")
                                .role(Role::Button)
                                .aria_label("选择图片")
                                .h(px(144.))
                                .w_full()
                                .flex()
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .gap_2()
                                .text_color(content(0.4))
                                .cursor_pointer()
                                .hover(|s| s.bg(content(0.05)).text_color(content(0.7)))
                                .child(icon("image-add", 20.).text_color(content(0.4)))
                                .child(div().text_size(px(12.)).child("选择图片"))
                                .on_click(cx.listener(|_, _, _, cx| {
                                    cx.emit(SettingsEvent::ChooseBackground)
                                })),
                        ),
                    }),
            )
            .when(image.is_some(), |d| {
                d.child(
                    div()
                        .mt_3()
                        .flex()
                        .items_center()
                        .justify_end()
                        .gap_2()
                        .child(
                            secondary_button("change-chat-background", "更换", false, false)
                                .child("更换")
                                .on_click(cx.listener(|_, _, _, cx| {
                                    cx.emit(SettingsEvent::ChooseBackground)
                                })),
                        )
                        .child(
                            secondary_button("remove-chat-background", "移除", true, false)
                                .child("移除")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.update(cx, |p| p.chat_background = None)
                                })),
                        ),
                )
            })
            .into_any_element();
        let mut rows = vec![preview];
        if image.is_some() {
            rows.push(self.row(
                None,
                false,
                "背景效果",
                Some(effect_description(&p.chat_background_effect).into()),
                vec![self.segmented(
                    "background-effect",
                    "背景效果",
                    &p.chat_background_effect,
                    &EFFECTS,
                    cx,
                    |this, v, cx| this.update(cx, |p| p.chat_background_effect = v.into()),
                )],
            ));
            rows.push(self.row(
                None,
                false,
                "显示范围",
                Some("仅空会话，或每个对话。".into()),
                vec![self.segmented(
                    "background-scope",
                    "背景显示范围",
                    &p.chat_background_scope,
                    &[("empty", "仅空会话"), ("all", "所有会话")],
                    cx,
                    |this, v, cx| this.update(cx, |p| p.chat_background_scope = v.into()),
                )],
            ));
            rows.push(self.row(
                None,
                false,
                "空聊天可见度",
                Some("聊天还没有消息时的背景强度。".into()),
                vec![self.slider(SliderKind::BackgroundEmpty, format!("{empty}%"), false, cx)],
            ));
            rows.push(self.row(
                None,
                false,
                "会话可见度",
                Some("对话有消息后的背景强度。".into()),
                vec![self.slider(
                    SliderKind::BackgroundSession,
                    format!("{session}%"),
                    false,
                    cx,
                )],
            ));
        }
        self.group(
            Some("chat-background"),
            false,
            "聊天背景",
            Some("显示在聊天窗格背后的图片。它只保存在这台设备上。".into()),
            None,
            rows,
        )
    }
}
