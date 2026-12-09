# GUI Framework 架构设计文档

## 概述

本框架是一个基于 OpenGL 的高性能 Rust GUI 框架，采用组件化架构设计，遵循清诚（Qingcheng）设计系统规范。

---

## 设计目标

1. **高性能**: 基于 OpenGL 硬件加速，支持大量组件流畅渲染
2. **模块化**: 清晰的模块划分，易于扩展和维护
3. **类型安全**: 充分利用 Rust 的类型系统，编译时捕获错误
4. **原生体验**: 不依赖外部 UI 框架，完全自主实现
5. **现代化**: 支持圆角、阴影、动画等现代 UI 特性

---

## 整体架构

```
┌─────────────────────────────────────────────────────────────┐
│                        Application                          │
│                    (main.rs / examples)                     │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                    UI Components Layer                      │
│  ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐           │
│  │ Button  │ │  Input  │ │  Label  │ │  Tabs   │ ...       │
│  └─────────┘ └─────────┘ └─────────┘ └─────────┘           │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                     Framework Core                          │
│  ┌──────────────┐ ┌──────────────┐ ┌──────────────┐        │
│  │  Component   │ │    Style     │ │   Layout     │        │
│  │   System     │ │   System     │ │   Engine     │        │
│  └──────────────┘ └──────────────┘ └──────────────┘        │
│  ┌──────────────┐ ┌──────────────┐ ┌──────────────┐        │
│  │  Animation   │ │    Event     │ │  Qingcheng   │        │
│  │   System     │ │   System     │ │ Design System│        │
│  └──────────────┘ └──────────────┘ └──────────────┘        │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                      Rendering Layer                        │
│  ┌──────────────┐ ┌──────────────┐ ┌──────────────┐        │
│  │   Renderer   │ │TextRenderer  │ │   OpenGL     │        │
│  │   (Shapes)   │ │   (Fonts)    │ │   (glow)     │        │
│  └──────────────┘ └──────────────┘ └──────────────┘        │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                      Platform Layer                         │
│  ┌──────────────┐ ┌──────────────┐ ┌──────────────┐        │
│  │    winit     │ │   glutin     │ │    glow      │        │
│  │Window/Events │ │OpenGL Context│ │ OpenGL Bind  │        │
│  └──────────────┘ └──────────────┘ └──────────────┘        │
└─────────────────────────────────────────────────────────────┘
```

---

## 模块详解

### 1. Platform Layer (平台层)

**职责**: 处理操作系统级别的窗口和事件

**依赖**:
- `winit`: 跨平台窗口管理和事件处理
- `glutin`: OpenGL 上下文管理
- `glow`: OpenGL 函数绑定

**设计要点**:
- 与上层完全解耦，便于移植到新平台
- 事件通过统一接口传递给 Framework Core

### 2. Rendering Layer (渲染层)

#### 2.1 Renderer

**职责**: 基础图形渲染

**核心功能**:
- 矩形/圆角矩形绘制
- 圆形绘制
- 线条绘制
- 三角形绘制
- 阴影效果
- 渐变效果

**实现细节**:
```rust
pub struct Renderer {
    gl: Rc<Context>,                    // OpenGL 上下文
    program: NativeProgram,             // 着色器程序
    vao: NativeVertexArray,             // 顶点数组对象
    vbo: NativeBuffer,                  // 顶点缓冲对象
    vertices: Vec<f32>,                 // 顶点数据
    text_renderer: TextRenderer,        // 文本渲染器
}
```

**渲染流程**:
1. 收集所有绘制命令到顶点缓冲区
2. 批量提交 GPU 渲染
3. 文本渲染使用独立纹理系统

#### 2.2 TextRenderer

**职责**: 文本渲染和字体管理

**核心技术**:
- SDF (Signed Distance Field) 字体渲染
- 字体图集 (Font Atlas) 管理
- 多字体族支持
- 高级文本特效

**字体管理**:
```rust
pub struct TextRenderer {
    fonts: HashMap<String, Font>,
    font_families: HashMap<String, FontFamily>,
    atlas: FontAtlas,
    cache: GlyphCache,
}
```

### 3. Framework Core (框架核心)

#### 3.1 Component System (组件系统)

**设计模式**: Trait-based 组件系统

**核心 Trait**:
```rust
pub trait Component {
    // 身份标识
    fn id(&self) -> &str;
    
    // 几何属性
    fn rect(&self) -> Rect;
    fn set_rect(&mut self, rect: Rect);
    
    // 样式
    fn style(&self) -> &Style;
    fn set_style(&mut self, style: Style);
    
    // 渲染
    fn render(&self, renderer: &mut Renderer);
    
    // 事件处理
    fn handle_event(&mut self, event: &Event) -> Vec<Event>;
    
    // 组件树
    fn children(&self) -> &[Box<dyn Component>];
    fn add_child(&mut self, child: Box<dyn Component>);
    
    // 状态
    fn opacity(&self) -> f32;
    fn visible(&self) -> bool;
    fn enabled(&self) -> bool;
}
```

