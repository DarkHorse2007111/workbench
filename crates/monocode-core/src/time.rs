//! Sidebar.tsx's relative session time, shared with native session chrome.
pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

pub fn weekday_label(day: chrono::Weekday) -> &'static str {
    ["周一", "周二", "周三", "周四", "周五", "周六", "周日"][day.num_days_from_monday() as usize]
}

pub fn relative(value: u64, now: u64) -> String {
    if value == 0 {
        return String::new();
    }
    let seconds = now.saturating_sub(value).saturating_add(500) / 1_000;
    if seconds < 60 {
        return "刚刚".into();
    }
    let minutes = seconds / 60;
    if minutes < 60 {
        return format!("{minutes}分钟");
    }
    let hours = minutes / 60;
    if hours < 24 {
        return if minutes.is_multiple_of(60) {
            format!("{hours}小时")
        } else {
            format!("{hours}小时{}分", minutes % 60)
        };
    }
    let days = hours / 24;
    if days < 7 {
        return format!("{days}天");
    }
    i64::try_from(value)
        .ok()
        .and_then(chrono::DateTime::from_timestamp_millis)
        .map(|date| date.format("%-m月%-d日").to_string())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_ages_match_the_sidebar_and_keep_unknown_times_blank() {
        let value = 1_700_000_000_000;
        assert_eq!(relative(0, value), "");
        assert_eq!(relative(value, value - 1_000), "刚刚");
        assert_eq!(relative(value, value + 59_499), "刚刚");
        assert_eq!(relative(value, value + 59_500), "1分钟");
        assert_eq!(relative(value, value + 900_000), "15分钟");
        assert_eq!(relative(value, value + 3_600_000), "1小时");
        assert_eq!(relative(value, value + 10_740_000), "2小时59分");
        assert_eq!(relative(value, value + 86_400_000), "1天");
        assert_eq!(relative(value, value + 604_800_000), "11月14日");
    }
}
