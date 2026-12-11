//! Lightweight i18n runtime with English fallback and system locale detection.
pub(crate) mod usage;

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock, RwLock};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Locale {
    #[default]
    En,
    ZhCn,
}

const EN_JSON: &str = include_str!("../assets/i18n/en.json");
const ZH_CN_JSON: &str = include_str!("../assets/i18n/zh-CN.json");

struct Catalogs {
    en: HashMap<String, &'static str>,
    zh_cn: HashMap<String, &'static str>,
}

static CATALOGS: OnceLock<Catalogs> = OnceLock::new();
// Default to English before `init()` so existing unit tests stay deterministic on non-English hosts.
static CURRENT_LOCALE: RwLock<Locale> = RwLock::new(Locale::En);
static WARNED_KEYS: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();

fn parse_catalog(raw: &str, name: &str) -> HashMap<String, &'static str> {
    match serde_json::from_str::<HashMap<String, String>>(raw) {
        Ok(map) => map
            .into_iter()
            .map(|(k, v)| (k, Box::leak(v.into_boxed_str()) as &'static str))
            .collect(),
        Err(error) => {
            log::error!("Failed to parse i18n catalog {name}: {error}");
            HashMap::new()
        }
    }
}

fn catalogs() -> &'static Catalogs {
    CATALOGS.get_or_init(|| Catalogs {
        en: parse_catalog(EN_JSON, "en.json"),
        zh_cn: parse_catalog(ZH_CN_JSON, "zh-CN.json"),
    })
}

fn warn_once(cache_key: impl Into<String>, message: &str) {
    let set = WARNED_KEYS.get_or_init(|| Mutex::new(HashSet::new()));
    if let Ok(mut guard) = set.lock()
        && guard.insert(cache_key.into())
    {
        log::warn!("{message}");
    }
}

pub(crate) fn parse_locale_tag(tag: &str) -> Locale {
    let trimmed = tag.trim().to_ascii_lowercase();
    if trimmed == "zh" || trimmed.starts_with("zh-") || trimmed.starts_with("zh_") {
        Locale::ZhCn
    } else {
        Locale::En
    }
}

#[cfg(target_os = "macos")]
fn macos_preferred_language() -> Option<String> {
    use objc2::{class, msg_send, rc::Retained, runtime::AnyObject};
    use objc2_foundation::NSString;
    unsafe {
        let langs: Option<Retained<AnyObject>> = msg_send![class!(NSLocale), preferredLanguages];
        let langs = langs?;
        let first: Option<Retained<NSString>> = msg_send![&langs, firstObject];
        first.map(|s| s.to_string())
    }
}

pub(crate) fn detect_system_locale() -> Locale {
    for var in ["LC_ALL", "LC_MESSAGES"] {
        if let Ok(value) = std::env::var(var)
            && !value.trim().is_empty()
        {
            return parse_locale_tag(&value);
        }
    }
    #[cfg(target_os = "macos")]
    if let Some(lang) = macos_preferred_language()
        && !lang.trim().is_empty()
    {
        return parse_locale_tag(&lang);
    }
    if let Ok(value) = std::env::var("LANG")
        && !value.trim().is_empty()
    {
        return parse_locale_tag(&value);
    }
    Locale::En
}

pub(crate) fn resolve_preference(preference: &str) -> Locale {
    match preference.trim() {
        "" | "system" => detect_system_locale(),
        "zh" | "zh-CN" | "zh-cn" | "zh_CN" => Locale::ZhCn,
        "en" | "en-US" | "en-us" => Locale::En,
        other => parse_locale_tag(other),
    }
}

pub(crate) fn init(preference: &str) {
    let _ = catalogs();
    set_preference(preference);
}

pub(crate) fn set_preference(preference: &str) -> bool {
    let next = resolve_preference(preference);
    match CURRENT_LOCALE.write() {
        Ok(mut guard) => {
            let changed = *guard != next;
            *guard = next;
            changed
        }
        Err(poisoned) => {
            let mut guard = poisoned.into_inner();
            let changed = *guard != next;
            *guard = next;
            changed
        }
    }
}

pub(crate) fn locale() -> Locale {
    match CURRENT_LOCALE.read() {
        Ok(guard) => *guard,
        Err(poisoned) => *poisoned.into_inner(),
    }
}

