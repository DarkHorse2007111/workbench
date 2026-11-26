//! Port of src/features/settings/model/settings.ts: the pages, their rail
//! groups and the index Settings search jumps through.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Section {
    #[default]
    General,
    Connections,
    Appearance,
    Keybindings,
    Chat,
    Providers,
    Mcp,
    Skills,
    Monos,
    Inbox,
    Archive,
    Worktrees,
}

pub(crate) const GROUPS: [(&str, &[Section]); 3] = [
    (
        "应用",
        &[
            Section::General,
            Section::Connections,
            Section::Appearance,
            Section::Keybindings,
        ],
    ),
    (
        "智能体",
        &[
            Section::Chat,
            Section::Providers,
            Section::Mcp,
            Section::Skills,
            Section::Monos,
        ],
    ),
    (
        "工作区",
        &[Section::Inbox, Section::Archive, Section::Worktrees],
    ),
];

impl Section {
    pub(crate) const ALL: [Section; 12] = [
        Section::General,
        Section::Connections,
        Section::Appearance,
        Section::Keybindings,
        Section::Chat,
        Section::Providers,
        Section::Mcp,
        Section::Skills,
        Section::Monos,
        Section::Inbox,
        Section::Archive,
        Section::Worktrees,
    ];
    pub(crate) fn id(self) -> &'static str {
        match self {
            Section::General => "general",
            Section::Connections => "connections",
            Section::Appearance => "appearance",
            Section::Keybindings => "keybindings",
            Section::Chat => "chat",
            Section::Providers => "providers",
            Section::Mcp => "mcp",
            Section::Skills => "skills",
            Section::Monos => "monos",
            Section::Inbox => "inbox",
            Section::Archive => "archive",
            Section::Worktrees => "worktrees",
        }
    }
    pub(crate) fn label(self) -> &'static str {
        match self {
            Section::General => "通用",
            Section::Connections => "连接",
            Section::Appearance => "外观",
            Section::Keybindings => "快捷键",
            Section::Chat => "聊天",
            Section::Providers => "服务商",
            Section::Mcp => "MCP",
            Section::Skills => "技能",
            Section::Monos => "Mono",
            Section::Inbox => "收件箱",
            Section::Archive => "归档",
            Section::Worktrees => "工作树",
        }
    }
    pub(crate) fn description(self) -> &'static str {
        match self {
            Section::General => {
                "当前运行的版本、MonoCode 如何提醒你，以及显示哪些面板。"
            }
            Section::Connections => "连接你的机器，通过 SSH 远程运行智能体。",
            Section::Appearance => {
                "主题、色调、半透明、工作区布局和对话背景。"
            }
            Section::Keybindings => {
                "工作区支持的全部快捷键，包括应用菜单里的和按键直接触发的。"
            }
            Section::Chat => {
                "对话记录如何显示、输入框如何处理后续消息、文件如何保存，以及差异如何打开。"
            }
            Section::Providers => {
                "服务商账号、MonoCode 可以驱动的智能体 CLI，以及新会话默认使用的模型。"
            }
            Section::Mcp => "查找各服务商的 MCP 服务器并管理它们的连接。",
            Section::Skills => {
                "发现并管理项目、个人和智能体程序文件夹中的文件技能。"
            }
            Section::Monos => "标签页旁边的常驻智能体，以及哪些项目有它。",
            Section::Inbox => {
                "管理每个项目的收件箱服务和通知偏好。"
            }
            Section::Archive => "你已归档的项目和对话。",
            Section::Worktrees => "管理每个项目的附加工作树。",
        }
    }
    fn keywords(self) -> &'static str {
        match self {
            Section::General => "general version update sounds notifications notes rail build panels 通用 版本 更新 提示音 声音 通知 笔记 项目栏 面板",
            Section::Connections => "connections ssh remote host machine server environment always on 连接 远程 主机 机器 服务器 环境 手机 移动端",
            Section::Appearance => {
                "appearance theme dark light color accent glass blur zoom scale wallpaper rail sidebar tint translucency layout background 外观 主题 深色 浅色 颜色 强调色 玻璃 模糊 缩放 壁纸 项目栏 侧边栏 色调 半透明 布局 背景"
            }
            Section::Keybindings => "keybindings shortcut hotkey keyboard binding 快捷键 热键 键盘 按键绑定",
            Section::Chat => {
                "chat transcript composer prompt message diff review layout format save editor follow-up 聊天 对话记录 输入框 提示词 消息 差异 审查 布局 格式化 保存 编辑器 后续消息"
            }
            Section::Providers => {
                "providers account sign in login model harness claude codex gemini cli default hooks 服务商 账号 登录 模型 智能体程序 默认 钩子"
            }
            Section::Mcp => {
                "mcp tools servers connections oauth authenticate login claude codex cursor opencode 工具 服务器 连接 认证 登录"
            }
            Section::Skills => "skills skill instructions prompt 技能 指令 提示词",
            Section::Monos => "monos mono resident agent mascot claim project title bar 常驻 智能体 吉祥物 认领 项目 标题栏",
            Section::Inbox => {
                "inbox github gitlab linear jira atlassian azure devops connect token integration notification 收件箱 连接 令牌 集成 通知"
            }
            Section::Archive => "archive archived restore delete hidden 归档 已归档 恢复 删除 隐藏",
            Section::Worktrees => "worktrees git branch worktree working copy project create delete 工作树 分支 工作副本 项目 创建 删除",
        }
    }
    /// SettingsRail.tsx's SECTION_ICONS.
    pub(crate) fn icon(self) -> &'static str {
        match self {
            Section::General => "sliders",
            Section::Connections => "internet",
            Section::Appearance => "palette",
            Section::Keybindings => "keyboard",
            Section::Chat => "message-square",
            Section::Providers => "bot",
            Section::Mcp => "globe",
            Section::Skills => "sparkles",
            Section::Monos => "ghost",
            Section::Inbox => "inbox-hi",
            Section::Archive => "archive",
            Section::Worktrees => "folder-tree",
        }
    }
}

