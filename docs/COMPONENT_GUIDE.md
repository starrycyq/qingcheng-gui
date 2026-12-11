# 组件使用指南

## 概述

清诚 GUI（qingcheng-gui）是一个基于 OpenGL 的 Rust GUI 框架，采用清诚设计系统。组件体系由三层构成：

1. **Component trait**：所有组件的核心抽象，定义了 `id`、`rect`、`style`、`layout`、`size_hint`、`update`、`render` 等方法，负责事件处理、布局计算和渲染。
2. **ComponentBase**：每个组件的公共基座结构体，包含 `id`、`rect`、`style`、`layout`、`size`、`visible`、`enabled` 等通用字段。组件通过 `impl_component_base!` 宏或手动实现 `Component` trait 来复用这些字段。
3. **具体组件**：`Button`、`Label`、`Input`、`Container`、`Checkbox`、`Slider`、`Select`、`Tabs`、`Badge`、`ScrollContainer`、`ListView`、`NavigationView`、`Image`、`Table`、`TextEditor`、`Toast`、`Dialog`（共 17 个），各自封装特定的交互逻辑和视觉表现。

所有组件均通过 `Box<dyn Component>` 装入容器树，由 `ComponentTree` 统一驱动更新与渲染。交互型组件额外实现 `Interactive` trait，提供 `is_hovered`、`is_pressed`、`is_focused` 等状态查询。

## 通用属性

### ComponentBase 公共字段

每个组件都包含一个 `pub base: ComponentBase` 字段，可通过 `component.base.xxx` 直接访问以下属性：

| 字段 | 类型 | 说明 |
|------|------|------|
| `id` | `String` | 组件唯一标识符 |
| `rect` | `Rect` | 绝对屏幕坐标 `{ x, y, w, h }` |
| `relative_rect` | `Rect` | 相对于父容器的坐标 `{ x, y, w, h }` |
| `style` | `Style` | 样式配置（背景、前景、边框、阴影、圆角、内边距等） |
| `layout` | `Layout` | 布局配置（Flex / Absolute / Stack / Grid） |
| `size` | `Size` | 组件尺寸提示 `{ width, height }`，用于布局计算 |
| `enabled` | `bool` | 是否启用 |
| `visible` | `bool` | 是否可见 |
| `opacity` | `Animation` | 透明度动画（0.0 - 1.0） |
| `scale` | `Animation` | 缩放动画（1.0 为原始大小） |
| `viewport_height` | `f32` | 窗口视口高度，用于下拉菜单等边界检测 |

### ComponentBase 构造与链式方法

```rust
use qingcheng_gui::prelude::*;

// 基础构造
let base = ComponentBase::new("my_comp");

// 链式方法
let base = ComponentBase::new("my_comp")
    .with_size(200.0, 40.0)       // 设置尺寸提示
    .with_rect(10.0, 20.0, 200.0, 40.0) // 设置矩形位置和大小
    .with_style(Style::default())  // 设置样式
    .with_layout(Layout::flex_row()); // 设置布局
```

| 方法 | 签名 | 说明 |
|------|------|------|
| `new` | `(id: &str) -> Self` | 创建基础结构，默认可见且启用 |
| `with_rect` | `(x: f32, y: f32, w: f32, h: f32) -> Self` | 同时设置 `rect` 和 `relative_rect`，以及 `size` |
| `with_style` | `(style: Style) -> Self` | 设置样式 |
| `with_layout` | `(layout: Layout) -> Self` | 设置布局 |
| `with_size` | `(width: f32, height: f32) -> Self` | 设置尺寸提示 |
| `update_animations` | `(&mut self, dt: f32)` | 更新透明度和缩放动画 |
| `effective_opacity` | `(&self) -> f32` | 计算实际透明度（style.opacity * opacity 动画值） |
| `effective_rect` | `(&self) -> Rect` | 计算应用缩放后的实际渲染矩形 |
| `hit_test` | `(&self, pos: (f32, f32)) -> bool` | 判断坐标是否在组件范围内 |

### 通过 base 访问和修改属性

```rust
use qingcheng_gui::prelude::*;

let mut btn = Button::new("btn", "点击我");

// 读取
println!("ID: {}", btn.base.id);
println!("尺寸: {}x{}", btn.base.size.width, btn.base.size.height);

// 修改
btn.base.visible = false;
btn.base.enabled = true;
btn.base.size = Size::new(160.0, 48.0);
btn.base.style = Style::default().background(Rgba::new(1.0, 0.0, 0.0, 1.0));
```

## 布局系统

### Layout 枚举

`Layout` 是一个枚举，支持四种布局模式：

```rust
pub enum Layout {
    Flex { direction: Direction, align: Align, justify: Justify, gap: f32, wrap: bool },
    Absolute { x: f32, y: f32, w: f32, h: f32 },
    Stack { align: Align },
    Grid { columns: u32, rows: u32, gap_x: f32, gap_y: f32 },
}
```

| 模式 | 说明 |
|------|------|
| `Flex` | 弹性布局，按主轴方向排列子组件，支持对齐、间距、换行 |
| `Absolute` | 绝对定位，子组件使用各自的 `relative_rect` 定位 |
| `Stack` | 堆叠布局，子组件层叠放置 |
| `Grid` | 网格布局，按行列网格排列 |

### 相关枚举

```rust
pub enum Direction { Horizontal, Vertical }
pub enum Align { Start, Center, End, Stretch }
pub enum Justify { Start, Center, End, SpaceBetween, SpaceAround }
```

### Layout 构造与链式方法

