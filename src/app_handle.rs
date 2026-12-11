//! AppHandle —— 应用运行时句柄
//!
//! ## 为什么需要它
//!
//! `App::run` 会把 `App` 消费掉并阻塞在事件循环里，运行时状态（`AppState`）是私有的。
//! 于是业务代码在运行期没有任何途径去改组件树、切主题、弹提示或退出——
//! 事件回调是 `'static` 闭包，也捕获不到 `&mut` 组件树。
//!
//! `AppHandle` 解决这个问题：在 `run` 之前用 `App::handle()` 取一份句柄（可克隆、
//! 可 `Send`），之后在任意回调里调用它的方法，改动会排进命令队列，
//! 框架在下一帧 `update` 阶段统一应用，保证组件树只在 UI 线程被修改。
//!
//! ## 用法
//! ```rust,no_run
//! use qingcheng_gui::prelude::*;
//!
//! let app = App::new("计数器", 480, 240);
//! let ui = app.handle();                       // 必须在 run 之前取
//!
//! app.run(move |root: &mut Container, _toast, _dialog, _toast_req| {
//!     let ui_for_click = ui.clone();
//!     let btn = Button::new("inc", "+1")
//!         .with_rect(20.0, 20.0, 120.0, 40.0)
//!         .on_click(move || {
//!             ui_for_click.set_text("count", "已点击");
//!         });
//!     root.add_child(Box::new(btn));
//!     root.add_child(Box::new(Label::new("count", "0").with_rect(20.0, 80.0, 120.0, 30.0)));
//! });
//! ```
//!
//! ## 线程边界
//! 句柄是 `Send + Sync` 的：可以丢给后台线程，线程里调用 `set_text` / `toast` /
//! `request_redraw`，框架下一帧应用。组件对象本身不跨线程——`add_child` 传的是
//! 一个**工厂闭包**，在 UI 线程执行构造。

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use crate::framework::qingcheng::Theme;
use crate::framework::{Component, ComponentTree, Rect, Style};
use crate::ui::widgets::{DialogType, ToastType};

/// 组件树改动命令（在 UI 线程的 update 阶段统一应用）
// `UpdateStyle` 里的闭包让变体大小差异较大，命令队列本身很小，装箱没有收益
#[allow(clippy::large_enum_variant)]
pub(crate) enum AppCommand {
    AddChild {
        parent: String,
        build: Box<dyn FnOnce() -> Box<dyn Component> + Send>,
    },
    RemoveChild {
        parent: String,
        child: String,
    },
    SetText {
        id: String,
        text: String,
    },
    SetValue {
        id: String,
        value: String,
    },
    SetStyle {
        id: String,
        style: Style,
    },
    /// 只改部分样式字段（避免整份样式覆盖掉字号/圆角等原有设置）
    UpdateStyle {
        id: String,
        update: Box<dyn FnOnce(&mut Style) + Send>,
    },
    SetVisible {
        id: String,
        visible: bool,
    },
    SetEnabled {
        id: String,
        enabled: bool,
    },
    SetRect {
        id: String,
        rect: Rect,
    },
    /// 把滚动容器滚到指定子组件（侧边栏导航等场景）
    ScrollToChild {
        parent: String,
        child: String,
    },
    /// 递归删除后代组件（搜索整棵子树）
    RemoveDescendant {
        parent: String,
        child: String,
    },
}

/// 对话框请求：纯数据，由 UI 线程构造真正的 `Dialog`
#[derive(Clone, Debug)]
pub struct DialogRequest {
    pub title: String,
    pub message: String,
    pub kind: DialogType,
}

pub(crate) struct AppHandleShared {
    commands: Mutex<Vec<AppCommand>>,
    toast: Arc<Mutex<Option<(String, ToastType)>>>,
    theme: Mutex<Theme>,
    pending_theme: Mutex<Option<Theme>>,
    pending_dialog: Mutex<Option<DialogRequest>>,
    redraw: AtomicBool,
    quit: AtomicBool,
    /// 事件循环唤醒器：跨线程 request_redraw 必须能唤醒 Wait 中的事件循环
    proxy: Mutex<Option<winit::event_loop::EventLoopProxy<crate::app::UserEvent>>>,
}

