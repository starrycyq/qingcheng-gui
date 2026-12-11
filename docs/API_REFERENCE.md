# 清诚 GUI API 参考

> 本文按**源码当前实现**整理，覆盖 `qingcheng-gui` 的公开 API。
> 与代码不一致时以源码为准；组件清单可由 `cargo run -p qingcheng-cli --bin gen-manifest` 重新生成到 `docs/api-manifest.json`。

## 目录

1. [快速上手](#快速上手)
2. [crate 结构](#crate-结构)
3. [几何与布局](#几何与布局)
4. [颜色与样式](#颜色与样式)
5. [组件系统](#组件系统)
6. [内置组件（17 个）](#内置组件17-个)
7. [事件系统](#事件系统)
8. [动画](#动画)
9. [文本](#文本)
10. [渲染器](#渲染器)
11. [应用层](#应用层)
12. [运行时更新：AppHandle](#运行时更新apphandle)
13. [辅助模块](#辅助模块)
14. [常见陷阱](#常见陷阱)

---

## 快速上手

```rust
use qingcheng_gui::prelude::*;
use qingcheng_gui::presets::*;

fn main() {
    let app = App::new("我的应用", 800, 600);
    let ui = app.handle();      // 可选：拿运行时句柄（必须在 run 之前）

    app.run(move |root: &mut Container, toast: &mut ToastManager, _dialog: &mut DialogManager, _toast_req| {
        root.base.layout = Layout::flex_col().gap(12.0).align(Align::Stretch);

        let mut btn = Button::new("save", "保存");
        btn.base.style = qingcheng_flame();
        root.add_child(Box::new(btn));

        toast.show_success("界面已就绪");
    });
}
```

- `App::run` 的闭包**只在初始化时执行一次**，签名固定为
  `FnOnce(&mut Container, &mut ToastManager, &mut DialogManager, &Arc<Mutex<Option<(String, ToastType)>>>)`。
- 运行期改界面用 [`AppHandle`](#运行时更新apphandle)，不要试图在闭包外持有组件引用。

---

## crate 结构

| 模块 | 内容 |
|------|------|
| `framework` | `Component` trait、`ComponentBase`、`ComponentTree`、`Rect/Size/Padding/Margin`、`Style/Rgba/Border/Shadow`、`Layout/LayoutEngine`、`Event/Action`、`Animation/Easing`、`qingcheng` 色板 |
| `ui::widgets` | 17 个内置组件 + `ToastManager`、`DialogManager` |
| `renderer` | `Renderer`（OpenGL 绘制）、`FrameStats` |
| `text` | `TextRenderer`、`FontFamily`、`FontStyle`、`TextStyle`、`TextSpan`、`find_system_font` |
| `app` | `App`、`WindowConfig`、`request_toast`、`UserEvent` |
| `app_handle` | `AppHandle`、`DialogRequest` |
| `child_ops` | `request_add_child`、`request_remove_child`（运行时增删子组件） |
| `clipboard` / `file_dialog` / `i18n` | 剪贴板、文件对话框、简单国际化 |
| `prelude` | 上表常用类型的统一导出 |

---

## 几何与布局

### Rect

```rust
pub struct Rect { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }

Rect::new(x, y, w, h) -> Rect
rect.contains(px: f32, py: f32) -> bool
```

坐标原点在窗口**左上角**，单位是逻辑像素（已除以 DPI 缩放）。

### Size

```rust
pub struct Size { pub width: f32, pub height: f32 }
Size::new(width, height) -> Size
```

`size_hint()` 返回 `Size`：**某一维为 0 表示「由父容器决定」**（flex 下拉伸填满），非 0 才是固定值。

### Padding / Margin

```rust
pub struct Padding { pub left: f32, pub right: f32, pub top: f32, pub bottom: f32 }
Padding::all(v) / Padding::symmetric(h, v) / Padding::new(left, right, top, bottom)

pub struct Margin { pub left: f32, pub right: f32, pub top: f32, pub bottom: f32 }
```

### Layout

| 构造 | 说明 |
|------|------|
| `Layout::flex_row()` | 主轴水平，`align` 控制垂直对齐，`justify` 控制水平分布 |
| `Layout::flex_col()` | 主轴垂直，`align` 控制水平对齐，`justify` 控制垂直分布 |
| `Layout::grid(columns, rows)` | `rows = 0` 时按子组件数量自动推算 |
| `Layout::stack(align)` | 子组件层叠，按 `align` 对齐 |
| `Layout::absolute(x, y, w, h)` | 子组件按自身 `relative_rect` 定位 |

链式：`gap(f32)`（Flex 与 Grid 都生效）、`gap_xy(gx, gy)`（仅 Grid）、`align(Align)`、`justify(Justify)`、`wrap(bool)`。

`Direction`：`Horizontal` / `Vertical`；`Align`：`Start` / `Center` / `End` / `Stretch`；`Justify`：`Start` / `Center` / `End` / `SpaceBetween` / `SpaceAround`。

### LayoutEngine

| 方法 | 说明 |
|------|------|
| `compute_flex_layout_wrap(direction, align, justify, gap, wrap, container, sizes) -> Vec<Rect>` | 计算 flex 位置 |
| `compute_stack_layout(align, container, sizes) -> Vec<Rect>` | 计算层叠位置 |
| `compute_grid_layout(columns, rows, gap_x, gap_y, container, sizes) -> Vec<Rect>` | 计算网格位置 |
| `distribute_flex_sizes(direction, sizes, available_main, gap)` | 按 0/非 0 规则分配主轴尺寸 |

---

## 颜色与样式

### Rgba

```rust
pub struct Rgba { pub r: f32, pub g: f32, pub b: f32, pub a: f32 }

Rgba::new(r, g, b, a) -> Rgba
Rgba::from_hex("#FAF9F8") -> Rgba
rgba.to_array() -> [f32; 4]
rgba.with_alpha(a) / rgba.darken(amount) / rgba.lighten(amount)
```

常量：`Rgba::TRANSPARENT`、`Rgba::WHITE`、`Rgba::BLACK` 等。

### Border / Shadow

```rust
Border::new(width: f32, color: Rgba) ; Border::none()
Shadow { color, offset_x, offset_y, blur } ; Shadow::none()
```

### Style（框架层）

字段：`background`、`hover_background`、`active_background`、`disabled_background`、`foreground`、`border`、`hover_border`、`focus_border`、`shadow`、`hover_shadow`、`corner_radius`、`padding`、`margin`、`text_style`、`opacity`、`focus_ring`、`transition_duration`、`transition_easing`。

链式构建：

```rust
Style::default()
    .background(Rgba::WHITE)
    .foreground(qingcheng::light::TEXT_PRIMARY)
    .corner_radius(12.0)
    .padding(Padding::all(16.0))
    .border(Border::new(1.0, qingcheng::neutral::C200))
    .shadow(Shadow { color: Rgba::new(0.0, 0.0, 0.0, 0.08), offset_x: 0.0, offset_y: 4.0, blur: 12.0 })
```

状态色查询：`background_for_state(enabled, hovered, pressed)`、`border_for_state(hovered, focused)`、`shadow_for_state(hovered)`。

主题自动：`Style::default().auto_theme()` 标记后，render 时从当前主题解析颜色（`qingcheng::resolve_colors(&style, theme)`），切换主题后无需逐个 `update_style`。

### 预设（`qingcheng_gui::presets::*`）

| 预设 | 用途 |
|------|------|
| `qingcheng_flame()` / `qingcheng_growth()` / `qingcheng_brand()` | 主色按钮（火焰橙 / 生长绿 / 品牌蓝） |
| `qingcheng_ghost()` | 描边按钮 |
| `qingcheng_card()` | 卡片容器 |
| `qingcheng_input()` | 输入框 |
| `light_surface()` / `light_card()` / `light_input()` / `light_button_primary()` / `light_tag(color)` | 亮色语义样式 |
| `dark_surface()` / `dark_card()` / `dark_input()` / `dark_button_primary()` … | 暗色语义样式 |

另有一批通用样式：`Style::primary()`、`danger()`、`success()`、`warning()`、`ghost()`、`card()`、`input()`、`tag(color)`。

色板模块：`qingcheng::flame` / `growth` / `semantic` / `neutral::C0~C900`，以及角色化 `qingcheng::light::*`、`qingcheng::dark::*`（`BG_PRIMARY`、`TEXT_PRIMARY`、`TEXT_SECONDARY`、`TEXT_TERTIARY`、`BORDER_DEFAULT` 等）。

---

## 组件系统

### Component trait

| 方法 | 说明 |
|------|------|
| `id() -> &str` | 全局唯一 id（事件分发、`find_component` 靠它） |
| `rect() / set_rect(Rect)` | 绝对矩形；`set_rect` 会触发布局 |
| `relative_rect() / set_relative_rect(Rect)` | 相对父容器的矩形 |
| `update_absolute_rect(parent_x, parent_y)` | 父容器位置变化时重算绝对坐标 |
| `style() / set_style(Style)` | 样式读写（**整份覆盖**） |
| `layout() / set_layout(Layout)` | 布局读写（对容器有意义） |
| `size_hint() -> Size` | 布局引擎用它分配尺寸 |
| `set_text(&str) / set_value(&str)` | 动态改文本/输入值（默认 no-op，文本类组件覆盖） |
| `update(dt, &[Event]) -> Vec<Action>` | 每帧更新 + 广播事件处理 |
| `render(&Renderer)` | 绘制 |
| `handle_event(&Event) -> EventResult` | 单个事件处理 |
| `handle_event_bubbling(&Event) -> EventResult` | 先分发给子组件，再处理自身（默认实现） |
| `hit_test((x, y)) -> bool` | 命中测试（默认用 `rect`） |
| `has_active_animations() -> bool` | 返回 true 时保持 60fps 重绘 |
| `is_visible() / set_visible(bool)`、`is_enabled() / set_enabled(bool)` | 显示与启用 |
| `is_focusable() / set_focused(bool)` | Tab 焦点参与/状态（默认 false / no-op） |
| `children() / children_mut()`、`add_child(Box<dyn Component>)`、`remove_child(id)` | 子组件管理 |
| `on_children_changed()` | 子组件增删后回调（容器在此重排） |
| `scroll_to_child(id) -> bool` | 滚动容器专用（默认 false） |
| `set_viewport_height(f32)` | 传播可见高度（用于裁剪/虚拟列表） |
| `base_mut() -> &mut ComponentBase` | 访问公共字段 |

配套 trait：`Interactive`（`is_hovered` / `is_pressed` / `is_focused` / `on_hover` / `on_press` / `on_focus` / `on_click`）、`Stateful<T>`（`state` / `set_state` / `on_state_changed`）。

自定义组件可用宏 `impl_component_base!(我的组件 { ... })` 只实现差异方法。

### ComponentBase

字段：`id`、`rect`、`relative_rect`、`size`、`style`、`layout`、`visible`、`enabled`、`theme`、`opacity: Animation`、`scale: Animation`、`viewport_height`、`in_bubble`。

方法：`new(id)`、`with_rect`、`with_style`、`with_layout`、`with_size`、`update_animations(dt)`、`effective_opacity()`、`effective_rect()`（含 scale 变换）、`hit_test(pos)`。

### ComponentTree

| 方法 | 说明 |
|------|------|
| `new()`、`set_root(Box<dyn Component>)`、`root()` | 根组件 |
| `update(dt, &[Event]) -> Vec<Action>`、`render(&mut Renderer)` | 整树更新/渲染 |
| `dispatch_event(&Event) -> Vec<Action>` | 事件分发（命中分发 + 广播） |
| `find_component(id)`、`find_component_mut(id)` | 按 id 查找 |
| `focus(id) -> bool`、`focus_next()`、`focus_prev()`、`focused_id()` | 焦点管理（互斥） |
| `clear_focus() -> bool` | 清除焦点（点空白处时调用） |
| `focused_ime_rect() -> Option<Rect>` | 当前焦点组件的光标矩形（IME 候选窗定位） |
| `rebuild_focus_order()`、`refresh_layout()` | 增删组件后重建焦点序/重排 |
| `resize_root(w, h)`、`perform_layout()` | 根尺寸变更/手动布局 |
| `propagate_theme(Theme)` | 主题下发 |
| `has_active_animations()`、`debug_render(renderer, depth)` | 动画检测、调试绘制 |

---

## 内置组件（17 个）

通用约定：`new(...)` 必传唯一 id；`with_rect(x, y, w, h)` / `with_size(w, h)` 设尺寸；样式通过 `base.style` 或 builder 设置。
`with_rect` 在 flex 父容器下会同步 `base.size`，**宽或高传 0 表示「由布局决定」**。

### Button

```rust
Button::new(id: &str, text: &str)
    .with_style(Style) .with_rect(..) .with_size(..)
    .with_disabled(bool) .with_ripple(bool) .with_icon(&str)
    .on_click(impl Fn() + 'static)      // 按值消费 self，放在最后
Button::text() / set_text(String) / set_disabled(bool)
```
默认尺寸 120×40。`disabled` 时仍参与动画，但不响应交互。

### Label

```rust
Label::new(id: &str, text: &str)
    .with_foreground(Rgba) .with_text_size(f32) .with_text_align(TextAlign)
    .with_font_style(text::FontStyle) .with_line_height(f32)
    .with_max_lines(usize) .with_overflow(TextOverflow)   // Clip / Ellipsis / Wrap
    .with_decoration(TextDecoration) .with_text_shadow([f32; 4])
Label::text() / set_text(&str)
```
中文截断按字符边界处理，不会 panic。

### Input

```rust
Input::new(id: &str, placeholder: &str)
    .with_value(&str) .with_rect(..) .with_size(..)
    .on_change(impl Fn(&str) + 'static) .on_submit(impl Fn(&str) + 'static)
Input::value() / set_value(&str)
```
单行输入框。支持中文 IME（`ImeCommit` 通道）、光标闪烁、Tab 聚焦。
编辑能力：左右方向键、Home/End、Delete、点击定位光标、Shift+方向键 / 拖拽选字、Ctrl+A 全选、Ctrl+C 复制 / Ctrl+X 剪切 / Ctrl+V 粘贴（多行文本里换行/制表统一转空格）、选区高亮。长文本自动横向滚动保证光标可见。

### Checkbox

```rust
Checkbox::new(id: &str, label: &str)
    .checked(bool) .with_rect(..) .with_size(..) .on_toggle(impl Fn(bool) + 'static)
is_checked() / set_checked(bool)
```

### Slider

```rust
Slider::new(id: &str)
    .range(min, max) .step(f32) .value(f32) .with_rect(..) .with_size(..)
    .on_change(impl Fn(f32) + 'static)
get_value() / set_value(f32)
```
`range` 收到反序的 min/max 会自动交换。

### Select

```rust
Select::new(id: &str, placeholder: &str)
    .with_options(Vec<SelectOption>) .with_selected(usize) .with_rect(..) .with_size(..)
    .on_change(impl Fn(&str) + 'static)
selected_value() / selected_label()          // Option<&str>
SelectOption::new(value: &str, label: &str) ; .disabled()
```
下拉展开后支持滚轮、键盘上下移动，选中项自动滚入视野。

### Container

```rust
Container::new(id: &str)
    .with_layout(Layout) .with_rect(..) .with_style(Style)
    .clickable() .on_click(impl Fn() + 'static)
Container::child(id) / apply_layout()
```
容器是**布局原语**：默认透明背景、无圆角/阴影/内边距。卡片外观用 `qingcheng_card()` 等预设显式赋予。

### ScrollContainer

```rust
ScrollContainer::new(id: &str)
    .with_rect(..) .with_size(..) .with_layout(Layout)
set_content_size(w, h) / auto_content_size() / apply_layout()
scroll_to(x, y) / scroll_by(dx, dy) / scroll_offset() -> (f32, f32) / scroll_to_bottom()
scroll_to_child(id) -> bool
```
支持滚轮、拖拽滚动条、子组件被裁剪；`auto_content_size()` 遍历子组件算内容高度。Flex/Stack/Grid 布局跳过隐藏子组件。

### ListView

```rust
ListView::new(id: &str).with_row_height(f32)   // 默认 44
add_row(Box<dyn Component>) / apply_layout()
```
行高统一，`y = i × row_height`；`size_hint` 宽为 0（auto）、高为 `行数 × 行高`。
运行时增删行走 `request_add_child` / `request_remove_child`，框架自动重放布局。

### NavigationView

```rust
NavigationView::new(id: &str)
add_page(Box<dyn Component>) / select_page(usize) / active_index() -> usize
```
同一时刻只渲染/更新/分发事件给激活页；页面 rect 由它统一管理。
页面不在 `children` 里，`find_component` 进不到页面内部。

### Tabs

```rust
Tabs::new(id: &str)
    .with_tabs(Vec<TabItem>) .with_type(TabsType) .with_position(TabsPosition)
    .with_active(usize) .on_change(impl Fn(usize, &str) + 'static)
add_child(Box<dyn Component>)        // 每个 child 对应一个标签页
set_active(usize) / active_index() / active_tab_id()
```
`TabItem::new(id, label)`（可 `.with_icon` / `.with_badge` / `.disabled()`）。
`TabsType`：`Line`（默认，下划线指示器跟随文字宽度）/ `Card` / `Pill` / `Button`；
`TabsPosition`：`Top` / `Bottom` / `Left` / `Right`。非激活页收不到事件。

### Table

```rust
Table::new(id: &str, headers: Vec<&str>)
    .with_rows(Vec<Vec<&str>>) .with_row_height(f32) .with_cell_foreground(Rgba)
    .with_rect(..) .with_size(..)
    .on_select(impl Fn(Option<usize>) + 'static)
selected() -> Option<usize> / set_selected(Option<usize>)
content_height() -> f32
```
表头固定，通常套 `ScrollContainer` 滚动。点击数据行选中（橙色淡底高亮），点表头/空白取消选中。

### TextEditor

```rust
TextEditor::new(id: &str, text: &str)
    .with_size(w, h) .with_rect(..) .on_change(impl Fn(String) + 'static)
text() -> String / set_text(&str)
undo() -> bool / redo() -> bool / can_undo() -> bool / can_redo() -> bool
preedit() -> &str
```
多行编辑：光标/选区按字符计、行尾可落光标、自动滚动跟随光标。

- 快捷键：Ctrl+C/V/A/X 与 Windows 一致；Ctrl+Z 撤销、Ctrl+Shift+Z 或 Ctrl+Y 重做；Esc 放弃正在组合的输入。
- 撤销栈最多 100 步；同类连续输入/退格在 0.8 秒内合并为一步，粘贴、删选区、IME 提交各算一步；`set_text()` 属于程序侧覆盖，会清空撤销栈。
- IME 预编辑：候选状态的文字只通过 `Event::ImePreedit` 进入 `preedit()`，不写入正文、光标不动；渲染为淡底 + 下划线 + 末尾光标，`Event::ImeCommit` 提交后才插入正文并成为一次可撤销编辑；失焦时清空。

### Toast / ToastManager

```rust
Toast::new(id: &str, message: &str, toast_type: ToastType)   // 由 ToastManager 托管更常见
Toast::with_duration(seconds: u64) / dismiss() / is_dismissed()

ToastManager::new()
    .show(message, ToastType) / show_info / show_success / show_warning / show_error
    .update(dt, events) / render(renderer) / layout(start_x, start_y, gap)
    .has_visible() / has_active_animations() / clear()
```
`ToastType`：`Info` / `Success` / `Warning` / `Error`。

### Dialog / DialogManager

```rust
Dialog::new(id: &str, title: &str, message: &str)
    .with_type(DialogType) .with_buttons(Vec<DialogButton>)
    .with_modal(bool) .with_close_on_click_outside(bool) .with_show_close_button(bool)
    .with_window_size(width, height)
    .on_action(impl Fn(&str) + 'static) .on_close(impl Fn() + 'static)
show() / hide() / is_visible() / is_modal() / contains_point(x, y)

DialogButton::new(label: &str, action: &str) ; .primary()
DialogManager::new()
    .show(Dialog) / show_info / show_success / show_warning / show_error
    .show_confirm(title, message, impl Fn())
    .update(dt, events) / render(renderer) / has_visible_dialog() / has_active_animations()
    .is_modal_active() / hit_test(x, y)
```
模态语义：任一可见且 `modal = true` 的对话框存在时，`App` 在分发前拦截鼠标、键盘、字符与 IME 事件——点击只命中对话框本身（点遮罩不会穿透到底层组件），Tab 焦点循环、Esc 关闭都只作用于对话框；非模态对话框只响应落在自身矩形内的点击，不阻断组件树。
`DialogType`：`Info` / `Success` / `Warning` / `Error` / `Confirm` / `Custom`（前五类会按类型自动配默认按钮）。

### Badge

```rust
Badge::new(id: &str, text: &str)
    .with_variant(BadgeVariant) .with_shape(BadgeShape)
Badge::dot(id)                       // 纯圆点
```
`BadgeVariant`：`Default` / `Primary` / `Success` / `Warning` / `Error` / `Info`；
`BadgeShape`：`Rounded` / `Pill` / `Dot`。

### Image

```rust
Image::from_file(path: &str)
Image::from_bytes(data: &[u8], name: &str)
    .with_fit(ImageFit) .with_rect(..) .with_size(..)
```
`ImageFit` 控制拉伸/等比等填充方式。

---

## 事件系统

### Event

| 变体 | 分发方式 |
|------|----------|
| `MouseMove { x, y }` | 广播（hover 检测） |
| `MouseDown { x, y, button }` | hit-test 精确分发 |
| `MouseUp { x, y, button }` | hit-test 精确分发 |
| `PointerRelease` | 广播（每次 MouseUp 后 + 失焦时兜底复位拖拽态） |
| `MouseScroll { dx, dy, x, y }` | 广播 |
| `KeyDown { key, modifiers }` / `KeyUp { key, modifiers }` | 广播 |
| `CharInput { ch }` / `ImePreedit { text }` / `ImeCommit { text }` / `ImeDisabled` | 广播 |
| `FocusIn` / `FocusOut` | 广播 |
| `FileDrop { path: String }` | 广播 |
| `WindowResize { width, height }` | 广播 |

`MouseButton`：`Left` / `Right` / `Middle`。
`Modifiers { shift, ctrl, alt, meta }`（`#[derive(Default)]`，按需置位）。
`Event` 辅助方法：`position()`、`is_mouse_event()`、`is_keyboard_event()`、`is_move_event()`、`is_press_event()`、`is_release_event()`、`is_broadcast()`。

### Action

`Clicked { component_id }`、`Toggled { component_id, state }`、`ValueChanged { component_id, value: f32 }`、`TextChanged { component_id, text }`、`SelectionChanged { component_id, index }`、`OpenModal { component_id }`、`CloseModal`、`ShowToast { text, color }`、`RequestFocus { component_id }`、`Custom { name, data: Vec<u8> }`。

### EventResult

`EventResult::none()` / `handled()` / `with_actions(vec) `；链式 `.bubble_stop()`、`.prevent_default()`。

---

## 动画

```rust
let mut anim = Animation::new(0.0)   // 初始值
    .duration(0.3)                    // 秒
    .easing(Easing::EaseOutCubic)
    .delay(0.0)
    .loop_count(1)                    // 或 .infinite_loop()
    .yoyo();
anim.set_target(1.0);                 // 起点自动取当前值
anim.update(dt);
anim.value();                         // 当前值
anim.is_active() / is_done() / progress() / reset(v) / pause() / resume() / cancel()
```

`Easing`：`Linear`、`EaseInQuad`/`EaseOutQuad`/`EaseInOutQuad`、`EaseInCubic`/`EaseOutCubic`/`EaseInOutCubic`、`EaseInQuart`/`EaseOutQuart`/`EaseInOutQuart`、`EaseInBack`/`EaseOutBack`/`EaseInOutBack`、`EaseOutElastic`、`EaseOutBounce`、`CubicBezier(x1, y1, x2, y2)`、`Spring(tension, friction)`。

持续动画（倒计时、光标闪烁）让组件的 `has_active_animations()` 返回 true，界面就会保持 60fps。

---

## 文本

### FontFamily / FontStyle

```rust
FontFamily::from_single_file(path) -> Result<Self, String>
FontFamily::from_bytes(bytes) -> Result<Self, String>
FontFamily::from_files(...)

FontStyle { Regular, Bold, Italic }    // 简写：text::FontStyle::Bold
find_system_font() -> Option<String>   // 自动探测中文字体
find_bold_font(regular: &str) -> Option<String>
```

### text::TextStyle（渲染层）

字段：`size: f32`、`color: [f32; 4]`、`font_style: FontStyle`、`shadow: Option<Shadow>`、`outline: Option<Outline>`、`glow: Option<Glow>`、`gradient: Option<Gradient>`、`letter_spacing: f32`、`line_height: f32`（倍率）、`underline: bool`、`underline_color: [f32; 4]`。
框架层 `TextAlign` / `TextDecoration` 用于 Label；`GradientDirection` + `rainbow_gradient()` 支持渐变。

### TextRenderer

```rust
TextRenderer::new(gl: Rc<Context>)
TextRenderer::with_font_path(gl, path)
measure_text(text, size, key, font_style, letter_spacing) -> (f32, f32)
render_text(text, x, y, &TextStyle, resolution)
render_multiline_text(...) / render_rich_text(spans, x, y, resolution)
register_font_family(name, FontFamily) / set_default_font(name)
set_scale_factor(scale) / update_time(dt)
```

`TextSpan::new(text, style)` + `.with_color()` / `.with_size()` / `.with_style()` / `.with_shadow()` / `.with_outline()` 用于富文本。

---

## 渲染器

```rust
Renderer::new(gl: Context)              // 用内置字体
Renderer::with_font(gl, font_path)

begin_frame(physical_w, physical_h, logical_w, logical_h, clear_color)
end_frame()

draw_rect(x, y, w, h, color)
draw_rounded_rect(x, y, w, h, radius, color)          // SDF 抗锯齿
draw_rounded_rect_border(x, y, w, h, radius, thickness, color)
draw_circle(cx, cy, r, color)
draw_line(x1, y1, x2, y2, width, color)
draw_shadow(x, y, w, h, radius, color, blur, offset_y)
draw_image(...)
draw_text(text, x, y, &text_style)
draw_rich_text(spans, x, y)

push_clip(x, y, w, h) / pop_clip()      // 逻辑像素、左上原点
set_scale_factor(scale) / resolution() / scale_factor()
stats() -> &FrameStats                  // fps / frame_time_ms / vertex_count / text_command_count
toggle_debug_mode() / is_debug_mode() / draw_debug_rect(...) / draw_debug_grid(size)
dump_framebuffer_png(path)              // 把当前帧缓冲导出为 PNG（无显示环境下验证渲染）
```

调试导出也可以不动代码：设置环境变量 `QINGCHENG_DUMP=<png 路径>`，运行时会导出指定帧
（`QINGCHENG_DUMP_FRAME` 指定帧号，默认第 2 帧）。

绘制顺序约定：批量几何（普通矩形/线条）先提交，SDF 圆角/阴影/图片/文字按调用顺序即时绘制，文字统一在 `end_frame` 最后绘制。

---

## 应用层

### App

```rust
App::new(title: &str, width: u32, height: u32)
    .background([f32; 4])            // 清屏色
    .font(path)                       // 指定字体文件
    .with_theme(Theme)                // Light / Dark
    .show_fps(bool)                   // 标题栏显示 FPS（默认关）
    .with_secondary(title, w, h, build_ui)   // 次窗口
App::handle() -> AppHandle            // 必须在 run 之前调用
App::run(FnOnce(&mut Container, &mut ToastManager, &mut DialogManager, &Arc<Mutex<Option<(String, ToastType)>>>))
```

`WindowConfig` 字段：`title`、`width`、`height`、`background`、`font_path`、`resizable`、`show_fps_in_title`、`theme`。

### request_toast

```rust
request_toast(Arc<Mutex<Option<(String, ToastType)>>>, message: String, toast_type: ToastType)
```
在 `'static` 回调里触发 toast 的旧式写法；新代码可直接用 `AppHandle::toast`。

---

## 运行时更新：AppHandle

`App::run` 会消费 `App` 并阻塞在事件循环里，运行时状态私有。`AppHandle` 是运行期唯一入口：

```rust
let app = App::new("计数器", 480, 240);
let ui = app.handle();               // 取句柄（可克隆、Send + Sync）

app.run(move |root, _toast, _dialog, _toast_req| {
    let ui_click = ui.clone();
    let btn = Button::new("inc", "+1")
        .with_rect(20.0, 20.0, 120.0, 40.0)
        .on_click(move || ui_click.set_text("count", "已点击"));
    root.add_child(Box::new(btn));
    root.add_child(Box::new(Label::new("count", "0").with_rect(20.0, 80.0, 120.0, 30.0)));
});
```

| 方法 | 说明 |
|------|------|
| `set_text(id, text)` | 改文本（Label / Button / Input / TextEditor / Badge 生效） |
| `set_value(id, value)` | 改输入值（Input 生效） |
| `set_style(id, Style)` | 整份替换样式 |
| `update_style(id, impl FnOnce(&mut Style) + Send)` | 局部改样式（保留字号等未改字段） |
| `set_visible(id, bool)` / `set_enabled(id, bool)` | 显示/启用 |
| `set_rect(id, Rect)` | 改位置尺寸 |
| `add_child(parent_id, impl FnOnce() -> Box<dyn Component> + Send)` | 加子组件（工厂在 UI 线程执行） |
| `remove_child(parent_id, child_id)` | 删直接子组件 |
| `remove_descendant(parent_id, child_id)` | 递归删后代组件（不用管在树的哪一层） |
| `scroll_to_child(scroll_id, child_id)` | 滚动到子组件 |
| `set_theme(Theme)` / `theme()` | 切换/读取主题 |
| `toast(message, ToastType)` | 弹提示 |
| `show_dialog(title, message, DialogType)` | 弹提示对话框（无按钮回调） |
| `request_redraw()` | 主动触发重绘（会唤醒 Wait 中的事件循环） |
| `quit()` | 退出应用 |

语义要点：

- 所有方法只**排队**，框架在下一帧 `update` 阶段统一应用，组件树只在 UI 线程被修改。
- 句柄可丢给后台线程：线程里 `set_text` / `toast` / `request_redraw` 会通过 winit 用户事件唤醒事件循环。
- 命令找不到对应 id 时静默忽略（不 panic）。

---

## 辅助模块

### child_ops

```rust
request_add_child(parent_id: String, child: Box<dyn Component>)
request_remove_child(parent_id: String, child_id: String)
```
在事件回调里排队增删子组件；框架下一帧处理并自动重排布局、重建焦点序。

### clipboard

```rust
set_text(text: &str) -> bool
get_text() -> Option<String>
```
Windows 走 Win32 FFI，其他平台返回 false/None。

### file_dialog

```rust
open_file(...) -> Option<PathBuf>
save_file(...) -> Option<PathBuf>
pick_directory(start_dir: Option<&str>, title: Option<&str>) -> Option<PathBuf>
```

### i18n

```rust
set_locale(locale: &str)          // 如 "zh-CN" / "en"
current_locale() -> String
tr(key: &str) -> String
register_translations(locale, HashMap<&'static str, &'static str>)
```

---

## 常见陷阱

1. **`with_rect` 在 flex 布局里**：位置由布局决定，`x/y` 会被覆盖；`w/h` 会同步到 `size`，传 0 表示「由布局决定」。
2. **`set_style` 是整份覆盖**：只改颜色时用 `Style` 克隆后改字段，或 `AppHandle::update_style`，否则字号/圆角会被重置成默认值。
3. **并排交互控件必须给固定宽度**：hit-test 按「后添加在上」逆序命中，宽组件会盖住旁边的小组件。
4. **`App::run` 闭包只执行一次**：不要在闭包里「每帧刷新」，运行期更新走 `AppHandle`。
5. **id 必须全局唯一**：事件分发与 `find_component` 都按 id 查找，重名会导致改错组件。
6. **回调捕获引用无效**：回调用 `move` + `Arc<Mutex<_>>` 持有外部状态。
7. **`Tabs` / `NavigationView` 的非激活页**：不渲染、不接收事件；要改里面的控件得先切到该页。

> AI生成