| 方法 | 签名 | 说明 |
|------|------|------|
| `flex_row` | `() -> Self` | 创建水平 Flex 布局 |
| `flex_col` | `() -> Self` | 创建垂直 Flex 布局 |
| `gap` | `(new_gap: f32) -> Self` | 设置子组件间距（仅 Flex） |
| `align` | `(new_align: Align) -> Self` | 设置交叉轴对齐（Flex / Stack） |
| `justify` | `(new_justify: Justify) -> Self` | 设置主轴对齐（仅 Flex） |
| `wrap` | `(new_wrap: bool) -> Self` | 设置是否换行（仅 Flex） |

默认布局为 `Flex` 垂直方向，`Align::Start`，`Justify::Start`，gap=0，不换行。

### 布局示例

```rust
use qingcheng_gui::prelude::*;

// 水平排列，间距 12，交叉轴拉伸填满
let layout = Layout::flex_row().gap(12.0).align(Align::Stretch);

// 垂直排列，间距 8，主轴居中
let layout = Layout::flex_col().gap(8.0).justify(Justify::Center);

// 换行的水平布局
let layout = Layout::flex_row().gap(10.0).wrap(true);

// 在 Container 上应用布局
let mut container = Container::new("card")
    .with_layout(Layout::flex_row().gap(12.0).align(Align::Center));
```

### Flex 主轴尺寸语义

在 Flex 布局中，子组件的 `size` 主轴值遵循以下启发式规则（由 `LayoutEngine::distribute_flex_sizes` 实现）：

- 大于 1.0：固定像素尺寸，不参与剩余空间分配
- 大于 0.0 且小于等于 1.0：比例因子，按 `值 / 比例总和` 分配剩余空间
- 小于等于 0.0：自动撑开，所有 auto 项平分剩余空间

```rust
// 宽度比例分配：1.0 表示填满剩余空间
let mut main_panel = Container::new("main");
main_panel.base.size = Size::new(1.0, 0.0); // 宽度填满，高度由内容决定
```

## 样式系统

### Style 主要字段

| 字段 | 类型 | 说明 |
|------|------|------|
| `background` | `Rgba` | 背景色 |
| `hover_background` | `Option<Rgba>` | 悬停背景色 |
| `active_background` | `Option<Rgba>` | 按下/激活背景色 |
| `disabled_background` | `Option<Rgba>` | 禁用背景色 |
| `foreground` | `Rgba` | 前景色（文字颜色） |
| `border` | `Border` | 边框 `{ width, color }` |
| `hover_border` | `Option<Border>` | 悬停边框 |
| `shadow` | `Shadow` | 阴影 `{ offset_x, offset_y, blur, color }` |
| `hover_shadow` | `Option<Shadow>` | 悬停阴影 |
| `focus_border` | `Option<Border>` | 聚焦边框 |
| `focus_background` | `Option<Rgba>` | 聚焦背景色 |
| `focus_ring` | `Option<Rgba>` | 焦点环颜色 |
| `corner_radius` | `f32` | 圆角半径 |
| `padding` | `Padding` | 内边距 `{ left, right, top, bottom }` |
| `margin` | `Margin` | 外边距 `{ left, right, top, bottom }` |
| `text_style` | `TextStyle` | 文字样式（字号、颜色、字体、对齐等） |
| `opacity` | `f32` | 整体不透明度（0.0 - 1.0） |
| `transition_duration` | `f32` | 过渡动画时长（秒） |
| `transition_easing` | `Easing` | 过渡缓动函数 |

### Style 链式方法

```rust
use qingcheng_gui::prelude::*;

let style = Style::default()
    .background(Rgba::new(0.95, 0.4, 0.2, 1.0))
    .hover_background(Rgba::new(1.0, 0.5, 0.3, 1.0))
    .active_background(Rgba::new(0.85, 0.3, 0.1, 1.0))
    .foreground(Rgba::WHITE)
    .border(Border::new(1.0, Rgba::new(0.8, 0.3, 0.1, 1.0)))
    .shadow(Shadow::new(0.0, 2.0, 8.0, Rgba::new(0.0, 0.0, 0.0, 0.2)))
    .corner_radius(8.0)
    .padding(Padding::symmetric(16.0, 10.0))
    .opacity(0.9);
```

完整链式方法列表：

| 方法 | 签名 | 说明 |
|------|------|------|
| `background` | `(color: Rgba) -> Self` | 设置背景色 |
| `hover_background` | `(color: Rgba) -> Self` | 设置悬停背景色 |
| `active_background` | `(color: Rgba) -> Self` | 设置激活背景色 |
| `disabled_background` | `(color: Rgba) -> Self` | 设置禁用背景色 |
| `foreground` | `(color: Rgba) -> Self` | 设置前景色 |
| `border` | `(border: Border) -> Self` | 设置边框 |
| `hover_border` | `(border: Border) -> Self` | 设置悬停边框 |
| `shadow` | `(shadow: Shadow) -> Self` | 设置阴影 |
| `hover_shadow` | `(shadow: Shadow) -> Self` | 设置悬停阴影 |
| `focus_border` | `(border: Border) -> Self` | 设置聚焦边框 |
| `focus_background` | `(color: Rgba) -> Self` | 设置聚焦背景色 |
| `focus_ring` | `(color: Rgba) -> Self` | 设置焦点环颜色 |
| `corner_radius` | `(radius: f32) -> Self` | 设置圆角半径 |
| `padding` | `(padding: Padding) -> Self` | 设置内边距 |
| `margin` | `(margin: Margin) -> Self` | 设置外边距 |
| `text_style` | `(style: TextStyle) -> Self` | 设置文字样式 |
| `opacity` | `(opacity: f32) -> Self` | 设置不透明度 |
| `transition_duration` | `(duration: f32) -> Self` | 设置过渡时长 |
| `transition_easing` | `(easing: Easing) -> Self` | 设置过渡缓动 |

