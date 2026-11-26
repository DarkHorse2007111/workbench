use crate::{
    settings::{SettingsEvent, SettingsView, widgets::secondary_button},
    theme::*,
};
use gpui::{AnyElement, Context, SharedString, div, prelude::*, px};
impl SettingsView {
    pub(super) fn inbox_page(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut page = vec![self.project_notification_settings(cx)];
        for (id, title, description, label, hint) in [
            (
                "github",
                "GitHub",
                "拉取请求、审查和问题，通过 GitHub CLI 读取。",
                "连接",
                "从 cli.github.com 安装 GitHub CLI，在终端中运行 gh auth login，然后重新检查。",
            ),
            (
                "gitlab",
                "GitLab",
                "来自 GitLab.com 或自托管实例的合并请求。",
                "连接",
                "连接 GitLab.com 或自托管的 GitLab 实例。请使用具有 API 访问权限的个人访问 token；token 保存在本地，断开连接时会删除。",
            ),
            (
                "azuredevops",
                "ADO",
                "来自你的 ADO 组织的拉取请求和 Boards 工作项。",
                "连接",
                "使用个人访问 token 连接你的 ADO 组织（评论需要 Boards + Repos 的读写权限）。token 保存在本地，断开连接时会删除。",
            ),
            (
                "jira",
                "Jira",
                "来自你所选项目的 Jira Cloud 问题。",
                "连接",
                "使用你的邮箱和 API token 连接 Jira Cloud 站点。",
            ),
            (
                "linear",
                "Linear",
                "你所选团队中分配给你的问题。",
                "API 密钥",
                "在 Linear → Settings → Security & Access 中创建个人 API 密钥。断开连接时会删除。",
            ),
        ] {
            let (connected, connection_label) = self
                .ctx
                .inbox_connections
                .get(id)
                .cloned()
                .unwrap_or_else(|| (false, "正在检查连接…".into()));
            let status = div()
                .text_size(px(12.))
                .text_color(content(if connected { 0.7 } else { 0.5 }))
                .child(connection_label)
                .into_any_element();
            let controls = if id == "github" {
                vec![
                    status,
                    secondary_button(
                        "github-installation-guide",
                        "安装指南",
                        false,
                        false,
                    )
                    .child("安装指南")
                    .on_click(|_, _, cx| cx.open_url("https://cli.github.com/"))
                    .into_any_element(),
                    secondary_button("github-check-again", "重新检查", false, false)
                        .child("重新检查")
                        .on_click(cx.listener(|_, _, _, cx| {
                            cx.emit(SettingsEvent::ManageInboxProvider("github".into()))
                        }))
                        .into_any_element(),
                ]
            } else {
                vec![
                    status,
                    secondary_button(
                        SharedString::from(format!("connect-{id}")),
                        if connected { "管理" } else { "连接" },
                        false,
                        false,
                    )
                    .child(if connected { "管理" } else { "连接" })
                    .on_click(cx.listener(move |_, _, _, cx| {
                        cx.emit(SettingsEvent::ManageInboxProvider(id.into()))
                    }))
                    .into_any_element(),
                ]
            };
            let row = self.row(None, false, label, Some(hint.into()), controls);
            page.push(
                self.group(
                    Some(id),
                    false,
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(icon(
                            match id {
                                "linear" => "inbox-linear",
                                "jira" => "inbox-jira",
                                "gitlab" => "inbox-gitlab",
                                "azuredevops" => "inbox-azuredevops",
                                _ => "inbox-github",
                            },
                            16.,
                        ))
                        .child(title),
                    Some(description.into()),
                    None,
                    vec![row],
                ),
            );
        }
        page
    }
}