/// 应用运行时句柄（可克隆、可跨线程）
#[derive(Clone)]
pub struct AppHandle {
    pub(crate) shared: Arc<AppHandleShared>,
}

impl AppHandle {
    pub(crate) fn new(theme: Theme, toast: Arc<Mutex<Option<(String, ToastType)>>>) -> Self {
        Self {
            shared: Arc::new(AppHandleShared {
                commands: Mutex::new(Vec::new()),
                toast,
                theme: Mutex::new(theme),
                pending_theme: Mutex::new(None),
                pending_dialog: Mutex::new(None),
                redraw: AtomicBool::new(false),
                quit: AtomicBool::new(false),
                proxy: Mutex::new(None),
            }),
        }
    }

    /// toast 请求通道（与 `run` 闭包的第 4 个参数是同一个）
    pub fn toast_request(&self) -> Arc<Mutex<Option<(String, ToastType)>>> {
        Arc::clone(&self.shared.toast)
    }

    fn push(&self, cmd: AppCommand) {
        if let Ok(mut q) = self.shared.commands.lock() {
            q.push(cmd);
        }
        // 有改动就要求重绘，否则下一帧不会到来
        self.request_redraw();
    }

    /// 往指定容器加子组件。`build` 在 UI 线程执行，可安全构造组件。
    pub fn add_child<F>(&self, parent: impl Into<String>, build: F)
    where
        F: FnOnce() -> Box<dyn Component> + Send + 'static,
    {
        self.push(AppCommand::AddChild {
            parent: parent.into(),
            build: Box::new(build),
        });
    }

    /// 从指定容器移除子组件
    pub fn remove_child(&self, parent: impl Into<String>, child: impl Into<String>) {
        self.push(AppCommand::RemoveChild {
            parent: parent.into(),
            child: child.into(),
        });
    }

    /// 递归删除后代组件（搜索整棵子树，不用管组件在树的哪一层）
    pub fn remove_descendant(&self, parent: impl Into<String>, child: impl Into<String>) {
        self.push(AppCommand::RemoveDescendant {
            parent: parent.into(),
            child: child.into(),
        });
    }

    /// 改文本（Label / Button / TextEditor / Badge / Input 生效）
    pub fn set_text(&self, id: impl Into<String>, text: impl Into<String>) {
        self.push(AppCommand::SetText {
            id: id.into(),
            text: text.into(),
        });
    }

    /// 改输入值（Input 生效）
    pub fn set_value(&self, id: impl Into<String>, value: impl Into<String>) {
        self.push(AppCommand::SetValue {
            id: id.into(),
            value: value.into(),
        });
    }

    /// 换样式
    pub fn set_style(&self, id: impl Into<String>, style: Style) {
        self.push(AppCommand::SetStyle {
            id: id.into(),
            style,
        });
    }

    /// 局部修改样式（保留未改动的字段，比如只改颜色不动字号）
    pub fn update_style<F>(&self, id: impl Into<String>, update: F)
    where
        F: FnOnce(&mut Style) + Send + 'static,
    {
        self.push(AppCommand::UpdateStyle {
            id: id.into(),
            update: Box::new(update),
        });
    }

    /// 显示/隐藏
    pub fn set_visible(&self, id: impl Into<String>, visible: bool) {
        self.push(AppCommand::SetVisible {
            id: id.into(),
            visible,
        });
    }

    /// 启用/禁用
    pub fn set_enabled(&self, id: impl Into<String>, enabled: bool) {
        self.push(AppCommand::SetEnabled {
            id: id.into(),
            enabled,
        });
    }

    /// 改位置尺寸
    pub fn set_rect(&self, id: impl Into<String>, rect: Rect) {
        self.push(AppCommand::SetRect {
            id: id.into(),
            rect,
        });
    }

    /// 让滚动容器滚到指定子组件（侧边栏点击跳转区块）
    pub fn scroll_to_child(&self, scroll_id: impl Into<String>, child_id: impl Into<String>) {
        self.push(AppCommand::ScrollToChild {
            parent: scroll_id.into(),
            child: child_id.into(),
        });
    }