### 辅助类型

```rust
// Rgba 颜色
Rgba::new(r, g, b, a)         // 创建颜色
Rgba::WHITE                    // 白色
Rgba::TRANSPARENT              // 透明
Rgba::from_hex("#FF8A4C")     // 从十六进制创建
color.with_alpha(0.5)          // 修改透明度
color.darken(0.2)              // 变暗
color.lighten(0.2)             // 变亮

// Padding 内边距
Padding::all(12.0)                         // 四边相同
Padding::symmetric(16.0, 8.0)              // 水平16，垂直8
Padding::new(12.0, 12.0, 8.0, 8.0)         // 左右上下分别指定

// Border 边框
Border::new(1.0, Rgba::new(0.8, 0.3, 0.1, 1.0))
Border::none()

// Shadow 阴影
Shadow::new(0.0, 4.0, 16.0, Rgba::new(0.0, 0.0, 0.0, 0.15))
Shadow::none()
```

### 预设样式

预设样式位于 `qingcheng_gui::presets` 模块（等同于 `qingcheng_gui::framework::style::presets`），可直接作为 `Style` 使用：

| 预设函数 | 说明 |
|----------|------|
| `primary()` | 主色按钮样式（火焰色） |
| `danger()` | 危险按钮样式（红色） |
| `success()` | 成功按钮样式（绿色） |
| `warning()` | 警告按钮样式（黄色） |
| `ghost()` | 幽灵按钮样式（透明背景） |
| `card()` | 卡片样式 |
| `input()` | 输入框样式 |
| `tag(color)` | 标签样式（传入颜色） |
| `qingcheng_flame()` | 清诚火焰主题按钮 |
| `qingcheng_growth()` | 清诚生长主题按钮（绿色） |
| `qingcheng_brand()` | 清诚品牌主题按钮 |
| `qingcheng_ghost()` | 清诚幽灵主题按钮 |
| `qingcheng_card()` | 清诚卡片样式 |
| `qingcheng_input()` | 清诚输入框样式 |
| `light_surface()` | 亮色表面 |
| `light_surface_secondary()` | 亮色次级表面 |
| `light_button_primary()` | 亮色主按钮 |
| `light_button_secondary()` | 亮色次级按钮 |
| `light_button_ghost()` | 亮色幽灵按钮 |
| `light_card()` | 亮色卡片 |
| `light_input()` | 亮色输入框 |
| `dark_surface()` | 暗色表面 |
| `dark_button_primary()` | 暗色主按钮 |
| `dark_button_secondary()` | 暗色次级按钮 |
| `dark_card()` | 暗色卡片 |
| `dark_input()` | 暗色输入框 |

```rust
use qingcheng_gui::prelude::*;
use qingcheng_gui::presets;

// 使用预设样式
let mut btn = Button::new("btn", "确认");
btn.base.style = presets::qingcheng_flame();

let mut card = Container::new("card");
card.base.style = presets::qingcheng_card();
```

## 组件清单

### Button 按钮

可点击按钮，支持涟漪效果、悬停/按下动画、焦点环。

- 构造：`Button::new(id: &str, text: &str) -> Self`
- 默认尺寸：120 x 40
- 默认样式：`presets::qingcheng_flame()`

链式方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `with_style` | `(style: Style) -> Self` | 替换样式 |
| `with_rect` | `(x: f32, y: f32, w: f32, h: f32) -> Self` | 设置位置和尺寸 |
| `on_click` | `<F: Fn() + 'static>(f: F) -> Self` | 设置点击回调 |
| `with_disabled` | `(disabled: bool) -> Self` | 设置禁用状态 |
| `with_ripple` | `(enable: bool) -> Self` | 启用/禁用涟漪效果 |
| `with_icon` | `(icon: &str) -> Self` | 设置图标 |

实例方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `text` | `(&self) -> &str` | 获取按钮文字 |
| `set_text` | `(&mut self, text: String)` | 设置按钮文字 |
| `set_disabled` | `(&mut self, disabled: bool)` | 设置禁用状态 |

- 公共字段：`base: ComponentBase`
- 回调：`on_click`（点击时触发）
- 实现 trait：`Component`、`Interactive`

```rust
use qingcheng_gui::prelude::*;
use qingcheng_gui::presets;

let mut btn = Button::new("submit", "提交")
    .on_click(|| println!("按钮被点击了"));
btn.base.style = presets::qingcheng_flame();
btn.base.size = Size::new(120.0, 40.0);

// 禁用按钮
let disabled_btn = Button::new("cancel", "取消")
    .with_disabled(true)
    .with_ripple(false);
```

### Label 标签

文本显示组件，支持多行、截断、装饰、阴影。

- 构造：`Label::new(id: &str, text: &str) -> Self`
- 默认尺寸：200 x 24
- 默认样式：透明背景，前景色为 `dark::TEXT_PRIMARY`

链式方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `with_style` | `(style: Style) -> Self` | 替换样式 |
| `with_foreground` | `(color: Rgba) -> Self` | 设置文字颜色 |
| `with_text_size` | `(size: f32) -> Self` | 设置字号 |
| `with_text_align` | `(align: TextAlign) -> Self` | 设置对齐方式 |
| `with_rect` | `(x: f32, y: f32, w: f32, h: f32) -> Self` | 设置位置和尺寸 |
| `with_line_height` | `(line_height: f32) -> Self` | 设置行高倍数（最小 1.0） |
| `with_max_lines` | `(max_lines: usize) -> Self` | 设置最大行数（0 为不限制） |
| `with_overflow` | `(overflow: TextOverflow) -> Self` | 设置截断方式（`Wrap` 为按容器宽度自动断行） |
| `with_decoration` | `(decoration: TextDecoration) -> Self` | 设置文本装饰 |
| `with_text_shadow` | `(color: [f32; 4]) -> Self` | 设置文字阴影 |
| `with_size` | `(w: f32, h: f32) -> Self` | 链式设置尺寸（0 为 auto） |
| `with_font_style` | `(style: FontStyle) -> Self` | 设置字体样式（Regular / Bold / Italic / BoldItalic） |

