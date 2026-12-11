//! # 清诚 GUI (QingCheng GUI)
//!
//! 一个轻量、高性能、完全可控的 Rust GUI 框架
//!
//! ## 快速开始

// Clippy 风格性警告——代码风格选择，非 bug
#![allow(clippy::needless_doctest_main)]
#![allow(clippy::let_unit_value)]
#![allow(clippy::uninlined_format_args)]
#![allow(clippy::derivable_impls)]
#![allow(clippy::match_like_matches_macro)]
#![allow(clippy::if_same_then_else)]
#![allow(clippy::len_zero)]
#![allow(clippy::redundant_closure)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::missing_safety_doc)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::type_complexity)]
#![allow(clippy::collapsible_if)]
#![allow(clippy::collapsible_else_if)]
#![allow(clippy::new_without_default)]
#![allow(clippy::unnecessary_owned_empty_strings)]
#![allow(clippy::needless_return)]
#![allow(clippy::manual_div_ceil)]
#![allow(clippy::needless_range_loop)]
#![allow(clippy::unnecessary_to_owned)]
#![allow(clippy::overly_complex_bool_expr)]
#![allow(clippy::collapsible_match)]
//!
//! ```rust,no_run
//! use qingcheng_gui::prelude::*;
//! use qingcheng_gui::presets::*;
//!
//! fn main() {
//!     let mut app = App::new("我的应用", 800, 600);
//!
//!     app.run(|root: &mut Container, _toast, _dialog, _toast_req| {
//!         let mut btn = Button::new("btn", "点击我")
//!             .with_rect(50.0, 100.0, 120.0, 40.0)
//!             .on_click(|| println!("Hello!"));
//!         btn.base.style = qingcheng_flame();
//!         root.add_child(Box::new(btn));
//!     });
//! }
//! ```
//!
//! ## Builder 语义（踩坑总结）
//! - **回调按值消费 self**（`on_click`/`on_change`/`on_submit`/`on_toggle` 返回新 Self）：
//!   链式调用回调后不能再改字段——**先设尺寸/样式，再链式回调**：
//!   `Button::new(...).with_size(120.0, 40.0).on_click(...)` ✅
//! - 所有交互组件统一提供 `with_size(w, h)`（Button/Input/Checkbox/Select/Slider/…）。
//!
//! ## 自定义组件
//! - 实现 `Component` trait（15 个方法），或用 `impl_component_base!` 宏（prelude 已导出）
//!   只覆盖差异方法。
//! - **动态文本**：给 Label 加 `set_text`（Component trait 钩子），外部通过
//!   `find_component_mut(id)` 改文本。
//! - **动态列表**：用 `ListView`（add_row + request_add_child/request_remove_child）。
//! - **页面切换**：用 `NavigationView`（add_page + select_page）。
//! - **持续刷新**：`has_active_animations` 返回 true 保持 60fps（倒计时/光标闪烁）。

pub mod app;
pub mod child_ops;
pub mod clipboard;
pub mod error;
pub mod file_dialog;
pub mod framework;
pub mod gl_utils;
pub mod i18n;
pub mod renderer;
pub mod text;
pub mod ui;

/// 常用类型和 trait 的便捷导入
pub mod prelude {
    pub use crate::app::{App, WindowConfig, request_toast};
    pub use crate::child_ops::{request_add_child, request_remove_child};
    pub use crate::clipboard::{get_text, set_text};
    pub use crate::error::{QcError, QcResult};
    pub use crate::file_dialog::{open_file, pick_directory, save_file};
    pub use crate::framework::{
        Action, Align, Animation, Border, Component, ComponentBase, ComponentTree, EventResult,
        Direction, Easing, Event, Interactive, Justify, Key, Layout, LayoutEngine, Margin,
        Modifiers, MouseButton, Padding, Rect, Rgba, Shadow, Size, Stateful, Style, TextAlign,
        TextStyle as CoreTextStyle, qingcheng::{self, Theme},
    };
    // 自定义组件实现宏（#[macro_export] 在 crate 根，prelude 必须显式导出）
    pub use crate::impl_component_base;
    pub use crate::i18n::tr;
    pub use crate::renderer::{FrameStats, Renderer};
    pub use crate::text::{
        FontFamily, FontStyle, Shadow as TextShadow, TextStyle, find_system_font,
    };
    pub use crate::ui::widgets::{
        Badge, BadgeShape, BadgeVariant, Button, Checkbox, Container, Dialog, DialogButton,
        DialogManager, DialogType, Image, ImageFit, Input, Label, ListView, NavigationView,
        ScrollContainer, Select,
        SelectOption, Slider, TabItem, Table, TextEditor, Tabs, TabsPosition, TabsType, Toast,
        ToastManager, ToastType,
    };
}

/// 样式预设
pub mod presets {
    pub use crate::framework::style::presets::*;
}
