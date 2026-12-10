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
        Action, Align, Animation, Border, Component, ComponentBase, ComponentTree,
        Direction, Easing, Event, Interactive, Justify, Key, Layout, LayoutEngine, Margin,
        Modifiers, MouseButton, Padding, Rect, Rgba, Shadow, Size, Stateful, Style, TextAlign,
        TextStyle as CoreTextStyle, qingcheng::{self, Theme},
    };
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