实例方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `text` | `(&self) -> &str` | 获取文本内容 |

- 公共字段：`base: ComponentBase`
- 枚举（需从 `qingcheng_gui::ui::widgets` 导入）：`TextOverflow`（Clip / Ellipsis / Wrap / None）、`TextDecoration`（None / Underline / LineThrough / Overline）

```rust
use qingcheng_gui::prelude::*;

let title = Label::new("title", "清诚设计系统")
    .with_foreground(Rgba::new(0.1, 0.1, 0.1, 1.0))
    .with_text_size(24.0)
    .with_text_align(TextAlign::Center);

// 多行文本
let desc = Label::new("desc", "第一行\n第二行\n第三行")
    .with_text_size(14.0)
    .with_line_height(1.6)
    .with_max_lines(2);
```

### Input 输入框

单行文本输入，支持占位符、光标闪烁、IME 输入法。

- 构造：`Input::new(id: &str, placeholder: &str) -> Self`
- 默认尺寸：200 x 36
- 默认样式：`presets::qingcheng_input()`

链式方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `with_rect` | `(x: f32, y: f32, w: f32, h: f32) -> Self` | 设置位置和尺寸 |
| `with_value` | `(value: &str) -> Self` | 设置初始值 |
| `on_change` | `<F: Fn(&str) + 'static>(callback: F) -> Self` | 设置内容变化回调 |
| `on_submit` | `<F: Fn(&str) + 'static>(callback: F) -> Self` | 设置回车提交回调 |

实例方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `value` | `(&self) -> &str` | 获取当前值 |
| `set_value` | `(&mut self, value: &str)` | 设置值（光标移到末尾） |

- 公共字段：`base: ComponentBase`
- 回调：`on_change`（内容变化时触发）、`on_submit`（按回车时触发）
- 实现 trait：`Component`、`Interactive`

```rust
use qingcheng_gui::prelude::*;

let input = Input::new("email", "请输入邮箱")
    .with_value("user@example.com")
    .on_change(|v| println!("当前输入: {}", v))
    .on_submit(|v| println!("提交: {}", v));
```

### Container 容器

通用容器，支持子组件管理、布局计算、可点击交互。

- 构造：`Container::new(id: &str) -> Self`
- 默认布局：`Layout::flex_col()`
- 默认样式：`dark::BG_SECONDARY` 背景，圆角 `RADIUS_MD`，内边距 `SPACING_MD`

链式方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `with_rect` | `(x: f32, y: f32, w: f32, h: f32) -> Self` | 设置位置和尺寸 |
| `with_style` | `(style: Style) -> Self` | 替换样式 |
| `with_layout` | `(layout: Layout) -> Self` | 设置布局 |
| `clickable` | `() -> Self` | 标记为可点击（发出 `Action::Clicked`） |
| `on_click` | `<F: Fn() + 'static>(f: F) -> Self` | 设置点击回调（同时开启可点击） |

实例方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `child` | `(&self, id: &str) -> Option<&dyn Component>` | 按 ID 查找子组件 |
| `apply_layout` | `(&mut self)` | 手动触发布局计算 |

通过 `Component` trait 管理子组件：

| 方法 | 签名 | 说明 |
|------|------|------|
| `add_child` | `(&mut self, child: Box<dyn Component>)` | 添加子组件 |
| `remove_child` | `(&mut self, id: &str) -> Option<Box<dyn Component>>` | 移除子组件 |
| `children` | `(&self) -> Option<&[Box<dyn Component>]>` | 获取子组件切片 |
| `children_mut` | `(&mut self) -> Option<&mut [Box<dyn Component>]>` | 获取子组件可变切片 |

- 公共字段：`base: ComponentBase`
- 回调：`on_click`（可点击容器点击时触发）

```rust
use qingcheng_gui::prelude::*;

let mut card = Container::new("card")
    .with_layout(Layout::flex_col().gap(12.0).align(Align::Stretch));
card.base.style = Style::default()
    .background(Rgba::WHITE)
    .corner_radius(12.0)
    .padding(Padding::all(24.0));

card.add_child(Box::new(Label::new("title", "卡片标题").with_text_size(18.0)));
card.add_child(Box::new(Label::new("body", "卡片内容").with_text_size(14.0)));

// 可点击容器（导航项等）
let nav_item = Container::new("nav_1")
    .clickable()
    .on_click(|| println!("导航项被点击"));
```

### Checkbox 复选框

带标签的复选框，支持勾选动画和悬停效果。

- 构造：`Checkbox::new(id: &str, label: &str) -> Self`
- 默认尺寸：根据标签文字动态计算

链式方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `checked` | `(checked: bool) -> Self` | 设置初始勾选状态 |
| `with_rect` | `(x: f32, y: f32, w: f32, h: f32) -> Self` | 设置位置和尺寸 |
| `on_toggle` | `<F: Fn(bool) + 'static>(f: F) -> Self` | 设置切换回调 |

实例方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `is_checked` | `(&self) -> bool` | 获取勾选状态 |
| `set_checked` | `(&mut self, checked: bool)` | 设置勾选状态 |

