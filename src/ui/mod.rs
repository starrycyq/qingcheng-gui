pub mod color;
pub mod widgets;

// 统一使用 framework 中的定义
// 这些导出供外部用户使用
#[allow(unused_imports)]
pub use crate::framework::{Action, Event, Key, Modifiers, MouseButton};
#[allow(unused_imports)]
pub use crate::framework::{Align, Direction, Justify, Layout, Rect, Size};
#[allow(unused_imports)]
pub use crate::framework::{Component, ComponentBase, ComponentTree, Interactive, Stateful};