fn lookup_in<'a>(cats: &'a Catalogs, loc: Locale, key: &'a str) -> &'a str {
    match loc {
        Locale::En => {
            if let Some(value) = cats.en.get(key) {
                return value;
            }
            warn_once(
                format!("en:{key}"),
                &format!("Missing i18n key in en.json: {key}"),
            );
            key
        }
        Locale::ZhCn => {
            if let Some(value) = cats.zh_cn.get(key) {
                return value;
            }
            warn_once(
                format!("zh-CN:{key}"),
                &format!("Missing i18n key in zh-CN.json, falling back to en: {key}"),
            );
            if let Some(value) = cats.en.get(key) {
                return value;
            }
            warn_once(
                format!("en:{key}"),
                &format!("Missing i18n key in en.json: {key}"),
            );
            key
        }
    }
}

pub(crate) fn t(key: &'static str) -> &'static str {
    lookup_in(catalogs(), locale(), key)
}

pub(crate) fn english(key: &'static str) -> &'static str {
    lookup_in(catalogs(), Locale::En, key)
}

pub(crate) fn access_label(mode: monocode_core::agent::AccessMode) -> &'static str {
    use monocode_core::agent::AccessMode;
    t(match mode {
        AccessMode::ReadOnly => "permissions.read_only",
        AccessMode::Supervised => "automations.access.supervised",
        AccessMode::AutoAcceptEdits => "automations.access.auto_accept_edits",
        AccessMode::Auto => "automations.access.auto",
        AccessMode::FullAccess => "automations.access.full_access",
    })
}

pub(crate) fn tf(key: &'static str, args: &[(&str, &str)]) -> String {
    let mut out = t(key).to_owned();
    for (name, value) in args {
        let placeholder = format!("{{{name}}}");
        out = out.replace(&placeholder, value);
    }
    out
}

/// Translates a fixed run-status or `monocode-core` error string at display
/// time. State keeps the English text because logic compares it ("Ready",
/// "Stopped") and the core crate has no catalog. Anything else, such as a
/// provider's or git's own message, passes through unchanged.
pub(crate) fn message_label(status: &str) -> &str {
    let key = match status {
        crate::runtime::EMPTY_TURN => "run.recovery_empty",
        crate::runtime::EARLY_EXIT => "run.recovery_exit",
        crate::runtime::PARTIAL_EXIT => "run.recovery_partial",
        "Ready" => "run.ready",
        "Stopped" => "run.stopped",
        "Connecting…" => "run.connecting",
        "Streaming…" => "run.streaming",
        "Working…" => "run.working",
        "Waiting for approval" => "run.waiting_approval",
        "Waiting for your answer" => "run.waiting_answer",
        "Preparing handoff…" => "run.preparing_handoff",
        "Creating worktree…" => "run.creating_worktree",
        "Worktree deleted" => "run.worktree_deleted",
        "Compacting context…" => "run.compacting",
        "Preparing edit…" => "run.preparing_edit",
        "Rewinding last turn…" => "run.rewinding",
        "Window closed" => "run.window_closed",
        "Native session store unavailable" => "run.store_unavailable",
        "Conversation was not loaded" => "run.not_loaded",
        "Select a branch or worktree to continue this conversation." => "run.select_worktree",
        "This provider account was removed. Choose another account to continue." => {
            "run.account_removed"
        }
        "This provider account is no longer signed in. Choose another account to continue." => {
            "run.account_signed_out"
        }
        "The provider is no longer waiting for this answer" => "run.not_waiting_answer",
        "The provider is no longer waiting for this approval" => "run.not_waiting_approval",
        "The provider disconnected before accepting this message" => "run.disconnected",
        "Wait for the current turn and queued messages before /visualize." => "run.wait_visualize",
        "Wait for the current turn and queued messages before compacting context." => {
            "run.wait_compact"
        }
        "Send a message before compacting this chat." => "run.send_before_compact",
        "Finish or cancel the current message edit to continue" => "run.finish_edit",
        "Editing the last message is not supported by this remote host." => "run.edit_unsupported",
        "Editing last message — send to replace its turn" => "run.editing_last",
        "Composer or conversation changed; edit cancelled" => "run.edit_cancelled",
        "Cancel message editing before running a local command" => "run.cancel_edit_command",
        "Conversation changed; cancel the edit before sending" => "run.cancel_edit_send",
        "Last turn rewound; the edited prompt was saved as a draft because the composer changed" => {
            "run.rewound_draft"
        }
        "No completion result was received before the turn ended." => "run.no_completion",
        "Not a git repository" => "error.not_git",
        "File too large" => "error.file_too_large",
        "Invalid commit" => "error.invalid_commit",
        "Unknown commit" => "error.unknown_commit",
        "git hash-object returned an invalid hash" => "error.bad_hash",
        "A file or folder name cannot start with a slash." => "error.name_slash",
        "A file or folder name must be provided." => "error.name_required",
        "Invalid path" => "error.invalid_path",
        "Cannot move a folder into itself." => "error.move_into_self",
        "Cannot paste a folder into itself." => "error.paste_into_self",
        "This isn’t available for projects on another machine yet." => "error.remote_unavailable",
        "Could not reveal in Finder." => "error.reveal_failed",
        "Could not open the containing folder." => "error.open_containing_failed",
        "Not a regular file" => "error.not_regular_file",
        "File is too large to preview (maximum 32 MB)." => "error.preview_limit_32",
        "File is too large to preview (maximum 10 MB)." => "error.preview_limit_10",
        "Text exceeds the editor size limit." => "error.editor_limit",
        "The file changed on disk. Reload it before saving your edits." => "error.changed_on_disk",
        "No commits yet" => "error.no_commits_yet",
        "No changes to summarize" => "error.no_changes_summarize",
        "No commits to include in a pull request" => "error.no_pr_commits",
        "GitHub repository lookup is local only" => "error.repo_local_only",
        "Pull request title cannot be empty" => "error.pr_title_empty",
        "gh returned no pull request URL" => "error.gh_no_pr_url",
        "Commit message cannot be empty" => "error.commit_empty",
        "GitHub did not return a repository" => "error.no_repo",
        "GitHub CLI (`gh`) is not installed." => "error.gh_missing",
        "gh returned no output" => "error.gh_no_output",
        "This mode is not available on remote projects." => "run.mode_remote",
        // monocode-core's ACP idle watchdog: "<Provider>: no output for 10 minutes …".
        _ if status.contains("no output for 10 minutes") => "run.recovery_idle",
        _ => return status,
    };
    t(key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn locale_files_have_identical_keys_and_non_empty_values() {
        let en: BTreeMap<String, String> = serde_json::from_str(EN_JSON).expect("valid en.json");
        let zh: BTreeMap<String, String> =
            serde_json::from_str(ZH_CN_JSON).expect("valid zh-CN.json");
        let en_keys: Vec<&String> = en.keys().collect();
        let zh_keys: Vec<&String> = zh.keys().collect();
        let missing_in_zh: Vec<_> = en.keys().filter(|k| !zh.contains_key(*k)).collect();
        let extra_in_zh: Vec<_> = zh.keys().filter(|k| !en.contains_key(*k)).collect();
        assert!(
            missing_in_zh.is_empty() && extra_in_zh.is_empty(),
            "key mismatch: missing in zh-CN={missing_in_zh:?}, extra in zh-CN={extra_in_zh:?} (en={}, zh={})",
            en_keys.len(),
            zh_keys.len()
        );
        for (k, v) in &en {
            assert!(!v.trim().is_empty(), "empty en.json value for {k}");
        }
        for (k, v) in &zh {
            assert!(!v.trim().is_empty(), "empty zh-CN.json value for {k}");
        }
        assert!(
            en.len() >= 200,
            "expected at least 200 i18n keys, found {}",
            en.len()
        );
    }

    #[test]
    fn parse_locale_tag_detects_chinese_and_english() {
        assert_eq!(parse_locale_tag("zh"), Locale::ZhCn);
        assert_eq!(parse_locale_tag("zh-CN"), Locale::ZhCn);
        assert_eq!(parse_locale_tag("zh_CN.UTF-8"), Locale::ZhCn);
        assert_eq!(parse_locale_tag("zh-Hans-CN"), Locale::ZhCn);
        assert_eq!(parse_locale_tag("en_US.UTF-8"), Locale::En);
        assert_eq!(parse_locale_tag("C"), Locale::En);
        assert_eq!(parse_locale_tag(""), Locale::En);
    }

    #[test]
    fn resolve_preference_handles_system_zh_en() {
        assert_eq!(resolve_preference("zh-CN"), Locale::ZhCn);
        assert_eq!(resolve_preference("en"), Locale::En);
        let _ = resolve_preference("system");
    }

    #[test]
    fn missing_key_falls_back_to_english_then_key() {
        let mock = Catalogs {
            en: HashMap::from([("only_en".to_owned(), "Only English")]),
            zh_cn: HashMap::new(),
        };
        assert_eq!(lookup_in(&mock, Locale::ZhCn, "only_en"), "Only English");
        assert_eq!(
            lookup_in(&mock, Locale::ZhCn, "__nonexistent_test_key__"),
            "__nonexistent_test_key__"
        );
    }

    #[test]
    fn tf_replaces_placeholders() {
        let raw = "Add {name} to {target}"
            .replace("{name}", "Sonnet")
            .replace("{target}", "favorites");
        assert_eq!(raw, "Add Sonnet to favorites");
        let fallback = tf("__missing_{x}__", &[("x", "val")]);
        assert_eq!(fallback, "__missing_val__");
    }

    #[test]
    fn detect_system_locale_does_not_panic() {
        let _ = detect_system_locale();
    }
}
