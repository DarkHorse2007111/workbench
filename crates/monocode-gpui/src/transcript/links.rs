//! AgentMarkdown's file-link actions, with browser actions for web links.
use super::*;
use crate::popover::{Menu, MenuAction, MenuEvent, MenuItem, menu_popover};
use gpui::{AnyElement, Entity, Point, Subscription};
use monocode_core::files;
use std::path::Path;

#[derive(Default)]
pub(super) struct State {
    pub(super) open: Option<OpenMenu>,
    error: Option<String>,
}
pub(super) struct OpenMenu {
    position: Point<Pixels>,
    menu: Entity<Menu>,
    _events: Subscription,
}
enum Target {
    File {
        path: String,
        location: Option<(usize, usize)>,
        base: Option<String>,
    },
    Web(String),
}
impl Target {
    fn resolve(url: &str, base: Option<&str>) -> Option<Self> {
        let lower = url.to_ascii_lowercase();
        if lower.starts_with("https://")
            || lower.starts_with("http://")
            || lower.starts_with("mailto:")
        {
            return Some(Self::Web(url.into()));
        }
        if url.is_empty()
            || url.starts_with(['#', '?'])
            || (url.contains("://") && !lower.starts_with("file://"))
        {
            return None;
        }
        let (path, location) = crate::file_editor::file_location(url, base.unwrap_or(""));
        if !Path::new(&path).is_absolute() {
            return None;
        }
        Some(Self::File {
            path,
            location,
            base: base.map(str::to_owned),
        })
    }
    fn items(&self) -> Vec<MenuItem> {
        match self {
            Self::Web(_) => vec![
                MenuAction::new("open-web", crate::i18n::t("docs.open_link")).into(),
                MenuAction::new("copy-link", crate::i18n::t("docs.copy_link")).into(),
            ],
            Self::File { base, .. } => {
                let reveal = if cfg!(target_os = "macos") {
                    crate::i18n::t("docs.reveal.finder")
                } else if cfg!(target_os = "windows") {
                    crate::i18n::t("docs.reveal.explorer")
                } else {
                    crate::i18n::t("docs.reveal.folder")
                };
                let mut items = vec![
                    MenuAction::new("open-monocode", crate::i18n::t("docs.open_in_app")).into(),
                    MenuAction::new("open-default", crate::i18n::t("docs.open_default")).into(),
                    MenuAction::new("reveal", reveal).into(),
                    MenuItem::Separator,
                    MenuAction::new("copy-path", crate::i18n::t("docs.copy_path_menu")).into(),
                ];
                if base.is_some() {
                    items.push(
                        MenuAction::new(
                            "copy-relative-path",
                            crate::i18n::t("docs.copy_relative_path"),
                        )
                        .into(),
                    );
                }
                items
            }
        }
    }
}
impl TranscriptView {
    fn resolve_conversation_file_path(&self, raw: &str) -> Option<std::path::PathBuf> {
        let base = self.file_link_base.as_deref().unwrap_or("");
        if let Some(path) = crate::file_editor::resolve_existing_local_path(raw, base) {
            return Some(path);
        }
        if !markdown::is_local_file_target(raw) {
            return None;
        }
        let (candidate, _) = crate::file_editor::file_location(raw, base);
        let wanted = Path::new(&candidate).file_name()?;
        for message in self.messages.iter().rev() {
            for attachment in message.attachments.iter().rev() {
                if let Some(path) = attachment.path()
                    && path.file_name() == Some(wanted)
                    && let Some(existing) = crate::file_editor::resolve_existing_local_path(
                        &path.to_string_lossy(),
                        base,
                    )
                {
                    return Some(existing);
                }
            }
        }
        for row in self.rows.iter().rev() {
            let Body::Tool { call, .. } = &row.body else {
                continue;
            };
            let shown = call.presentation_in(self.file_link_base.as_deref());
            let candidates = shown.file_path.iter().chain(
                shown
                    .steps
                    .iter()
                    .filter_map(|step| step.file_path.as_ref()),
            );
            for path_str in candidates {
                if let Some(existing) =
                    crate::file_editor::resolve_existing_local_path(path_str, base)
                    && existing.file_name() == Some(wanted)
                {
                    return Some(existing);
                }
            }
        }
        None
    }

