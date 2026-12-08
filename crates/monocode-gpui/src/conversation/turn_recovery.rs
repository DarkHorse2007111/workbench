use super::*;
use crate::i18n::{t, tf};
use std::time::{Duration, Instant};

const SILENCE: Duration = Duration::from_secs(120);

#[derive(Default)]
pub(super) struct Recovery {
    last_activity: Option<Instant>,
    pub(super) waiting: Option<u64>,
    warned: bool,
    pub(super) retry: Option<(String, Vec<std::path::PathBuf>)>,
    pub(super) restart: bool,
}

impl Recovery {
    fn activity(&mut self, now: Instant) {
        self.last_activity = Some(now);
        self.waiting = None;
    }

    fn poll(&mut self, now: Instant, occupied: bool) -> bool {
        if occupied {
            self.activity(now);
            return false;
        }
        let elapsed = self
            .last_activity
            .map_or(Duration::ZERO, |at| now.duration_since(at));
        if elapsed < SILENCE {
            return false;
        }
        self.waiting = Some(elapsed.as_secs() / 60);
        !std::mem::replace(&mut self.warned, true)
    }
}

pub(crate) struct TurnRecoveryNotice(pub String);
impl EventEmitter<TurnRecoveryNotice> for Conversation {}

pub(super) fn auth_error(error: &str) -> bool {
    let status = error.to_ascii_lowercase();
    [
        "not signed in",
        "not authenticated",
        "authentication required",
        "please log in",
        "please login",
        "login required",
        "token expired",
        "expired token",
        "token has expired",
        "invalid token",
        "unauthorized",
        "http 401",
    ]
    .iter()
    .any(|phrase| status.contains(phrase))
}

pub(crate) fn failure_message(error: &str, provider: Kind) -> String {
    if auth_error(error) {
        tf("run.recovery_auth", &[("provider", provider.label())])
    } else {
        crate::i18n::message_label(error).into()
    }
}

fn wait_message(minutes: u64) -> String {
    tf("run.recovery_wait", &[("minutes", &minutes.to_string())])
}

impl Conversation {
    pub(super) fn start_turn_recovery(&mut self, prompt: &str, cx: &mut Context<Self>) {
        self.turn_recovery = Recovery::default();
        self.turn_recovery.activity(Instant::now());
        self.turn_recovery.retry = Some((prompt.to_owned(), self.settings.attachments.clone()));
        let generation = self.submission_generation;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(5)).await;
                let active = this.update(cx, |this, cx| {
                    if this.submission_generation != generation || !this.busy || this.stopping {
                        return false;
                    }
                    let before = this.turn_recovery.waiting;
                    let occupied = this.needs_approval()
                        || !this.background.tasks.is_empty()
                        || this.transcript.read(cx).live_tool_running();
                    if this.turn_recovery.poll(Instant::now(), occupied)
                        && let Some(minutes) = this.turn_recovery.waiting
                    {
                        cx.emit(TurnRecoveryNotice(wait_message(minutes)));
                    }
                    if before != this.turn_recovery.waiting {
                        cx.notify();
                    }
                    true
                });
                if !matches!(active, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
    }

    pub(super) fn record_turn_activity(&mut self) {
        self.turn_recovery.activity(Instant::now());
    }

    pub(super) fn turn_recovery_notice(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let waiting = self.busy && self.turn_recovery.waiting.is_some();
        let interrupted = !self.busy && !self.stopping && crate::runtime::interrupted(&self.status);
        if !waiting
            && (!interrupted
                || (self.settings.mono.is_some() && self.status != crate::runtime::PARTIAL_EXIT))
        {
            return None;
        }
        let text = if waiting {
            wait_message(self.turn_recovery.waiting.unwrap_or_default())
        } else {
            failure_message(&self.status, Kind::from_id(&self.summary.provider))
        };
        let retry = self.turn_recovery.retry.is_some()
            && (!waiting || !self.transcript.read(cx).live_turn_has_output());
        Some(
            div()
                .mx_2()
                .mb_2()
                .p_3()
                .rounded_lg()
                .bg(content(0.08))
                .text_size(px(13.))
                .child(text)
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .when(waiting, |d| {
                            d.child(
                                crate::settings::widgets::secondary_button(
                                    "recovery-stop",
                                    t("run.recovery_stop"),
                                    true,
                                    false,
                                )
                                .child(t("run.recovery_stop"))
                                .on_click(cx.listener(|this, _, _, cx| this.stop(cx))),
                            )
                        })
                        .when(retry, |d| {
                            d.child(
                                crate::settings::widgets::secondary_button(
                                    "recovery-retry",
                                    t("run.recovery_retry"),
                                    true,
                                    false,
                                )
                                .child(t("run.recovery_retry"))
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        if this.busy {
                                            if this.turn_recovery.waiting.is_some()
                                                && !this.transcript.read(cx).live_turn_has_output()
                                            {
                                                this.turn_recovery.restart = true;
                                                this.stop(cx);
                                            }
                                        } else if !this.stopping
                                            && crate::runtime::interrupted(&this.status)
                                        {
                                            this.restart_recovered_turn(cx);
                                        }
                                    },
                                )),
                            )
                        }),
                )
                .into_any_element(),
        )
    }

    pub(super) fn restart_recovered_turn(&mut self, cx: &mut Context<Self>) {
        if let Some((prompt, attachments)) = self.turn_recovery.retry.take() {
            self.settings.attachments = attachments;
            self.launch_prompt(prompt, cx);
        }
    }

    pub(crate) fn recovery_failure_notice(&self) -> Option<String> {
        (crate::runtime::interrupted(&self.status) || auth_error(&self.status))
            .then(|| failure_message(&self.status, Kind::from_id(&self.summary.provider)))
    }

    pub(crate) fn mono_restart_requested(&self) -> bool {
        self.turn_recovery.restart
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn running_tools_reset_silence_and_notice_is_once_per_turn() {
        let start = Instant::now();
        let mut recovery = Recovery::default();
        recovery.activity(start);
        assert!(!recovery.poll(start + SILENCE, true));
        assert!(recovery.waiting.is_none());
        assert!(!recovery.poll(start + SILENCE * 2 - Duration::from_secs(1), false));
        assert!(recovery.poll(start + SILENCE * 2, false));
        assert!(!recovery.poll(start + SILENCE * 3, false));
        assert_eq!(recovery.waiting, Some(4));
        recovery.activity(start + SILENCE * 3);
        assert_eq!(recovery.waiting, None);
        assert!(!recovery.poll(start + SILENCE * 4, false));
    }
}