- 公共字段：`base: ComponentBase`
- 回调：`on_toggle`（勾选状态变化时触发，参数为新状态）
- 实现 trait：`Component`、`Interactive`

```rust
use qingcheng_gui::prelude::*;

let cb = Checkbox::new("agree", "我已阅读并同意协议")
    .checked(true)
    .on_toggle(|checked| println!("同意状态: {}", checked));

// 未勾选
let cb2 = Checkbox::new("subscribe", "订阅更新通知")
    .on_toggle(|checked| println!("订阅: {}", checked));
```

### Slider 滑块

数值滑块，支持范围、步进、拖拽和数值显示。

- 构造：`Slider::new(id: &str) -> Self`
- 默认尺寸：宽度拉伸，高度 32
- 默认值：0.5，范围 0.0 - 1.0，步进 0.01

链式方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `range` | `(min: f32, max: f32) -> Self` | 设置取值范围 |
| `step` | `(step: f32) -> Self` | 设置步进值 |
| `value` | `(value: f32) -> Self` | 设置初始值（自动 clamp 到范围内） |
| `with_rect` | `(x: f32, y: f32, w: f32, h: f32) -> Self` | 设置位置和尺寸 |
| `on_change` | `<F: Fn(f32) + 'static>(f: F) -> Self` | 设置值变化回调 |

实例方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `get_value` | `(&self) -> f32` | 获取当前值 |
| `set_value` | `(&mut self, value: f32)` | 设置值（触发动画） |

- 公共字段：`base: ComponentBase`
- 回调：`on_change`（拖拽或点击轨道导致值变化时触发）
- 实现 trait：`Component`、`Interactive`

```rust
use qingcheng_gui::prelude::*;

let slider = Slider::new("volume")
    .range(0.0, 100.0)
    .step(1.0)
    .value(50.0)
    .on_change(|v| println!("音量: {}", v));
```

### Select 下拉选择

下拉选择框，支持选项管理、键盘导航、边界检测。

- 构造：`Select::new(id: &str, placeholder: &str) -> Self`
- 默认尺寸：200 x 36
- 默认样式：`presets::qingcheng_input()`

链式方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `with_rect` | `(x: f32, y: f32, w: f32, h: f32) -> Self` | 设置位置和尺寸 |
| `with_options` | `(options: Vec<SelectOption>) -> Self` | 设置选项列表 |
| `with_selected` | `(index: usize) -> Self` | 设置默认选中项索引 |
| `on_change` | `<F: Fn(&str) + 'static>(callback: F) -> Self` | 设置选中变化回调 |

实例方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `selected_value` | `(&self) -> Option<&str>` | 获取选中项的 value |
| `selected_label` | `(&self) -> Option<&str>` | 获取选中项的 label |

- 公共字段：`base: ComponentBase`
- 回调：`on_change`（选中项变化时触发，参数为选中项的 value）
- 实现 trait：`Component`、`Interactive`

SelectOption 辅助结构：

| 方法 | 签名 | 说明 |
|------|------|------|
| `SelectOption::new` | `(value: &str, label: &str) -> Self` | 创建选项 |
| `disabled` | `(self) -> Self` | 标记为禁用 |

```rust
use qingcheng_gui::prelude::*;

let select = Select::new("city", "请选择城市")
    .with_options(vec![
        SelectOption::new("bj", "北京"),
        SelectOption::new("sh", "上海"),
        SelectOption::new("gz", "广州").disabled(),
        SelectOption::new("sz", "深圳"),
    ])
    .with_selected(0)
    .on_change(|v| println!("选中: {}", v));
```

### Tabs 标签页

标签页容器，支持多种样式类型、指示器动画、徽标。

- 构造：`Tabs::new(id: &str) -> Self`

链式方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `with_rect` | `(x: f32, y: f32, w: f32, h: f32) -> Self` | 设置位置和尺寸 |
| `with_tabs` | `(tabs: Vec<TabItem>) -> Self` | 设置标签项列表 |
| `with_type` | `(tabs_type: TabsType) -> Self` | 设置标签类型 |
| `with_position` | `(position: TabsPosition) -> Self` | 设置标签位置 |
| `with_active` | `(index: usize) -> Self` | 设置默认激活索引 |
| `on_change` | `<F: Fn(usize, &str) + 'static>(callback: F) -> Self` | 设置切换回调 |

实例方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `add_child` | `(&mut self, child: Box<dyn Component>)` | 添加标签页内容 |
| `active_index` | `(&self) -> usize` | 获取当前激活索引 |
| `active_tab_id` | `(&self) -> Option<&str>` | 获取当前激活标签的 ID |
| `set_active` | `(&mut self, index: usize)` | 切换激活标签 |

- 公共字段：`base: ComponentBase`
- 回调：`on_change`（切换标签时触发，参数为索引和标签 ID）
- 实现 trait：`Component`、`Interactive`

TabItem 辅助结构：

| 方法 | 签名 | 说明 |
|------|------|------|
| `TabItem::new` | `(id: &str, label: &str) -> Self` | 创建标签项 |
| `with_icon` | `(icon: &str) -> Self` | 设置图标 |
| `disabled` | `(self) -> Self` | 标记为禁用 |
| `with_badge` | `(badge: &str) -> Self` | 设置徽标 |

枚举：

| 枚举 | 变体 |
|------|------|
| `TabsType` | `Line`（线条）、`Card`（卡片）、`Pill`（胶囊）、`Button`（按钮） |
| `TabsPosition` | `Top`、`Left`、`Right`、`Bottom` |

