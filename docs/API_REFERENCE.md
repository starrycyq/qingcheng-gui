# GUI Framework API 参考文档

## 概述

这是一个基于 OpenGL 的 Rust GUI 框架，采用清诚（Qingcheng）设计系统，提供高性能、现代化的用户界面组件。

---

## 目录

1. [核心类型与结构](#核心类型与结构)
2. [组件系统](#组件系统)
3. [样式系统](#样式系统)
4. [文本渲染](#文本渲染)
5. [布局系统](#布局系统)
6. [动画系统](#动画系统)
7. [事件系统](#事件系统)
8. [渲染器](#渲染器)

---

## 核心类型与结构

### Rect

矩形区域定义，用于组件的位置和大小。

```rust
pub struct Rect {
    pub x: f32,  // 左上角 X 坐标
    pub y: f32,  // 左上角 Y 坐标
    pub w: f32,  // 宽度
    pub h: f32,  // 高度
}
```

**方法：**
- `new(x, y, w, h) -> Rect` - 创建新矩形
- `contains(x, y) -> bool` - 检查点是否在矩形内
- `center() -> (f32, f32)` - 获取中心点坐标
- `intersects(other: &Rect) -> bool` - 检查是否与另一个矩形相交

### Padding

内边距定义。

```rust
pub struct Padding {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}
```

**方法：**
- `new(left, right, top, bottom) -> Padding` - 创建新内边距
- `uniform(value: f32) -> Padding` - 创建统一内边距
- `horizontal(value: f32) -> Padding` - 创建水平内边距
- `vertical(value: f32) -> Padding` - 创建垂直内边距

### Rgba

RGBA 颜色表示。

```rust
pub struct Rgba {
    pub r: f32,  // 红色通道 (0.0 - 1.0)
    pub g: f32,  // 绿色通道 (0.0 - 1.0)
    pub b: f32,  // 蓝色通道 (0.0 - 1.0)
    pub a: f32,  // 透明度 (0.0 - 1.0)
}
```

**方法：**
- `new(r, g, b, a) -> Rgba` - 创建新颜色
- `from_u8(r, g, b, a) -> Rgba` - 从 0-255 值创建
- `from_hex(hex: &str) -> Rgba` - 从十六进制字符串创建
- `lighten(amount: f32) -> Rgba` - 变亮
- `darken(amount: f32) -> Rgba` - 变暗
- `with_alpha(a: f32) -> Rgba` - 修改透明度
- `to_array() -> [f32; 4]` - 转换为数组

---

## 组件系统

### Component Trait

所有 UI 组件的基础 trait。

```rust
pub trait Component {
    fn id(&self) -> &str;
    fn rect(&self) -> Rect;
    fn set_rect(&mut self, rect: Rect);
    fn style(&self) -> &Style;
    fn set_style(&mut self, style: Style);
    fn render(&self, renderer: &mut Renderer);
    fn handle_event(&mut self, event: &Event) -> Vec<Event>;
    fn children(&self) -> &[Box<dyn Component>];
    fn children_mut(&mut self) -> &mut [Box<dyn Component>];
    fn add_child(&mut self, child: Box<dyn Component>);
    fn remove_child(&mut self, id: &str) -> Option<Box<dyn Component>>;
    fn find_child(&self, id: &str) -> Option<&dyn Component>;
    fn find_child_mut(&mut self, id: &str) -> Option<&mut dyn Component>;
    fn opacity(&self) -> f32;
    fn set_opacity(&mut self, opacity: f32);
    fn visible(&self) -> bool;
    fn set_visible(&mut self, visible: bool);
    fn enabled(&self) -> bool;
    fn set_enabled(&mut self, enabled: bool);
    fn hit_test(&self, pos: (f32, f32)) -> bool;
}
```

### ComponentBase

组件的基础实现，包含通用属性和方法。

```rust
pub struct ComponentBase {
    pub id: String,
    pub rect: Rect,
    pub style: Style,
    pub opacity: f32,
    pub visible: bool,
    pub enabled: bool,
    pub hovered: bool,
    pub pressed: bool,
    pub focused: bool,
}
```

---

## 内置组件

### Button

按钮组件。

```rust
pub struct Button {
    base: ComponentBase,
    text: String,
    on_click: Option<Box<dyn Fn()>>,
}
```

**构造方法：**
- `new(id: &str, text: &str) -> Button` - 创建按钮

**链式方法：**
- `with_rect(x, y, w, h) -> Self` - 设置位置和大小
- `with_style(style: Style) -> Self` - 设置样式
- `on_click<F>(callback: F) -> Self` - 设置点击回调

**示例：**
```rust
let mut btn = Button::new("my_btn", "点击我")
    .with_rect(100.0, 100.0, 120.0, 40.0)
    .on_click(|| println!("按钮被点击！"));
btn.base.style = framework::style::presets::qingcheng_flame();
```

### Label

文本标签组件。

```rust
pub struct Label {
    base: ComponentBase,
    text: String,
}
```

**构造方法：**
- `new(id: &str, text: &str) -> Label`

**链式方法：**
- `with_rect(x, y, w, h) -> Self`
- `with_style(style: Style) -> Self`

### Input

输入框组件。

```rust
pub struct Input {
    base: ComponentBase,
    value: String,
    placeholder: String,
    focused: bool,
    cursor_position: usize,
}
```

**构造方法：**
- `new(id: &str, placeholder: &str) -> Input`

**方法：**
- `value(&self) -> &str` - 获取当前值
- `set_value(&mut self, value: &str)` - 设置值
- `clear(&mut self)` - 清空输入

### Container

容器组件，用于组合其他组件。

```rust
pub struct Container {
    base: ComponentBase,
    children: Vec<Box<dyn Component>>,
}
```

**构造方法：**
- `new(id: &str) -> Container`

### Checkbox

复选框组件。

```rust
pub struct Checkbox {
    base: ComponentBase,
    checked: bool,
    label: String,
}
```

**构造方法：**
- `new(id: &str, label: &str) -> Checkbox`

### Slider

滑块组件。

```rust
pub struct Slider {
    base: ComponentBase,
    value: f32,      // 0.0 - 1.0
    min: f32,
    max: f32,
}
```

**构造方法：**
- `new(id: &str) -> Slider`

**方法：**
- `value(&self) -> f32` - 获取当前值
- `set_value(&mut self, value: f32)` - 设置值

### Badge

徽章/标签组件。

```rust
pub struct Badge {
    base: ComponentBase,
    text: String,
}
```

### Select

下拉选择框组件。

```rust
pub struct Select {
    base: ComponentBase,
    options: Vec<String>,
    selected: usize,
    open: bool,
}
```

### Tabs

标签页组件。

```rust
pub struct Tabs {
    base: ComponentBase,
    tabs: Vec<String>,
    active_tab: usize,
    tabs_type: TabsType,      // Line, Card, Pill, Button
    position: TabsPosition,   // Top, Left, Right, Bottom
    children: Vec<Box<dyn Component>>,
}
```

### Dialog

对话框组件。

```rust
pub struct Dialog {
    base: ComponentBase,
    title: String,
    message: String,
    dialog_type: DialogType,  // Info, Warning, Error, Confirm, Custom
    modal: bool,
}
```

### Toast

轻提示组件。

```rust
pub struct Toast {
    base: ComponentBase,
    message: String,
    toast_type: ToastType,    // Info, Success, Warning, Error
    duration: f32,            // 显示时长（秒）
}
```

---

## 样式系统

### Style

组件样式定义。

```rust
pub struct Style {
    pub background: Rgba,
    pub foreground: Rgba,
    pub border: Border,
    pub corner_radius: f32,
    pub padding: Padding,
    pub margin: Margin,
    pub shadow: Option<Shadow>,
    pub font_size: f32,
    pub font_family: String,
    pub opacity: f32,
}
```

### Border

边框样式。

```rust
pub struct Border {
    pub width: f32,
    pub color: Rgba,
    pub style: BorderStyle,  // Solid, Dashed, Dotted
}
```

### Shadow

阴影效果。

```rust
pub struct Shadow {
    pub offset_x: f32,
    pub offset_y: f32,
    pub blur: f32,
    pub color: Rgba,
}
```

### 预设样式

清诚设计系统提供的预设样式：

```rust
// 在 framework::style::presets 模块中

qingcheng_flame()     // 火焰主题 - 橙红色系
qingcheng_growth()    // 生长主题 - 绿色系
qingcheng_ocean()     // 海洋主题 - 蓝色系
qingcheng_ghost()     // 幽灵主题 - 透明背景
qingcheng_card()      // 卡片样式
qingcheng_input()     // 输入框样式
qingcheng_button()    // 按钮样式
```

**使用示例：**
```rust
use gui_framework::framework::style::presets;

let mut btn = Button::new("btn", "按钮");
btn.base.style = presets::qingcheng_flame();
```

---

## 文本渲染

### TextRenderer

文本渲染器，负责所有文本的绘制。

```rust
pub struct TextRenderer {
    // 内部实现...
}
```

**方法：**
- `render_text(text: &str, x, y, style, resolution)` - 渲染单行文本
- `render_multiline_text(text, x, y, max_width, style, resolution)` - 渲染多行文本
- `render_rich_text(spans, x, y, resolution)` - 渲染富文本
- `measure_text(text, style) -> (f32, f32)` - 测量文本尺寸
- `fit_text_size(text, max_width, max_size, font_family, font_style) -> f32` - 自适应字体大小
- `register_font_family(name, family)` - 注册字体族
- `set_default_font(name)` - 设置默认字体

### TextStyle

文本样式。

```rust
pub struct TextStyle {
    pub size: f32,
    pub color: [f32; 4],
    pub font_style: FontStyle,      // Regular, Bold, Italic, BoldItalic
    pub shadow: Option<Shadow>,
    pub outline: Option<Outline>,
    pub letter_spacing: f32,
    pub line_height: f32,
    pub underline: bool,
    pub underline_color: [f32; 4],
    pub glow: Option<Glow>,
    pub gradient: Option<Gradient>,
    pub animation: Option<TextAnimation>,
}
```

### FontStyle

字体样式枚举。

```rust
pub enum FontStyle {
    Regular,
    Bold,
    Italic,
    BoldItalic,
}
```

### FontFamily

字体族，包含不同样式的字体。

```rust
pub struct FontFamily {
    pub regular: Font,
    pub bold: Option<Font>,
    pub italic: Option<Font>,
    pub bold_italic: Option<Font>,
}
```

### 文本特效

#### 阴影 (Shadow)

```rust
pub struct Shadow {
    pub offset_x: f32,
    pub offset_y: f32,
    pub blur: f32,
    pub color: [f32; 4],
}
```

#### 描边 (Outline)

```rust
pub struct Outline {
    pub width: f32,
    pub color: [f32; 4],
}
```

#### 发光 (Glow)

```rust
pub struct Glow {
    pub radius: f32,
    pub color: [f32; 4],
    pub intensity: f32,
}
```

#### 渐变 (Gradient)

```rust
pub struct Gradient {
    pub colors: Vec<([f32; 4], f32)>,  // (颜色, 位置 0.0-1.0)
    pub direction: GradientDirection,   // Horizontal, Vertical, Diagonal
}
```

#### 动画 (TextAnimation)

```rust
pub enum TextAnimation {
    Typewriter { speed: f32 },
    Blink { interval: f32 },
    Wave { amplitude: f32, frequency: f32 },
    Tilt { angle: f32 },
}
```

**文本渲染示例：**
```rust
use gui_framework::text::{TextStyle, FontStyle, Shadow};

let style = TextStyle {
    size: 16.0,
    color: [1.0, 1.0, 1.0, 1.0],
    font_style: FontStyle::Regular,
    shadow: Some(Shadow {
        offset_x: 2.0,
        offset_y: 2.0,
        blur: 4.0,
        color: [0.0, 0.0, 0.0, 0.5],
    }),
    ..Default::default()
};

renderer.text_renderer().render_text(
    "Hello World",
    100.0, 100.0,
    &style,
    (800.0, 600.0)
);
```

---

## 布局系统

### LayoutEngine

布局引擎，负责组件的自动排列。

```rust
pub struct LayoutEngine {
    // 内部实现...
}
```

**方法：**
- `calculate_layout(components, container_rect)` - 计算布局
- `apply_layout(components)` - 应用计算好的布局

### FlexLayout

弹性布局。

```rust
pub struct FlexLayout {
    pub direction: FlexDirection,      // Row, Column
    pub justify: JustifyContent,       // Start, Center, End, SpaceBetween, SpaceAround, SpaceEvenly
    pub align: AlignItems,             // Start, Center, End, Stretch
    pub wrap: bool,
    pub gap: f32,
}
```

### GridLayout

网格布局。

```rust
pub struct GridLayout {
    pub columns: usize,
    pub rows: usize,
    pub column_gap: f32,
    pub row_gap: f32,
}
```

---

## 动画系统

### Animation

动画定义。

```rust
pub struct Animation {
    pub property: AnimatedProperty,
    pub from: f32,
    pub to: f32,
    pub duration: f32,
    pub easing: Easing,
    pub delay: f32,
}
```

### AnimatedProperty

可动画属性。

```rust
pub enum AnimatedProperty {
    Opacity,
    PositionX,
    PositionY,
    Scale,
    Rotation,
    Width,
    Height,
    BackgroundColor,
}
```

### Easing

缓动函数。

```rust
pub enum Easing {
    Linear,
    EaseIn,
    EaseOut,
    EaseInOut,
    Elastic,
    Bounce,
    CubicBezier(f32, f32, f32, f32),
}
```

### AnimationController

动画控制器。

```rust
pub struct AnimationController {
    animations: Vec<Animation>,
    current_time: f32,
}
```

**方法：**
- `add(animation)` - 添加动画
- `update(delta_time)` - 更新动画
- `is_running() -> bool` - 检查是否有动画在运行
- `value(property) -> f32` - 获取当前属性值

**动画示例：**
```rust
use gui_framework::framework::animation::{Animation, AnimatedProperty, Easing};

let fade_in = Animation {
    property: AnimatedProperty::Opacity,
    from: 0.0,
    to: 1.0,
    duration: 0.3,
    easing: Easing::EaseOut,
    delay: 0.0,
};

component.base.animation_controller.add(fade_in);
```

---

## 事件系统

### Event

UI 事件枚举。

```rust
pub enum Event {
    // 鼠标事件
    MouseMove { x: f32, y: f32 },
    MouseDown { x: f32, y: f32, button: MouseButton },
    MouseUp { x: f32, y: f32, button: MouseButton },
    MouseEnter,
    MouseLeave,
    MouseWheel { delta_x: f32, delta_y: f32 },
    
    // 键盘事件
    KeyDown { key: KeyCode, modifiers: Modifiers },
    KeyUp { key: KeyCode, modifiers: Modifiers },
    CharInput { char: char },
    
    // 焦点事件
    FocusIn,
    FocusOut,
    
    // 组件事件
    Click,
    Press,
    Release,
    ValueChanged { value: String },
    TextChanged { text: String },
    SelectionChanged { start: usize, end: usize },
    
    // 窗口事件
    Resize { width: f32, height: f32 },
    
    // 自定义事件
    Custom { name: String, data: Box<dyn Any> },
}
```

### EventHandler

事件处理器 trait。

```rust
pub trait EventHandler {
    fn handle_event(&mut self, event: &Event) -> Vec<Event>;
    fn wants_event(&self, event: &Event) -> bool;
}
```

### EventBus

事件总线，用于组件间通信。

```rust
pub struct EventBus {
    listeners: HashMap<String, Vec<Box<dyn Fn(&Event)>>>,
}
```

**方法：**
- `subscribe(event_type, callback)` - 订阅事件
- `emit(event)` - 触发事件
- `unsubscribe(event_type, callback_id)` - 取消订阅

---

## 渲染器

### Renderer

OpenGL 渲染器。

```rust
pub struct Renderer {
    gl: Rc<Context>,
    text_renderer: TextRenderer,
    // ...
}
```

**方法：**

#### 基础绘制
- `clear(color: [f32; 4])` - 清空画布
- `set_viewport(x, y, w, h)` - 设置视口

#### 矩形绘制
- `draw_rect(x, y, w, h, color)` - 绘制矩形
- `draw_rounded_rect(x, y, w, h, r, color)` - 绘制圆角矩形
- `draw_rounded_rect_border(x, y, w, h, r, thickness, color)` - 绘制圆角矩形边框

#### 圆形绘制
- `draw_circle(cx, cy, r, color)` - 绘制圆形
- `draw_circle_border(cx, cy, r, thickness, color)` - 绘制圆形边框

#### 线条绘制
- `draw_line(x1, y1, x2, y2, thickness, color)` - 绘制线条

#### 三角形绘制
- `draw_triangle(x1, y1, x2, y2, x3, y3, color)` - 绘制三角形

#### 文本绘制
- `text_renderer() -> &TextRenderer` - 获取文本渲染器

#### 高级绘制
- `draw_shadow(x, y, w, h, r, shadow)` - 绘制阴影
- `draw_gradient_rect(x, y, w, h, gradient)` - 绘制渐变矩形

**渲染示例：**
```rust
// 清空背景
renderer.clear([0.1, 0.1, 0.15, 1.0]);

// 绘制圆角矩形
renderer.draw_rounded_rect(
    100.0, 100.0, 200.0, 50.0,  // x, y, w, h
    8.0,                        // 圆角半径
    [0.2, 0.4, 0.8, 1.0]        // 颜色
);

// 绘制边框
renderer.draw_rounded_rect_border(
    100.0, 100.0, 200.0, 50.0,
    8.0,                        // 圆角半径
    2.0,                        // 边框宽度
    [0.3, 0.5, 0.9, 1.0]        // 边框颜色
);

// 渲染文本
let text_renderer = renderer.text_renderer();
text_renderer.render_text(
    "Hello",
    120.0, 115.0,
    &text_style,
    (800.0, 600.0)
);
```

---

## 清诚设计系统 (Qingcheng Design System)

### 颜色系统

```rust
use gui_framework::framework::qingcheng;

// 主色调 - 火焰
qingcheng::flame::C500  // 主色
qingcheng::flame::C400  // 浅一点
qingcheng::flame::C600  // 深一点

// 中性色
qingcheng::neutral::C50   // 最浅
qingcheng::neutral::C500  // 中等
qingcheng::neutral::C950  // 最深

// 功能色
qingcheng::success::C500  // 成功
qingcheng::warning::C500  // 警告
qingcheng::error::C500    // 错误
qingcheng::info::C500     // 信息
```

### 间距系统

```rust
use gui_framework::framework::qingcheng::spacing;

spacing::XS  // 4px
spacing::S   // 8px
spacing::M   // 16px
spacing::L   // 24px
spacing::XL  // 32px
spacing::XXL // 48px
```

### 字体系统

```rust
use gui_framework::framework::qingcheng::typography;

typography::SIZE_XS   // 12px
typography::SIZE_S    // 14px
typography::SIZE_M    // 16px
typography::SIZE_L    // 20px
typography::SIZE_XL   // 24px
typography::SIZE_XXL  // 32px
```

---

## 工具函数

### 数学工具

```rust
use gui_framework::utils::math;

math::lerp(a, b, t) -> f32                    // 线性插值
math::clamp(value, min, max) -> f32           // 限制范围
math::map_range(value, from_min, from_max, to_min, to_max) -> f32  // 映射范围
math::smoothstep(edge0, edge1, x) -> f32      // 平滑步进
```

### 颜色工具

```rust
use gui_framework::utils::color;

color::hex_to_rgba(hex: &str) -> Rgba
color::rgba_to_hex(rgba: Rgba) -> String
color::blend(a: Rgba, b: Rgba) -> Rgba
color::contrast_ratio(a: Rgba, b: Rgba) -> f32
```

---

## 最佳实践

### 1. 组件创建模式

```rust
// 推荐：使用链式 API
let button = Button::new("btn", "点击")
    .with_rect(100.0, 100.0, 120.0, 40.0)
    .on_click(|| println!("clicked!"));

// 然后设置样式
let mut button = button;
button.base.style = presets::qingcheng_flame();
```

### 2. 事件处理模式

```rust
impl Component for MyComponent {
    fn handle_event(&mut self, event: &Event) -> Vec<Event> {
        let mut events = vec![];
        
        match event {
            Event::MouseDown { x, y, .. } => {
                if self.base.hit_test((*x, *y)) {
                    self.base.pressed = true;
                    events.push(Event::Press);
                }
            }
            Event::MouseUp { .. } => {
                if self.base.pressed {
                    self.base.pressed = false;
                    events.push(Event::Click);
                }
            }
            _ => {}
        }
        
        events
    }
}
```

### 3. 渲染模式

```rust
impl Component for MyComponent {
    fn render(&self, renderer: &mut Renderer) {
        let rect = self.base.rect;
        let style = &self.base.style;
        let opacity = self.base.effective_opacity();
        
        // 1. 绘制阴影（如果有）
        if let Some(shadow) = &style.shadow {
            renderer.draw_shadow(rect.x, rect.y, rect.w, rect.h, 
                               style.corner_radius, shadow);
        }
        
        // 2. 绘制背景
        let bg = style.background.with_alpha(opacity);
        renderer.draw_rounded_rect(
            rect.x, rect.y, rect.w, rect.h,
            style.corner_radius,
            bg.to_array()
        );
        
        // 3. 绘制边框
        if style.border.width > 0.0 {
            let border_color = style.border.color.with_alpha(opacity);
            renderer.draw_rounded_rect_border(
                rect.x, rect.y, rect.w, rect.h,
                style.corner_radius,
                style.border.width,
                border_color.to_array()
            );
        }
        
        // 4. 绘制内容...
    }
}
```

---

## 版本信息

- **版本**: 0.1.0
- **Rust 版本**: 1.70+
- **OpenGL 版本**: 3.3+
- **最后更新**: 2026-04-27

---

## 相关链接

- [架构设计文档](./ARCHITECTURE.md)
- [组件使用指南](./COMPONENT_GUIDE.md)
- [清诚设计系统](../design-system/README.md)