/// SETTINGS_INDEX: (id, section, label, keywords).
pub(crate) const INDEX: &[(&str, Section, &str, &str)] = &[
    (
        "remote-machines",
        Section::Connections,
        "你的机器",
        "ssh remote connect host server environment your machines 机器 远程 连接 主机 服务器 环境",
    ),
    (
        "mobile-access",
        Section::Connections,
        "你的手机",
        "phone iphone android mobile app pair qr code device revoke remove testflight your phones 手机 移动端 配对 二维码 设备 撤销 移除",
    ),
    (
        "mobile-remote",
        Section::Connections,
        "外出时连接",
        "router port upnp nat remote address public hostname vpn wifi connect away from home 外出 路由器 端口 远程地址 公网 主机名",
    ),
    (
        "mcp-servers",
        Section::Mcp,
        "MCP 服务器",
        "claude tools connections oauth authenticate login add remove mcp servers 服务器 工具 连接 认证 登录 添加 移除",
    ),
    (
        "monos-enabled",
        Section::Monos,
        "显示 Mono",
        "mono agent rail hide show monos 显示 隐藏 智能体 项目栏",
    ),
    (
        "rail-monos-pinned",
        Section::Monos,
        "将 Mono 固定到图标栏",
        "mono rail compact collapsed icons top divider project picker pin monos to the icon rail 固定 图标栏 紧凑 折叠 图标 顶部 分隔线 项目选择器",
    ),
    (
        "mono-list",
        Section::Monos,
        "你的 Mono",
        "mono reset soul name projects sessions sidebar visibility hidden show your monos 重置 灵魂 名字 项目 会话 侧边栏 可见性 隐藏 显示",
    ),
    (
        "project-worktrees",
        Section::Worktrees,
        "项目工作树",
        "git branch working copy create delete manage project worktrees 工作树 分支 工作副本 创建 删除 管理",
    ),
    (
        "update",
        Section::General,
        "版本",
        "update upgrade release what's new build changelog version 版本 更新 升级 发布 新功能 更新日志",
    ),
    (
        "sounds",
        Section::General,
        "提示音",
        "audio cue chime mute volume sounds 提示音 声音 音效 静音 音量",
    ),
    (
        "notifications",
        Section::General,
        "通知",
        "notify alert toast permission reminder background notifications 通知 提醒 权限 后台",
    ),
    (
        "notes",
        Section::General,
        "笔记",
        "notebook markdown rail scratchpad notes 笔记 笔记本 项目栏 草稿",
    ),
    (
        "quick-composer",
        Section::General,
        "快捷输入框",
        "spotlight global shortcut hotkey floating prompt anywhere quick composer 快捷输入框 全局 快捷键 热键 悬浮 提示词",
    ),
    (
        "working-agents",
        Section::General,
        "工作中的智能体",
        "live running sessions rail card working agents 工作中 智能体 运行中 会话 项目栏 卡片",
    ),
    (
        "action-opens-terminal",
        Section::General,
        "运行操作时显示终端",
        "actions commands run script dock background show terminal for actions 操作 命令 运行 脚本 终端 面板 后台",
    ),
    (
        "terminal-placement",
        Section::General,
        "终端",
        "terminal placement dock bottom side right panel title bar tab shell focused layout 终端 位置 面板 底部 侧边 右侧 标题栏 标签页 布局",
    ),
    (
        "file-tabs",
        Section::General,
        "文件标签页",
        "editor open top workspace normal session pane beside chat file tabs 文件 标签页 编辑器 打开 顶部 工作区 会话 窗格 聊天",
    ),
    (
        "file-word-wrap",
        Section::General,
        "自动换行",
        "files editor long lines horizontal scroll wrapping word wrap 自动换行 换行 文件 编辑器 长行 横向滚动",
    ),
    (
        "tab-animations",
        Section::General,
        "标签页动画",
        "motion open close resize transition tab animations 标签页 动画 动效 打开 关闭 过渡",
    ),
    (
        "theme",
        Section::Appearance,
        "主题",
        "dark light system appearance mode theme 主题 深色 浅色 跟随系统 外观 模式",
    ),
    (
        "wayland-window-decorations",
        Section::Appearance,
        "Wayland 窗口装饰",
        "wayland linux compositor title bar titlebar border decorations minimize maximize close window decorations 窗口装饰 标题栏 边框 最小化 最大化 关闭",
    ),
    (
        "workspace-theme",
        Section::Appearance,
        "工作区主题",
        "workspace theme color colour text accent syntax scheme preset harbor moss ember orchid 工作区 主题 颜色 文字 强调色 语法 配色 预设",
    ),
    (
        "accent-color",
        Section::Appearance,
        "强调色",
        "highlight bubble send button tint accent color 强调色 高亮 气泡 发送按钮 色调",
    ),
    (
        "diff-colors",
        Section::Appearance,
        "差异颜色",
        "colorblind color blind accessibility added removed red green blue orange high contrast changes diff colors 差异 颜色 色盲 无障碍 新增 删除 红 绿 蓝 橙 高对比度 更改",
    ),
    ("hue", Section::Appearance, "色相", "tint color chrome hue 色相 色调 颜色"),
    (
        "saturation",
        Section::Appearance,
        "饱和度",
        "tint color neutral grey gray saturation 饱和度 色调 颜色 中性 灰",
    ),
    (
        "dark-lightness",
        Section::Appearance,
        "深色模式亮度",
        "black brightness contrast background dark-mode lightness dark mode 深色模式 亮度 黑色 对比度 背景",
    ),
    (
        "sidebar-opacity",
        Section::Appearance,
        "侧边栏不透明度",
        "glass translucent transparency vibrancy sidebar opacity 侧边栏 不透明度 玻璃 半透明 透明",
    ),
    (
        "main-pane-glass",
        Section::Appearance,
        "主窗格玻璃效果",
        "translucent transparency body window main pane glass 主窗格 玻璃 半透明 透明 窗口",
    ),
    (
        "inset-layout",
        Section::Appearance,
        "布局",
        "classic focused new preview sidebar navigation tabs inset workspace card rounded floating linear frame layout 布局 经典 专注 侧边栏 导航 标签页 内嵌 工作区 卡片 圆角 悬浮",
    ),
    (
        "interface-scale",
        Section::Appearance,
        "界面缩放",
        "zoom font size bigger smaller ui interface scale 界面 缩放 字号 字体大小 放大 缩小",
    ),
    (
        "collapsed-project-rail",
        Section::Appearance,
        "折叠的项目栏",
        "sidebar compact icons hidden navigation layout collapsed project rail 折叠 项目栏 侧边栏 紧凑 图标 隐藏 导航 布局",
    ),
    (
        "show-excluded-files",
        Section::Appearance,
        "显示被排除的文件",
        "explorer gitignore ignored hidden files tree show excluded files 排除 忽略 隐藏 文件 文件浏览器 文件树",
    ),
    (
        "chat-background",
        Section::Appearance,
        "聊天背景",
        "wallpaper image picture opacity backdrop chat background 聊天 背景 壁纸 图片 不透明度",
    ),
    (
        "transcript-layout",
        Section::Chat,
        "对话记录布局",
        "full width chat bubble message transcript layout 对话记录 布局 全宽 聊天 气泡 消息",
    ),
    (
        "anchor-prompts",
        Section::Chat,
        "将提示词固定在顶部",
        "scroll position sticky message anchor prompts to top 提示词 固定 顶部 滚动 位置 消息",
    ),
    (
        "paced-reveal",
        Section::Chat,
        "平滑显示文字",
        "streaming pacing immediate latency performance animation smooth text reveal 平滑 文字 流式 节奏 即时 延迟 性能 动画",
    ),
    (
        "collapse-tool-groups",
        Section::Chat,
        "折叠工具组",
        "tool calls commands steps expand closed mobile compact activity collapse tool groups 折叠 工具组 工具调用 命令 步骤 展开 紧凑 活动",
    ),
    (
        "fold-finished-work",
        Section::Chat,
        "收起已完成的工作",
        "worked for collapse tool calls reply inline expanded history turns fold finished work 收起 折叠 已完成 工具调用 回复 展开 历史 轮次",
    ),
    (
        "follow-up",
        Section::Chat,
        "后续消息行为",
        "queue steer interrupt send while running follow-up behavior 后续消息 队列 排队 插话引导 打断 运行中发送",
    ),
    (
        "model-controls",
        Section::Chat,
        "模型控件",
        "effort thinking reasoning fast service tier model picker composer model controls 模型 控件 强度 思考 推理 快速 服务层级 模型选择器 输入框",
    ),
    (
        "composer-autocorrect",
        Section::Chat,
        "自动纠正",
        "spelling spell check autocorrect typo macos composer 自动纠正 拼写 拼写检查 错别字 输入框",
    ),
    (
        "composer-mascot",
        Section::Chat,
        "输入框吉祥物",
        "runner animation coin fun composer mascot 输入框 吉祥物 小人 动画 金币 趣味",
    ),
    (
        "format-on-save",
        Section::Chat,
        "保存时格式化",
        "prettier quotes editor save format format on save 保存 格式化 编辑器 引号",
    ),
    (
        "diff-view",
        Section::Chat,
        "差异视图",
        "unified editor review changes working tree diff view 差异 视图 统一 编辑器 审查 更改 工作树",
    ),
    (
        "empty-session",
        Section::Chat,
        "空会话",
        "ink dither trails ripple games pacman snake arcade fun empty session 空会话 墨迹 抖动 轨迹 涟漪 游戏 吃豆人 贪吃蛇 街机 趣味",
    ),
    (
        "agent-clis",
        Section::Providers,
        "智能体 CLI",
        "codex opencode cursor grok pi omp fx hermes antigravity devin binary path agent clis 智能体 命令行 可执行文件 路径",
    ),
    (
        "background-model",
        Section::Providers,
        "后台模型",
        "title generation commit message branch worktree name pull request haiku fast small background model 后台 模型 标题生成 提交信息 分支 工作树 名称 拉取请求 快速 小模型",
    ),
    (
        "provider-accounts",
        Section::Providers,
        "服务商账号",
        "account sign in login rename remove delete credentials profile usage limit quota exhausted provider accounts 服务商 账号 登录 重命名 移除 删除 凭据 用量 限额 配额 用尽",
    ),
    (
        "show-remaining-usage",
        Section::Providers,
        "显示剩余用量",
        "usage limit meter bar left used quota percent show remaining usage 显示 剩余 用量 限额 进度条 已用 配额 百分比",
    ),
    (
        "mask-emails",
        Section::Providers,
        "隐藏账号邮箱",
        "email privacy blur hide screenshot account mask account emails 隐藏 遮挡 邮箱 隐私 模糊 截图 账号",
    ),
    (
        "claude-hooks",
        Section::Providers,
        "Claude Code 钩子",
        "pretooluse settings.json block command notification claude code hooks 钩子 拦截 命令 通知",
    ),
    (
        "claude-entrypoint",
        Section::Providers,
        "向 Claude 表明 Monocode 身份",
        "entrypoint sdk-cli label usage limit 5-hour window rate experimental identify as monocode to claude 身份 标识 入口 用量 限额 5 小时窗口 速率 实验性",
    ),
    (
        "idle-agents",
        Section::Providers,
        "让空闲智能体保持就绪",
        "memory ram cpu performance process warm park background keep idle agents ready 空闲 智能体 就绪 内存 性能 进程 后台",
    ),
    (
        "project-notifications",
        Section::Inbox,
        "项目通知",
        "mute resume sounds banners reminders categories project notifications 项目 通知 静音 恢复 提示音 横幅 提醒 类别",
    ),
    (
        "github",
        Section::Inbox,
        "GitHub",
        "gh cli connect pull request sign in 连接 拉取请求 登录",
    ),
    (
        "gitlab",
        Section::Inbox,
        "GitLab",
        "token self-managed merge request connect 令牌 自托管 合并请求 连接",
    ),
    (
        "azuredevops",
        Section::Inbox,
        "ADO",
        "azure devops boards repos pull request pat organization connect ado 组织 拉取请求 连接",
    ),
    (
        "jira",
        Section::Inbox,
        "Jira",
        "atlassian cloud site email api token issues projects connect 站点 邮箱 令牌 问题 项目 连接",
    ),
    (
        "linear",
        Section::Inbox,
        "Linear",
        "api key issues teams connect 密钥 问题 团队 连接",
    ),
    (
        "show-archived",
        Section::Archive,
        "在侧边栏显示已归档项",
        "hidden conversations list show archived in the sidebar 显示 已归档 归档 侧边栏 隐藏 对话 列表",
    ),
];

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SearchResult {
    pub section: Section,
    pub setting: Option<&'static str>,
    pub label: &'static str,
}