```rust
use qingcheng_gui::prelude::*;

let mut tabs = Tabs::new("tabs")
    .with_tabs(vec![
        TabItem::new("t1", "概览"),
        TabItem::new("t2", "组件"),
        TabItem::new("t3", "预设").with_badge("3"),
    ])
    .with_type(TabsType::Line)
    .with_active(0)
    .on_change(|idx, id| println!("切换到: {} (索引 {})", id, idx));

tabs.base.size = Size::new(400.0, 300.0);
tabs.add_child(Box::new(Label::new("c1", "概览内容")));
tabs.add_child(Box::new(Label::new("c2", "组件内容")));
tabs.add_child(Box::new(Label::new("c3", "预设内容")));
```

### Badge 徽标

小型状态标签，支持多种语义变体和形状。

- 构造：`Badge::new(id: &str, text: &str) -> Self`
- 构造：`Badge::dot(id: &str) -> Self`（圆点徽标，无文字）

链式方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `with_variant` | `(variant: BadgeVariant) -> Self` | 设置语义变体 |
| `with_shape` | `(shape: BadgeShape) -> Self` | 设置形状 |

- 公共字段：`base: ComponentBase`

枚举：

| 枚举 | 变体 |
|------|------|
| `BadgeVariant` | `Default`、`Primary`、`Success`、`Warning`、`Error`、`Info` |
| `BadgeShape` | `Rounded`（圆角）、`Pill`（胶囊）、`Square`（方形）、`Dot`（圆点） |

```rust
use qingcheng_gui::prelude::*;

let badge = Badge::new("status", "在线")
    .with_variant(BadgeVariant::Success)
    .with_shape(BadgeShape::Pill);

let dot = Badge::dot("notification");
```

### ListView 列表容器

行数不定的垂直列表：所有行统一行高、按行堆叠，适合待办、日志流、动态表单。
通常套在 `ScrollContainer` 里滚动。

- 构造：`ListView::new(id: &str) -> Self`
- 默认行高：44.0；`size_hint` 宽为 0（auto，由父容器拉伸）、高为 `行数 × 行高`

链式方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `with_row_height` | `(h: f32) -> Self` | 设置统一行高 |

实例方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `add_row` | `(&mut self, row: Box<dyn Component>)` | 构建阶段加一行 |
| `apply_layout` | `(&mut self)` | 按行堆叠定位子组件（增删后自动调用） |

运行时增删行走请求队列：

```rust
use qingcheng_gui::child_ops::{request_add_child, request_remove_child};

request_add_child("todo_list".to_string(), Box::new(Container::new("row_1")));
request_remove_child("todo_list".to_string(), "row_1".to_string());
```

- 行定位：`y = i × row_height`，宽 = ListView 宽
- 子组件增删后框架自动重放布局（`on_children_changed`）

### NavigationView 页面切换容器

侧边栏导航场景：同一时刻只渲染、更新、分发事件给激活页。

- 构造：`NavigationView::new(id: &str) -> Self`
- 页面 rect 由 NavigationView 统一管理（切换到哪页就把 rect 转发给哪页）

实例方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `add_page` | `(&mut self, page: Box<dyn Component>)` | 添加一页（构建阶段） |
| `select_page` | `(&mut self, index: usize)` | 切换到指定页（越界忽略） |
| `active_index` | `(&self) -> usize` | 当前激活页索引 |

```rust
let mut nav = NavigationView::new("main_nav");
nav.add_page(Box::new(Container::new("page_todo")));
nav.add_page(Box::new(Container::new("page_settings")));
root.add_child(Box::new(nav));
```

- 注意：页面**不在** `children` 里，`find_component` 进不到页面内部。
  侧边栏切换用共享索引（`Arc<Mutex<usize>>`），每帧 `select_page(*idx.lock().unwrap())` 同步。

### ScrollContainer 滚动容器

支持内容溢出滚动、滚动条指示器、鼠标滚轮和拖拽滚动。

- 构造：`ScrollContainer::new(id: &str) -> Self`
- 默认尺寸：400 x 300

链式方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `with_rect` | `(x: f32, y: f32, w: f32, h: f32) -> Self` | 设置位置和尺寸 |

实例方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `set_content_size` | `(&mut self, width: f32, height: f32)` | 设置内容区域大小 |
| `scroll_to` | `(&mut self, x: f32, y: f32)` | 滚动到指定位置 |
| `scroll_by` | `(&mut self, dx: f32, dy: f32)` | 相对滚动 |
| `scroll_offset` | `(&self) -> (f32, f32)` | 获取当前滚动偏移 |
| `scroll_to_bottom` | `(&mut self)` | 滚动到底部 |
| `auto_content_size` | `(&mut self)` | 遍历子组件自动计算内容大小 |
| `apply_layout` | `(&mut self)` | 手动触发布局计算 |

通过 `Component` trait 管理子组件（`add_child`、`remove_child`、`children`、`children_mut`），并额外实现 `scroll_to_child`。

- 公共字段：`base: ComponentBase`

```rust
use qingcheng_gui::prelude::*;

let mut scroll = ScrollContainer::new("list_scroll")
    .with_rect(0.0, 0.0, 400.0, 300.0);
scroll.set_layout(Layout::flex_col().gap(8.0));

for i in 0..50 {
    scroll.add_child(Box::new(
        Label::new(&format!("item_{}", i), &format!("列表项 {}", i))
            .with_text_size(14.0)
    ));
}

scroll.auto_content_size();
```

### Table 表格

简单表格：表头 + 斑马纹数据行，列宽均分。行数多时套 `ScrollContainer` 滚动。

- 构造：`Table::new(id: &str, headers: Vec<&str>) -> Self`
- 默认尺寸：宽 400（auto），高度 = 表头 36 + 行数 x 行高（未显式设高度时），保证外层滚动容器拿到真实内容尺寸
- 默认样式：页面底色背景，行高 32