**组件基类**:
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

**组件树结构**:
- 支持嵌套组件
- 父子关系自动管理
- 事件冒泡机制

#### 3.2 Style System (样式系统)

**设计原则**:
- 声明式样式定义
- 可继承和覆盖
- 预设样式支持

**核心结构**:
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

**样式继承链**:
```
Global Default Style
    ↓
Component Type Default Style
    ↓
Instance Style (用户设置)
    ↓
State Style (hover, pressed, focused)
```

#### 3.3 Layout Engine (布局引擎)

**支持的布局**:
- Flex 布局（弹性布局）
- Grid 布局（网格布局）
- Absolute 布局（绝对定位）

**Flex 布局**:
```rust
pub struct FlexLayout {
    pub direction: FlexDirection,   // Row | Column
    pub justify: JustifyContent,    // 主轴对齐
    pub align: AlignItems,          // 交叉轴对齐
    pub wrap: bool,                 // 是否换行
    pub gap: f32,                   // 间距
}
```

**布局计算流程**:
1. 收集所有组件的尺寸约束
2. 计算可用空间
3. 根据布局策略分配空间
4. 应用计算结果到组件

#### 3.4 Animation System (动画系统)

**设计模式**: 属性动画系统

**核心概念**:
- Animation: 动画定义
- AnimatedProperty: 可动画属性
- Easing: 缓动函数
- AnimationController: 动画控制器

**动画类型**:
```rust
pub enum AnimatedProperty {
    Opacity,
    PositionX, PositionY,
    Scale,
    Rotation,
    Width, Height,
    BackgroundColor,
}
```

**缓动函数**:
```rust
pub enum Easing {
    Linear,
    EaseIn, EaseOut, EaseInOut,
    Elastic, Bounce,
    CubicBezier(f32, f32, f32, f32),
}
```

**动画更新**:
- 每帧更新动画状态
- 插值计算当前值
- 应用到组件属性

#### 3.5 Event System (事件系统)

**事件分类**:
- 鼠标事件 (Mouse)
- 键盘事件 (Keyboard)
- 焦点事件 (Focus)
- 组件事件 (Component)
- 窗口事件 (Window)

**事件处理流程**:
```
1. 平台层接收原始事件
2. 转换为框架内部 Event
3. 事件分发到组件树
4. 组件处理并可能产生新事件
5. 事件冒泡（如果需要）
```

**事件冒泡**:
- 默认不冒泡
- 组件可主动触发冒泡
- 父组件可拦截

#### 3.6 Qingcheng Design System (清诚设计系统)

**设计原则**:
- 一致性: 统一的视觉语言
- 可预测: 用户熟悉的行为模式
- 高效: 减少认知负担

**设计令牌 (Design Tokens)**:
```rust
// 颜色
qingcheng::flame::C500    // 主色
qingcheng::neutral::C500  // 中性色
qingcheng::success::C500  // 成功色

// 间距
qingcheng::spacing::M     // 16px

// 字体
qingcheng::typography::SIZE_M  // 16px
```

### 4. UI Components Layer (UI 组件层)

**组件分类**:

#### 基础组件
- `Button`: 按钮
- `Label`: 文本标签
- `Input`: 输入框
- `Container`: 容器

#### 选择组件
- `Checkbox`: 复选框
- `Radio`: 单选框
- `Select`: 下拉选择
- `Slider`: 滑块

#### 展示组件
- `Badge`: 徽章
- `Toast`: 轻提示
- `Dialog`: 对话框
- `Tabs`: 标签页

**组件实现模式**:
```rust
pub struct Button {
    base: ComponentBase,           // 基础属性
    text: String,                  // 组件特定数据
    on_click: Option<Box<dyn Fn()>>, // 回调
}

impl Component for Button {
    fn render(&self, renderer: &mut Renderer) {
        // 1. 绘制阴影
        // 2. 绘制背景
        // 3. 绘制边框
        // 4. 绘制文本
    }
    
    fn handle_event(&mut self, event: &Event) -> Vec<Event> {
        // 处理交互事件
    }
}
```

---

## 数据流

### 渲染数据流

```
┌──────────┐     ┌──────────┐     ┌──────────┐     ┌──────────┐
│Component │────▶│  Style   │────▶│ Renderer │────▶│ OpenGL   │
│  Tree    │     │  Apply   │     │  Batch   │     │  GPU     │
└──────────┘     └──────────┘     └──────────┘     └──────────┘
```

