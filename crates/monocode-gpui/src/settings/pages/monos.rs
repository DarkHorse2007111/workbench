use crate::settings::SettingsView;
use crate::{
    settings::{SettingsEvent, management::Target, widgets::icon_action},
    theme::*,
};
use gpui::{AnyElement, Context, SharedString, div, prelude::*, px};
impl SettingsView {
    pub(super) fn monos_page(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let p = self.prefs.clone();
        let mut rows=vec![
            self.row(Some("monos-enabled"),true,"显示 Mono",Some("项目栏上属于你自己的智能体。每个 Mono 负责你交给它的项目，记住重要的事情，并养成自己主动执行的习惯。关闭此项可隐藏它们。".into()),vec![self.toggle("monos-enabled","显示 Mono",p.monos,false,cx,|this,on,cx|this.update(cx,|p|p.monos=on))]),
            self.row(Some("rail-monos-pinned"),false,"将 Mono 固定到图标栏",Some("项目栏折叠为图标时，把每个 Mono 显示在项目栏顶部的分隔线上方，而不是放在项目选择器里。".into()),vec![self.toggle("rail-monos-pinned","将 Mono 固定到图标栏",p.rail_monos_pinned,!p.monos,cx,|this,on,cx|this.update(cx,|p|p.rail_monos_pinned=on))])];
        if cfg!(target_os = "macos") {
            rows.push(self.row(Some("mono-menu-bar-icon"),false,"菜单栏图标",Some("从 macOS 菜单栏与 Mono 聊天或打开快捷输入框。关闭此项可隐藏该图标。".into()),vec![self.toggle("mono-menu-bar-icon","菜单栏图标",p.mono_menu_bar_icon,false,cx,|this,on,cx|this.update(cx,|p|p.mono_menu_bar_icon=on))]));
        }
        let mut roster = Vec::new();
        for (ix, mono) in self.ctx.monos.clone().into_iter().enumerate() {
            let show_id = mono.id.clone();
            let show = mono.show;
            let folders = mono.folders;
            let description = match mono.projects.split_last() {
                None => "还没有项目".to_owned(),
                Some((last, [])) => format!("负责 {last}"),
                Some((last, others)) => format!("负责 {} 和 {last}", others.join("、")),
            };
            let label = div()
                .min_w_0()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .debug_selector(|| "settings-mono-mascot".into())
                        .size(px(16.))
                        .flex_shrink_0()
                        .child(crate::monos::avatar::avatar(
                            &mono.mascot,
                            mono.color,
                            "idle",
                            16.,
                            true,
                        )),
                )
                .child(
                    div()
                        .debug_selector(|| "settings-mono-name".into())
                        .min_w_0()
                        .truncate()
                        .child(mono.name.clone()),
                );
            let reset = mono.clone();
            let controls = vec![
                div()
                    .text_size(px(12.))
                    .line_height(px(20.))
                    .text_color(content(0.5))
                    .child("在侧边栏显示 Mono 发起的会话")
                    .into_any_element(),
                div()
                    .debug_selector(|| "settings-mono-sidebar-switch".into())
                    .flex_shrink_0()
                    .child(self.toggle(
                        "mono-sidebar-show",
                        format!("在侧边栏显示 {} 发起的会话", mono.name),
                        show,
                        false,
                        cx,
                        move |_, on, cx| {
                            cx.emit(SettingsEvent::MonoSidebar(show_id.clone(), on, folders))
                        },
                    ))
                    .into_any_element(),
                icon_action(
                    "reset-mono",
                    format!("将 {} 重置为默认状态", mono.name),
                    "rotate-ccw",
                    28.,
                    14.,
                    0.4,
                    false,
                )
                .debug_selector(|| "settings-mono-reset".into())
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_management(Target::ResetMono(reset.clone()), window, cx)
                }))
                .into_any_element(),
            ];
            roster.push(
                div()
                    .id(SharedString::from(format!("settings-mono-{}", mono.id)))
                    .child(self.row(None, ix == 0, label, Some(description.into()), controls))
                    .into_any_element(),
            );
        }
        if roster.is_empty() {
            roster.push(super::super::widgets::note("还没有 Mono。"));
        }
        vec![self.group(None,true,"Mono",None,None,rows),self.group(Some("mono-list"),false,"你的 Mono",Some("显示或隐藏每个 Mono 发起的会话。隐藏的会话仍可在该 Mono 的聊天中找到。".into()),None,roster)]
    }
}