链式方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `with_rows` | `(rows: Vec<Vec<&str>>) -> Self` | 设置数据行（每行单元格数可与表头不同，不足补空） |
| `with_row_height` | `(h: f32) -> Self` | 设置行高（最小 16，默认 32） |
| `with_cell_foreground` | `(color: Rgba) -> Self` | 设置单元格文字颜色 |

实例方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `content_height` | `(&self) -> f32` | 内容总高度（表头 + 所有行） |

```rust
use qingcheng_gui::prelude::*;

// 表格套滚动容器：数据多时滚动查看
let scroll = ScrollContainer::new("scroll");
let table = Table::new("tasks", vec!["任务", "进度", "状态"])
    .with_rows(vec![
        vec!["素材整理", "80%", "进行中"],
        vec!["文档撰写", "100%", "已完成"],
    ])
    .with_row_height(32.0);
scroll.add_child(Box::new(table));
```

### TextEditor 多行文本编辑器

多行编辑：行缓冲 + 光标 + 选区 + 键盘/鼠标编辑 + IME 输入法。

- 构造：`TextEditor::new(id: &str, text: &str) -> Self`
- 默认尺寸：400 x 200
- 默认样式：页面底色背景，padding 8

实例方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `text` | `(&self) -> String` | 获取全文（\n 连接） |
| `set_text` | `(&mut self, text: &str)` | 设置全文（光标移到末尾） |

编辑能力（内部实现，键盘事件驱动）：字符插入、Enter 换行、Backspace/Delete 删除（含跨行合并）、方向键/Home/End/PageUp/PageDown 移动、Shift+方向扩展选区、Ctrl+A 全选、Ctrl+C 复制 / Ctrl+V 粘贴（剪贴板 Win32 FFI）、鼠标点击定位 + 拖拽选区、选区高亮、IME 中文输入、光标闪烁、`Event::FileDrop` 文件拖入插入路径。

```rust
use qingcheng_gui::prelude::*;

let mut editor = TextEditor::new("editor", "初始文本")
    .with_size(560.0, 300.0);
root.add_child(Box::new(editor));
```

### Image 图片

图片显示组件，支持从文件或字节数据加载，多种缩放模式。

- 构造：`Image::from_file(path: &str) -> Self`
- 构造：`Image::from_bytes(data: &[u8], name: &str) -> Self`

链式方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `with_rect` | `(x: f32, y: f32, w: f32, h: f32) -> Self` | 设置位置和尺寸 |
| `with_fit` | `(fit: ImageFit) -> Self` | 设置缩放模式 |

- 公共字段：`base: ComponentBase`
- 实现 trait：`Component`、`Interactive`

枚举 `ImageFit`：

| 变体 | 说明 |
|------|------|
| `Fill` | 拉伸填满（默认） |
| `Contain` | 保持比例，完全包含在区域内 |
| `Cover` | 保持比例，覆盖整个区域（可能裁剪） |
| `None` | 原始大小，不缩放 |
| `ScaleDown` | 缩放到指定尺寸 |

```rust
use qingcheng_gui::prelude::*;

let img = Image::from_file("assets/logo.png")
    .with_rect(10.0, 10.0, 120.0, 120.0)
    .with_fit(ImageFit::Contain);

let img2 = Image::from_bytes(include_bytes!("icon.png"), "icon")
    .with_fit(ImageFit::Cover);
```

### Toast 提示

临时消息提示，支持四种类型、滑入动画、自动消失。

- 构造：`Toast::new(id: &str, message: &str, toast_type: ToastType) -> Self`
- 默认尺寸：320 x 48
- 默认时长：3 秒

链式方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `with_duration` | `(seconds: u64) -> Self` | 设置显示时长（秒） |

实例方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `is_expired` | `(&self) -> bool` | 是否已超时 |
| `dismiss` | `(&mut self)` | 立即消失（触发淡出动画） |
| `is_dismissed` | `(&self) -> bool` | 是否已完全消失 |
| `has_active_animations` | `(&self) -> bool` | 是否有活跃动画 |

- 公共字段：`base: ComponentBase`

枚举 `ToastType`：`Info`、`Success`、`Warning`、`Error`

ToastManager 管理器：

| 方法 | 签名 | 说明 |
|------|------|------|
| `ToastManager::new` | `() -> Self` | 创建管理器 |
| `show` | `(&mut self, message: &str, toast_type: ToastType)` | 显示提示 |
| `show_success` | `(&mut self, message: &str)` | 显示成功提示 |
| `show_error` | `(&mut self, message: &str)` | 显示错误提示 |
| `show_warning` | `(&mut self, message: &str)` | 显示警告提示 |
| `show_info` | `(&mut self, message: &str)` | 显示信息提示 |
| `update` | `(&mut self, dt: f32, events: &[Event])` | 更新所有 Toast |
| `render` | `(&mut self, renderer: &mut Renderer)` | 渲染所有 Toast |
| `layout` | `(&mut self, start_x: f32, start_y: f32, gap: f32)` | 布局排列 |
| `has_visible` | `(&self) -> bool` | 是否有可见 Toast |
| `has_active_animations` | `(&self) -> bool` | 是否有活跃动画 |
| `clear` | `(&mut self)` | 清除所有 Toast |

在 `App::run` 闭包中，`ToastManager` 由框架注入第二个参数：

```rust
use qingcheng_gui::prelude::*;

App::new("我的应用", 800, 600).run(|root, toast, _dialog, _toast_req| {
    toast.show_success("操作成功");
    toast.show_error("操作失败");
    toast.show_info("提示信息");
});
```

### Dialog 对话框

模态对话框，支持遮罩层、动画、自定义按钮、键盘操作。