    pub(super) fn open_path_with_default_app(
        &mut self,
        request: &crate::file_editor::OpenPathWithDefaultApp,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(path) = self.resolve_conversation_file_path(&request.0) {
            crate::file_editor::open_resolved_path_with_default_app(path, cx);
            cx.stop_propagation();
            return;
        }
        let base = self.file_link_base.as_deref().unwrap_or("");
        let (resolved, _) = crate::file_editor::file_location(&request.0, base);
        if self.file_link_base.is_some() || Path::new(&resolved).is_absolute() {
            cx.stop_propagation();
        }
    }

    pub(super) fn open_link_menu(
        &mut self,
        request: &markdown::LinkMenu,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let target = match Target::resolve(&request.url, self.file_link_base.as_deref()) {
            Some(Target::File {
                mut path,
                location,
                base,
            }) => {
                if !Path::new(&path).exists()
                    && let Some(found) = self.resolve_conversation_file_path(&request.url)
                {
                    path = found.to_string_lossy().into_owned();
                }
                Target::File {
                    path,
                    location,
                    base,
                }
            }
            Some(web) => web,
            None => {
                let Some(found) = self.resolve_conversation_file_path(&request.url) else {
                    return;
                };
                Target::File {
                    path: found.to_string_lossy().into_owned(),
                    location: None,
                    base: self.file_link_base.clone(),
                }
            }
        };
        self.selection.hide_menu();
        self.links.error = None;
        self.links.open = None;
        // Replacing an open menu must restore to the transcript, rather than
        // retaining a focus handle owned by the menu that is being discarded.
        if let Some(focus) = &self.selection_focus {
            window.focus(focus, cx);
        }
        let label = if matches!(&target, Target::File { .. }) {
            crate::i18n::t("docs.file_link_actions")
        } else {
            crate::i18n::t("docs.link_actions")
        };
        let menu = cx.new(|cx| Menu::new(label, target.items(), window, cx));
        let events = cx.subscribe_in(
            &menu,
            window,
            move |this, _, event: &MenuEvent, window, cx| {
                this.links.open = None;
                if let MenuEvent::Picked(id, _) = event {
                    this.run_link_action(id, &target, window, cx);
                }
                cx.notify();
            },
        );
        self.links.open = Some(OpenMenu {
            position: request.position,
            menu,
            _events: events,
        });
        cx.stop_propagation();
        cx.notify();
    }
    fn run_link_action(
        &mut self,
        action: &str,
        target: &Target,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match (action, target) {
            ("open-web", Target::Web(url)) => markdown::open_web_url(url, cx),
            ("copy-link", Target::Web(url)) => {
                cx.write_to_clipboard(ClipboardItem::new_string(url.clone()))
            }
            ("open-monocode", Target::File { path, location, .. }) => {
                let target = location.map_or_else(
                    || path.clone(),
                    |(line, column)| format!("{path}:{line}:{column}"),
                );
                window.dispatch_action(Box::new(crate::file_editor::OpenPath(target)), cx);
            }
            ("copy-path", Target::File { path, .. }) => {
                cx.write_to_clipboard(ClipboardItem::new_string(path.clone()))
            }
            ("copy-relative-path", Target::File { path, base, .. }) => cx.write_to_clipboard(
                ClipboardItem::new_string(files::display_path(path, base.as_deref())),
            ),
            ("open-default" | "reveal", Target::File { path, .. }) => {
                let path = path.clone();
                let external = action == "open-default";
                let work = cx.background_executor().spawn(async move {
                    if external {
                        files::open_path_with_default_app(Path::new(&path))
                    } else {
                        files::reveal_path(Path::new(&path))
                    }
                });
                cx.spawn(async move |this, cx| {
                    if let Err(error) = work.await {
                        let _ = this.update(cx, |this, cx| {
                            let action = if external {
                                crate::i18n::t("error.action_open_default")
                            } else {
                                crate::i18n::t("error.action_file")
                            };
                            this.links.error = Some(crate::i18n::tf(
                                "error.link_action",
                                &[("action", action), ("error", &error.to_string())],
                            ));
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            _ => {}
        }
    }
    pub(super) fn link_overlays(&self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .absolute()
            .inset_0()
            .when_some(self.links.open.as_ref(), |d, open| {
                d.child(
                    menu_popover(&open.menu, Anchor::Point(open.position), cx)
                        .allow_outside_press(),
                )
            })
            .when_some(self.links.error.as_ref(), |d, error| {
                d.child(
                    div()
                        .id("transcript-link-error")
                        .role(Role::Alert)
                        .absolute()
                        .bottom(px(16.))
                        .right(px(16.))
                        .max_w(px(384.))
                        .flex()
                        .items_start()
                        .gap_3()
                        .px_3()
                        .py_2()
                        .rounded(px(12.))
                        .border_1()
                        .border_color(rgb(0xf87171))
                        .bg(rgb(0x252525))
                        .text_size(px(12.))
                        .text_color(rgb(0xfca5a5))
                        .child(error.clone())
                        .child(
                            div()
                                .id("dismiss-link-error")
                                .role(Role::Button)
                                .aria_label(crate::i18n::t("docs.dismiss_file_error"))
                                .flex_shrink_0()
                                .cursor_pointer()
                                .child(crate::i18n::t("common.dismiss"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.links.error = None;
                                    cx.notify();
                                })),
                        ),
                )
            })
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::TestAppContext;

    #[gpui::test]
    fn bare_pdf_chip_resolves_attached_icloud_file_in_conversation(cx: &mut TestAppContext) {
        let root = std::env::temp_dir().join(format!(
            "monocode-transcript-icloud-{} Mobile Documents",
            std::process::id()
        ));
        let docs = root.join("com~apple~CloudDocs");
        std::fs::create_dir_all(&docs).unwrap();
        let pdf = docs.join("要項_2027_留学生選抜.pdf");
        std::fs::write(&pdf, b"%PDF-1.4\n").unwrap();

        let manifest = serde_json::json!([{
            "name": "要項_2027_留学生選抜.pdf",
            "path": pdf.to_string_lossy(),
            "mimeType": "application/pdf",
        }])
        .to_string();

        let window = cx.update(|cx| {
            cx.open_window(Default::default(), |_, cx| {
                cx.new(|_| TranscriptView::new())
            })
            .unwrap()
        });
        window
            .update(cx, |view, _, cx| {
                view.file_link_base = Some("/unrelated/workspace".into());
                view.patch(
                    0,
                    vec![
                        Row {
                            role: "user".into(),
                            text: "请帮我看一下这份要项".into(),
                            first: true,
                            sent_at: None,
                        },
                        Row {
                            role: monocode_core::transcript::attachments::ROLE.into(),
                            text: manifest,
                            first: false,
                            sent_at: None,
                        },
                    ],
                    cx,
                );
                assert_eq!(
                    view.resolve_conversation_file_path("要項_2027_留学生選抜.pdf"),
                    Some(pdf.clone())
                );
                assert_eq!(
                    view.resolve_conversation_file_path(
                        "/unrelated/workspace/要項_2027_留学生選抜.pdf"
                    ),
                    Some(pdf.clone())
                );
                assert_eq!(view.resolve_conversation_file_path("不存在_2027.pdf"), None);
            })
            .unwrap();
        std::fs::remove_dir_all(root).unwrap();
    }
}