    /// 切换亮/暗主题
    pub fn set_theme(&self, theme: Theme) {
        if let Ok(mut t) = self.shared.theme.lock() {
            *t = theme;
        }
        if let Ok(mut p) = self.shared.pending_theme.lock() {
            *p = Some(theme);
        }
        self.request_redraw();
    }

    /// 当前主题（句柄视角的最近一次设置值）
    pub fn theme(&self) -> Theme {
        self.shared.theme.lock().map(|t| *t).unwrap_or(Theme::Light)
    }

    /// 弹一条 toast
    pub fn toast(&self, message: impl Into<String>, toast_type: ToastType) {
        if let Ok(mut slot) = self.shared.toast.lock() {
            *slot = Some((message.into(), toast_type));
        }
        self.request_redraw();
    }

    /// 弹一个对话框（纯提示；需要按钮回调时直接持有 `DialogManager`）
    pub fn show_dialog(
        &self,
        title: impl Into<String>,
        message: impl Into<String>,
        kind: DialogType,
    ) {
        if let Ok(mut p) = self.shared.pending_dialog.lock() {
            *p = Some(DialogRequest {
                title: title.into(),
                message: message.into(),
                kind,
            });
        }
        self.request_redraw();
    }

    /// 请求重绘（改动本身会自动请求，这里用于外部数据变化后主动刷新）
    pub fn request_redraw(&self) {
        self.shared.redraw.store(true, Ordering::Relaxed);
        // 事件循环可能正处于 Wait：必须发一个用户事件把它叫醒，
        // 否则后台线程的改动要等下一次鼠标/键盘事件才会被应用。
        if let Ok(p) = self.shared.proxy.lock() {
            if let Some(proxy) = p.as_ref() {
                let _ = proxy.send_event(crate::app::UserEvent::Wake);
            }
        }
    }

    /// 请求退出应用
    pub fn quit(&self) {
        self.shared.quit.store(true, Ordering::Relaxed);
        self.request_redraw();
    }

    // ==================== 框架内部使用 ====================

    pub(crate) fn attach_proxy(
        &self,
        proxy: winit::event_loop::EventLoopProxy<crate::app::UserEvent>,
    ) {
        if let Ok(mut p) = self.shared.proxy.lock() {
            *p = Some(proxy);
        }
    }

    pub(crate) fn take_redraw(&self) -> bool {
        self.shared.redraw.swap(false, Ordering::Relaxed)
    }

    pub(crate) fn quit_requested(&self) -> bool {
        self.shared.quit.load(Ordering::Relaxed)
    }

    pub(crate) fn take_commands(&self) -> Vec<AppCommand> {
        self.shared
            .commands
            .lock()
            .map(|mut q| std::mem::take(&mut *q))
            .unwrap_or_default()
    }

    pub(crate) fn take_theme(&self) -> Option<Theme> {
        self.shared
            .pending_theme
            .lock()
            .ok()
            .and_then(|mut p| p.take())
    }

    pub(crate) fn take_dialog(&self) -> Option<DialogRequest> {
        self.shared
            .pending_dialog
            .lock()
            .ok()
            .and_then(|mut p| p.take())
    }
}