- 构造：`Dialog::new(id: &str, title: &str, message: &str) -> Self`
- 默认尺寸：400 x 200
- 默认样式：`presets::qingcheng_card()`

链式方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `with_type` | `(dialog_type: DialogType) -> Self` | 设置对话框类型 |
| `with_buttons` | `(buttons: Vec<DialogButton>) -> Self` | 设置按钮列表 |
| `with_modal` | `(modal: bool) -> Self` | 设置是否模态 |
| `with_close_on_click_outside` | `(close: bool) -> Self` | 设置点击外部是否关闭 |
| `with_show_close_button` | `(show: bool) -> Self` | 设置是否显示关闭按钮 |
| `on_action` | `<F: Fn(&str) + 'static>(callback: F) -> Self` | 设置按钮动作回调 |
| `on_close` | `<F: Fn() + 'static>(callback: F) -> Self` | 设置关闭回调 |

实例方法：

| 方法 | 签名 | 说明 |
|------|------|------|
| `show` | `(&mut self)` | 显示对话框（触发入场动画） |
| `hide` | `(&mut self)` | 隐藏对话框（触发出场动画） |
| `is_visible` | `(&self) -> bool` | 是否可见 |

- 公共字段：`base: ComponentBase`
- 回调：`on_action`（按钮点击时触发，参数为按钮的 action 字符串）、`on_close`（关闭时触发）

枚举 `DialogType`：`Info`、`Success`、`Warning`、`Error`、`Confirm`、`Custom`

DialogButton 辅助结构：

| 方法 | 签名 | 说明 |
|------|------|------|
| `DialogButton::new` | `(label: &str, action: &str) -> Self` | 创建按钮 |
| `primary` | `(self) -> Self` | 标记为主按钮 |

DialogManager 管理器：

| 方法 | 签名 | 说明 |
|------|------|------|
| `DialogManager::new` | `() -> Self` | 创建管理器 |
| `show` | `(&mut self, dialog: Dialog)` | 显示对话框 |
| `show_info` | `(&mut self, title: &str, message: &str)` | 显示信息对话框 |
| `show_success` | `(&mut self, title: &str, message: &str)` | 显示成功对话框 |
| `show_warning` | `(&mut self, title: &str, message: &str)` | 显示警告对话框 |
| `show_error` | `(&mut self, title: &str, message: &str)` | 显示错误对话框 |
| `show_confirm` | `<F: Fn() + 'static>(&mut self, title: &str, message: &str, on_confirm: F)` | 显示确认对话框 |
| `update` | `(&mut self, dt: f32, events: &[Event]) -> Vec<Action>` | 更新所有对话框 |
| `render` | `(&mut self, renderer: &mut Renderer)` | 渲染所有对话框 |
| `has_visible_dialog` | `(&self) -> bool` | 是否有可见对话框 |
| `has_active_animations` | `(&self) -> bool` | 是否有活跃动画 |

```rust
use qingcheng_gui::prelude::*;

let mut dialog = Dialog::new("confirm_del", "确认删除", "确定要删除这条记录吗？此操作不可撤销。")
    .with_type(DialogType::Confirm)
    .on_action(|action| match action {
        "confirm" => println!("执行删除"),
        "cancel" => println!("取消删除"),
        _ => {}
    })
    .on_close(|| println!("对话框已关闭"));

dialog.show();
```

## 附录：完整示例

以下是一个综合使用多种组件的完整示例，展示如何在 `App::run` 闭包中组装组件树：

```rust
use qingcheng_gui::prelude::*;
use qingcheng_gui::presets;

fn main() {
    App::new("组件演示", 900, 700).run(|root, toast, _dialog, _toast_req| {
        root.set_layout(Layout::flex_col().gap(16.0).align(Align::Stretch));
        root.base.style = Style::default()
            .background(qingcheng::light::BG_PRIMARY)
            .padding(Padding::all(32.0));

        // 标题
        root.add_child(Box::new(
            Label::new("title", "清诚组件演示")
                .with_foreground(qingcheng::light::TEXT_PRIMARY)
                .with_text_size(24.0)
        ));

        // 按钮行
        let mut btn_row = Container::new("btn_row")
            .with_layout(Layout::flex_row().gap(12.0).align(Align::Center));
        let mut btn = Button::new("btn", "点击我")
            .on_click(move || println!("按钮被点击了"));
        btn.base.style = presets::qingcheng_flame();
        btn.base.size = Size::new(120.0, 40.0);
        btn_row.add_child(Box::new(btn));
        btn_row.add_child(Box::new(
            Badge::new("bd", "NEW").with_variant(BadgeVariant::Success).with_shape(BadgeShape::Pill)
        ));
        root.add_child(Box::new(btn_row));

        // 输入框
        let input = Input::new("input", "请输入内容")
            .on_change(|v| println!("输入: {}", v));
        root.add_child(Box::new(input));

        // 滑块
        let slider = Slider::new("slider")
            .range(0.0, 100.0)
            .step(1.0)
            .value(30.0)
            .on_change(|v| println!("滑块: {}", v));
        root.add_child(Box::new(slider));

        // 复选框
        root.add_child(Box::new(
            Checkbox::new("cb", "启用通知").checked(true)
                .on_toggle(|v| println!("通知: {}", v))
        ));

        // 下拉选择
        let select = Select::new("select", "请选择...")
            .with_options(vec![
                SelectOption::new("opt1", "选项一"),
                SelectOption::new("opt2", "选项二"),
            ])
            .on_change(|v| println!("选择: {}", v));
        root.add_child(Box::new(select));

        toast.show_info("组件演示已加载");
    });
}
```

> AI生成