### 事件数据流

```
┌──────────┐     ┌──────────┐     ┌──────────┐     ┌──────────┐
│  winit   │────▶│  Event   │────▶│Component │────▶│ Callback │
│  Event   │     │  Convert │     │  Tree    │     │  Invoke  │
└──────────┘     └──────────┘     └──────────┘     └──────────┘
```

### 动画数据流

```
┌──────────┐     ┌──────────┐     ┌──────────┐     ┌──────────┐
│Animation │────▶│  Update  │────▶│ Property │────▶│Component │
│  Define  │     │  (tick)  │     │  Apply   │     │  Render  │
└──────────┘     └──────────┘     └──────────┘     └──────────┘
```

---

## 性能优化策略

### 1. 渲染优化

**批量渲染**:
- 收集所有绘制命令
- 一次性提交 GPU
- 减少 draw call

**脏矩形检测**:
- 只重绘变化的区域
- 减少 GPU 工作量

**纹理图集**:
- 字体纹理合并
- 减少纹理切换

### 2. 布局优化

**增量布局**:
- 只重新计算变化的部分
- 缓存布局结果

**约束传播**:
- 父子约束关系
- 避免重复计算

### 3. 内存优化

**对象池**:
- 重用顶点缓冲区
- 减少内存分配

**纹理缓存**:
- 字体图集缓存
- 避免重复渲染

---

## 扩展点

### 1. 添加新组件

```rust
// 1. 定义组件结构
pub struct MyComponent {
    base: ComponentBase,
    // 自定义字段...
}

// 2. 实现 Component trait
impl Component for MyComponent {
    fn render(&self, renderer: &mut Renderer) {
        // 自定义渲染逻辑
    }
    
    fn handle_event(&mut self, event: &Event) -> Vec<Event> {
        // 自定义事件处理
        vec![]
    }
}
```

### 2. 添加新布局

```rust
// 实现 Layout trait
pub trait Layout {
    fn calculate(&self, components: &[&dyn Component], container: Rect) -> Vec<Rect>;
}
```

### 3. 添加新动画

```rust
// 定义新动画属性
pub enum AnimatedProperty {
    // ... 现有属性
    Custom(String),
}
```

### 4. 添加新主题

```rust
// 在 presets 中添加
pub fn my_theme() -> Style {
    Style {
        background: Rgba::new(0.1, 0.1, 0.1, 1.0),
        // ...
    }
}
```

---

## 依赖关系

```
platform (winit, glutin, glow)
    ↑
renderer (OpenGL, fontdue)
    ↑
framework (core, layout, animation, event)
    ↑
ui (widgets)
    ↑
application (main, examples)
```

---

## 文件组织

```
src/
├── lib.rs                    # 库入口
├── main.rs                   # 主应用
├── bin/                      # 示例程序
│   ├── text_demo.rs
│   ├── component_demo.rs
│   └── showcase_demo.rs      # 超级示例
├── renderer/
│   └── mod.rs                # 渲染器
├── text/
│   └── mod.rs                # 文本渲染
├── framework/
│   ├── mod.rs                # 框架核心
│   ├── component.rs          # 组件系统
│   ├── style.rs              # 样式系统
│   ├── layout.rs             # 布局引擎
│   ├── animation.rs          # 动画系统
│   ├── event.rs              # 事件系统
│   └── qingcheng.rs          # 设计系统
├── ui/
│   ├── mod.rs
│   ├── components.rs         # 基础组件
│   ├── color.rs              # 颜色工具
│   └── widgets/              # 组件实现
│       ├── button.rs
│       ├── input.rs
│       ├── label.rs
│       ├── container.rs
│       ├── checkbox.rs
│       ├── slider.rs
│       ├── badge.rs
│       ├── select.rs
│       ├── tabs.rs
│       ├── dialog.rs
│       └── toast.rs
└── utils/                    # 工具函数
    └── mod.rs
```

---

## 未来规划

### 短期 (v0.2)
- [ ] 完善所有组件的交互细节
- [ ] 添加更多预设主题
- [ ] 优化文本渲染性能
- [ ] 添加更多动画效果

### 中期 (v0.3)
- [ ] 支持响应式布局
- [ ] 添加数据绑定机制
- [ ] 支持自定义着色器
- [ ] 添加无障碍支持

### 长期 (v1.0)
- [ ] 可视化编辑器
- [ ] 热重载支持
- [ ] 跨平台支持 (移动端)
- [ ] 插件系统

---

## 相关文档

- [API 参考文档](./API_REFERENCE.md)
- [组件使用指南](./COMPONENT_GUIDE.md)
- [清诚设计系统](../design-system/README.md)