fn score(needle: &str, label: &str, keywords: &str) -> Option<f32> {
    let lower = label.to_lowercase();
    if lower.starts_with(needle) {
        Some(0.)
    } else if lower.contains(needle) {
        Some(1.)
    } else if keywords.to_lowercase().contains(needle) {
        Some(2.)
    } else {
        None
    }
}

/// searchSettings: individual settings first, then whole sections.
pub(crate) fn search(query: &str, compositor: &str) -> Vec<SearchResult> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return Vec::new();
    }
    let mut scored: Vec<(f32, SearchResult)> = Vec::new();
    for &(id, section, label, keywords) in INDEX {
        if id == "wayland-window-decorations" && compositor != "Wayland" {
            continue;
        }
        if let Some(s) = score(&needle, label, keywords) {
            scored.push((
                s,
                SearchResult {
                    section,
                    setting: Some(id),
                    label,
                },
            ));
        }
    }
    for section in Section::ALL {
        let keywords = format!("{} {}", section.description(), section.keywords());
        if let Some(s) = score(&needle, section.label(), &keywords) {
            scored.push((
                s + 0.5,
                SearchResult {
                    section,
                    setting: None,
                    label: section.label(),
                },
            ));
        }
    }
    scored.sort_by(|a, b| {
        a.0.total_cmp(&b.0)
            .then_with(|| a.1.label.to_lowercase().cmp(&b.1.label.to_lowercase()))
    });
    scored.into_iter().take(8).map(|(_, r)| r).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wayland_decorations_are_searchable_only_on_wayland() {
        for query in ["Wayland", "window decorations", "compositor", "title bar"] {
            let results = search(query, "Wayland");
            let result = results
                .iter()
                .find(|r| r.setting == Some("wayland-window-decorations"))
                .unwrap();
            assert_eq!(result.section, Section::Appearance);
            for compositor in ["X11", "Headless", ""] {
                assert!(
                    search(query, compositor)
                        .iter()
                        .all(|r| r.setting != Some("wayland-window-decorations"))
                );
            }
        }
    }

    #[test]
    fn rows_win_their_own_name_and_shared_appearance_rows_are_searchable() {
        let results = search("theme", "Wayland");
        assert_eq!(results[0].setting, Some("theme"));
        assert_eq!(results[1].setting, Some("workspace-theme"));
        assert!(
            search("hue", "Wayland")
                .iter()
                .any(|r| r.setting == Some("hue"))
        );
        assert!(
            search("workspace theme", "Wayland")
                .iter()
                .any(|r| r.setting == Some("workspace-theme"))
        );
        let pages = search("archive", "Wayland");
        assert!(
            pages
                .iter()
                .any(|r| r.section == Section::Archive && r.setting.is_none())
        );
    }
}