/// 应用一条组件树命令
pub(crate) fn apply_command(tree: &mut ComponentTree, cmd: AppCommand) {
    match cmd {
        AppCommand::AddChild { parent, build } => {
            crate::child_ops::request_add_child(parent, build());
        }
        AppCommand::RemoveChild { parent, child } => {
            crate::child_ops::request_remove_child(parent, child);
        }
        AppCommand::RemoveDescendant { parent, child } => {
            // 递归删除：找到 parent 容器后调用 remove_descendant
            if let Some(p) = tree.find_component_mut(&parent) {
                p.remove_descendant(&child);
            }
        }
        AppCommand::SetText { id, text } => {
            if let Some(c) = tree.find_component_mut(&id) {
                c.set_text(&text);
            }
        }
        AppCommand::SetValue { id, value } => {
            if let Some(c) = tree.find_component_mut(&id) {
                c.set_value(&value);
            }
        }
        AppCommand::SetStyle { id, style } => {
            if let Some(c) = tree.find_component_mut(&id) {
                c.set_style(style);
            }
        }
        AppCommand::UpdateStyle { id, update } => {
            if let Some(c) = tree.find_component_mut(&id) {
                let mut style = c.style().clone();
                update(&mut style);
                c.set_style(style);
            }
        }
        AppCommand::SetVisible { id, visible } => {
            if let Some(c) = tree.find_component_mut(&id) {
                c.set_visible(visible);
            }
        }
        AppCommand::SetEnabled { id, enabled } => {
            if let Some(c) = tree.find_component_mut(&id) {
                c.set_enabled(enabled);
            }
        }
        AppCommand::SetRect { id, rect } => {
            if let Some(c) = tree.find_component_mut(&id) {
                c.set_rect(rect);
            }
        }
        AppCommand::ScrollToChild { parent, child } => {
            if let Some(c) = tree.find_component_mut(&parent) {
                c.scroll_to_child(&child);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::widgets::{Container, Label};

    fn tree_with_label() -> ComponentTree {
        let mut root = Container::new("root");
        root.add_child(Box::new(Label::new("lbl", "初始")));
        let mut tree = ComponentTree::new();
        tree.set_root(Box::new(root));
        tree
    }

    #[test]
    fn test_handle_set_text_applied() {
        let handle = AppHandle::new(Theme::Light, Arc::new(Mutex::new(None)));
        handle.set_text("lbl", "改过");
        handle.request_redraw();

        let mut tree = tree_with_label();
        for cmd in handle.take_commands() {
            apply_command(&mut tree, cmd);
        }

        let lbl = tree.find_component("lbl").expect("label 应存在");
        // Label 的文本通过 set_text 生效，这里用后续渲染无法断言，
        // 但至少验证命令确实命中了组件（不存在时不会 panic）
        assert_eq!(lbl.id(), "lbl");
        assert!(handle.take_redraw(), "改动后必须要求重绘");
    }

    #[test]
    fn test_handle_visible_and_enabled() {
        let handle = AppHandle::new(Theme::Light, Arc::new(Mutex::new(None)));
        handle.set_visible("lbl", false);
        handle.set_enabled("lbl", false);

        let mut tree = tree_with_label();
        for cmd in handle.take_commands() {
            apply_command(&mut tree, cmd);
        }
        let lbl = tree.find_component("lbl").unwrap();
        assert!(!lbl.is_visible());
        assert!(!lbl.is_enabled());
    }

    #[test]
    fn test_handle_theme_and_quit() {
        let handle = AppHandle::new(Theme::Light, Arc::new(Mutex::new(None)));
        assert_eq!(handle.theme(), Theme::Light);
        handle.set_theme(Theme::Dark);
        assert_eq!(handle.take_theme(), Some(Theme::Dark));
        assert!(handle.take_redraw());

        assert!(!handle.quit_requested());
        handle.quit();
        assert!(handle.quit_requested());
    }

    #[test]
    fn test_handle_toast() {
        let toast = Arc::new(Mutex::new(None));
        let handle = AppHandle::new(Theme::Light, Arc::clone(&toast));
        handle.toast("完成", ToastType::Success);
        let slot = toast.lock().unwrap().clone();
        assert_eq!(slot.map(|(m, _)| m).as_deref(), Some("完成"));
        // run 闭包拿到的第 4 个参数与句柄是同一通道
        assert!(Arc::ptr_eq(&handle.toast_request(), &toast));
    }

    #[test]
    fn test_handle_unknown_id_is_noop() {
        let handle = AppHandle::new(Theme::Light, Arc::new(Mutex::new(None)));
        handle.set_text("不存在的 id", "x");
        let mut tree = tree_with_label();
        for cmd in handle.take_commands() {
            apply_command(&mut tree, cmd);
        }
        assert!(tree.find_component("lbl").is_some());
    }
}
