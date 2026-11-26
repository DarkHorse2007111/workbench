//! The native menu bar, after the Tauri app's `menu.rs`. Items dispatch GPUI
//! actions, so their shortcuts follow the live keymap and items the focused
//! view cannot handle are disabled.
use crate::{
    Quit,
    file_editor::{Find, Format, ReloadFile, Replace, Save, ToggleAutosave, ToggleWordWrap},
    input,
    shell::*,
};
use gpui::{App, KeyBinding, Menu, MenuItem, actions};

actions!(application, [Hide, HideOthers, ShowAll]);

/// Opens a Help menu link in the browser.
#[derive(Clone, Debug, PartialEq, gpui::Action)]
#[action(namespace = application, no_json)]
pub(crate) struct OpenUrl(pub &'static str);

const REPO: &str = "https://github.com/hardbeat920/monocode";

pub(crate) fn bind(cx: &mut App) {
    cx.on_action(|_: &Hide, cx| cx.hide());
    cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
    cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
    cx.on_action(|action: &OpenUrl, cx| cx.open_url(action.0));
    if cfg!(target_os = "macos") {
        cx.bind_keys([
            KeyBinding::new("cmd-h", Hide, None),
            KeyBinding::new("cmd-alt-h", HideOthers, None),
            KeyBinding::new("cmd-m", MinimizeWindow, None),
        ]);
    }
}

/// Set once the first window has presented a frame.
struct MenuReady;
impl gpui::Global for MenuReady {}

/// Installs the menu bar, called after the first frame is on screen. Setting
/// the main menu makes AppKit check for Writing Tools, which loads a framework
/// on the main thread (about 70 ms), so launch must not wait for it.
pub(crate) fn ready(cx: &mut App) {
    cx.set_global(MenuReady);
    if let Some(prefs) = cx.try_global::<crate::settings::Preferences>().cloned() {
        install(&prefs, cx);
    }
}

pub(crate) fn install(prefs: &crate::settings::Preferences, cx: &mut App) {
    if !cx.has_global::<MenuReady>() {
        return;
    }
    cx.set_menus(vec![
        Menu::new("Monocode Native").items([
            MenuItem::action("关于 Monocode Native", About),
            MenuItem::separator(),
            MenuItem::action("设置…", OpenSettings),
            MenuItem::action("检查更新…", CheckForUpdates),
            MenuItem::separator(),
            MenuItem::action("隐藏 Monocode Native", Hide),
            MenuItem::action("隐藏其他", HideOthers),
            MenuItem::action("全部显示", ShowAll),
            MenuItem::separator(),
            MenuItem::action("退出 Monocode Native", Quit),
        ]),
        Menu::new("文件").items([
            MenuItem::action("打开项目…", OpenProject),
            MenuItem::action("搜索…", FocusSearch),
            MenuItem::action("转到文件…", GoToFile),
            MenuItem::action("命令面板…", OpenCommandPalette),
            MenuItem::action("在文件中查找…", SearchFiles),
            MenuItem::separator(),
            MenuItem::action("保存", Save),
            MenuItem::action("重新加载文件", ReloadFile),
            MenuItem::action("自动保存", ToggleAutosave).checked(prefs.autosave),
            MenuItem::separator(),
            MenuItem::action("新建标签页", NewCodex),
            MenuItem::action("新建 Claude 标签页", NewClaude),
            MenuItem::action("新建终端", NewTerminal),
            MenuItem::action("向右拆分终端", SplitTerminal),
            MenuItem::action("向右拆分窗格", SplitRight),
            MenuItem::action("向下拆分窗格", SplitDown),
            MenuItem::action("关闭窗格", CloseTab),
            MenuItem::action("关闭其他标签页", CloseOtherTabs),
            MenuItem::action("关闭所有标签页", CloseAllTabs),
            MenuItem::separator(),
            MenuItem::action("上一个标签页", PreviousTab),
            MenuItem::action("下一个标签页", NextTab),
            MenuItem::action("后退", VisitBack),
            MenuItem::action("前进", VisitForward),
        ]),
        Menu::new("编辑").items([
            MenuItem::action("撤销", input::Undo),
            MenuItem::action("重做", input::Redo),
            MenuItem::separator(),
            MenuItem::action("剪切", input::Cut),
            MenuItem::action("拷贝", input::Copy),
            MenuItem::action("粘贴", input::Paste),
            MenuItem::action("全选", input::SelectAll),
            MenuItem::separator(),
            MenuItem::action("查找", Find),
            MenuItem::action("替换", Replace),
            MenuItem::action("格式化文档", Format),
            MenuItem::action("自动换行", ToggleWordWrap).checked(prefs.file_word_wrap),
            MenuItem::separator(),
            MenuItem::action("折叠", input::FoldCode),
            MenuItem::action("展开", input::UnfoldCode),
            MenuItem::action("全部折叠", input::FoldAll),
            MenuItem::action("全部展开", input::UnfoldAll),
        ]),
        Menu::new("显示").items([
            MenuItem::action("切换侧边栏", ToggleSidebar),
            MenuItem::action("切换会话侧栏", ToggleRightPanel),
            MenuItem::action("切换布局", ToggleLayout),
            MenuItem::action("切换工作区样式", ToggleWorkspaceStyle),
            MenuItem::action("收件箱", OpenInbox),
            MenuItem::action("笔记", OpenNotes),
            MenuItem::action("切换终端", ToggleTerminal),
            MenuItem::action("切换模型…", SwitchModel),
            MenuItem::separator(),
            MenuItem::action("上一个会话", PreviousSession),
            MenuItem::action("下一个会话", NextSession),
            MenuItem::action("上一个项目", PreviousProject),
            MenuItem::action("下一个项目", NextProject),
            MenuItem::separator(),
            MenuItem::action("聚焦左侧窗格", FocusPaneLeft),
            MenuItem::action("聚焦右侧窗格", FocusPaneRight),
            MenuItem::action("聚焦上方窗格", FocusPaneUp),
            MenuItem::action("聚焦下方窗格", FocusPaneDown),
            MenuItem::separator(),
            MenuItem::action("放大", ZoomIn),
            MenuItem::action("缩小", ZoomOut),
            MenuItem::action("重置缩放", ResetZoom),
            MenuItem::action("重新加载", Reload),
            MenuItem::separator(),
            MenuItem::action("侧边栏外观…", SidebarAppearance),
        ]),
        // AppKit adds its window list here once the menu is named "Window".
        Menu::new("Window").items([
            MenuItem::action("最小化", MinimizeWindow),
            MenuItem::action("缩放", ZoomWindow),
        ]),
        Menu::new("帮助").items([
            MenuItem::action("MonoCode 网站", OpenUrl("https://usemono.dev")),
            MenuItem::action("在 GitHub 上查看", OpenUrl(REPO)),
            MenuItem::separator(),
            MenuItem::action(
                "报告问题…",
                OpenUrl(concat!(
                    "https://github.com/hardbeat920/monocode",
                    "/issues/new?template=bug_report.yml"
                )),
            ),
            MenuItem::action(
                "功能建议…",
                OpenUrl(concat!(
                    "https://github.com/hardbeat920/monocode",
                    "/issues/new?template=feature_request.yml"
                )),
            ),
        ]),
    ]);
}
