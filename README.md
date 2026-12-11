# 清诚 GUI (QingCheng GUI)

[![Rust](https://img.shields.io/badge/rust-1.88%2B-orange.svg)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue.svg)](LICENSE-MIT)

> **清诚 AI · 创造，无限可能**

一个轻量、高性能、完全可控的 Rust GUI 框架，基于 OpenGL 硬件加速，采用清诚设计系统。

## 特性

- **清诚设计系统** - 火焰与生长双主题，完整的 10 阶色阶体系
- **高性能渲染** - OpenGL 3.3 硬件加速，SDF 距离场抗锯齿圆角、高斯模糊阴影
- **17 个核心组件** - Button / Label / Input / Checkbox / Slider / Select / Container / ScrollContainer / ListView / NavigationView / Tabs / Dialog / Toast / Badge / Image / Table / TextEditor
- **Flex 布局引擎** - 支持 Wrap 换行、Grid、Stack、Absolute 四种布局
- **流畅动画** - 17 种缓动函数 + 循环/Yoyo/无限循环
- **高级文本** - 阴影、描边、发光、渐变效果，支持中文与 IME 输入
- **类型安全** - 充分利用 Rust 的类型系统
- **亮暗双模式** - 色板与主题枚举已就绪（`qingcheng::light::*` / `dark::*`），但组件尚未全部按主题自动换色，见「已知限制」
- **事件分发** - MouseDown/MouseUp hit-test 精确分发 + 冒泡，MouseMove 广播 hover 检测
- **运行时更新** - `AppHandle` 句柄（可跨线程）改文本/样式/显隐/增删子组件、切主题、弹提示、退出，改动在下一帧统一应用
- **文件对话框** - 跨平台打开/保存/选择目录（`open_file` / `save_file` / `pick_directory`）
- **国际化** - 简单翻译机制（`set_locale` / `tr`），内置中英双语
- **键盘导航** - Tab/Shift+Tab 焦点循环，聚焦按钮 Enter/Space 激活，焦点序随运行时增删重建
- **剪贴板** - Win32 FFI 读写（`set_text` / `get_text`），TextEditor 支持 Ctrl+C / Ctrl+V
- **文件拖放** - `Event::FileDrop` 转发 winit 拖放事件，TextEditor 拖入文件插入路径

## 已知限制

- 无 accessibility 支持
- 无网络集成
- 主题切换已实现基础设施（Theme 枚举 + 组件 theme 字段 + 颜色 helper），但所有组件的亮暗色板适配需逐步完成
- 脏矩形优化未启用（当前全量重绘）
- 渲染顶点每帧重新上传（未做增量更新）

## 快速开始

```rust
use qingcheng_gui::prelude::*;
use qingcheng_gui::presets::*;

fn main() {
    let app = App::new("我的应用", 800, 600);
    let ui = app.handle();   // 运行期句柄（改文本/样式/显隐/主题…）

    app.run(move |root: &mut Container, _toast, _dialog, _toast_req| {
        root.base.style = Style::default()
            .background(qingcheng::light::BG_PRIMARY);

        let ui_click = ui.clone();
        let mut btn = Button::new("btn", "点击我")
            .with_rect(50.0, 100.0, 120.0, 40.0)
            .on_click(move || ui_click.set_text("hint", "按钮已点击"));
        btn.base.style = qingcheng_flame();
        root.add_child(Box::new(btn));

        root.add_child(Box::new(
            Label::new("hint", "点击上面的按钮").with_rect(50.0, 160.0, 280.0, 30.0),
        ));

        let input = Input::new("input", "请输入内容...")
            .with_rect(50.0, 210.0, 280.0, 44.0)
            .on_change(|value| println!("输入: {}", value));
        root.add_child(Box::new(input));
    });
}
```

## 清诚设计系统

### 品牌 DNA

- **火焰 Flame** = 热情 · 真诚 · 精神 · 自由
- **生长 Growth** = 活力 · 向上 · 力量 · 正直

### 预设样式

```rust
// 火焰主题按钮
btn.base.style = presets::qingcheng_flame();

// 生长主题按钮
btn.base.style = presets::qingcheng_growth();

// 幽灵按钮
btn.base.style = presets::qingcheng_ghost();

// 卡片容器
container.base.style = presets::qingcheng_card();

// 输入框
input.base.style = presets::qingcheng_input();
```

## 组件库

### 基础组件
- **Button** - 按钮，支持多种样式和点击事件
- **Label** - 文本标签，支持多行与对齐
- **Input** - 输入框，支持占位符、IME 输入法和回调
- **Checkbox** - 复选框
- **Slider** - 滑块
- **Select** - 下拉选择框

### 容器组件
- **Container** - 通用容器，支持 Flex/Stack/Absolute/Grid 布局
- **ScrollContainer** - 滚动容器，支持鼠标滚轮与拖拽滚动条
- **ListView** - 列表容器，固定行高、虚拟布局，配合 ScrollContainer 使用
- **NavigationView** - 多页面导航容器，同一时刻只显示一个激活页
- **Tabs** - 标签页，支持多种样式和位置

### 反馈组件
- **Dialog** - 对话框，支持多种类型和动画
- **Toast** - 轻提示
- **Badge** - 徽标

### 媒体组件
- **Image** - 图片组件，支持多种填充模式

### 文本与表格
- **TextEditor** - 多行文本编辑器，支持选区、光标移动、剪贴板与 IME
- **Table** - 表格，固定表头 + 行高（配合 ScrollContainer 滚动）

## 布局系统

```rust
// Flex 水平布局
let mut container = Container::new("flex-row");
container.base.layout = Layout::flex_row()
    .justify(Justify::SpaceBetween)
    .align(Align::Center)
    .gap(16.0);

// Flex 垂直布局
let mut container = Container::new("flex-col");
container.base.layout = Layout::flex_col()
    .justify(Justify::Start)
    .align(Align::Stretch)
    .gap(8.0);

// Stack 堆叠布局
let mut container = Container::new("stack");
container.base.layout = Layout::stack(Align::Center);

// Grid 网格布局
let mut container = Container::new("grid");
container.base.layout = Layout::grid(3, 2).gap(8.0);
```

## 动画系统

```rust
// 创建动画：从 0.0 开始，目标值通过 set_target 设置
let mut anim = Animation::new(0.0).duration(0.3).easing(Easing::EaseOutBack);
anim.set_target(1.0);   // 启动动画（起点自动取当前值）

// 在 update 中更新
anim.update(dt);
let value = anim.value();
```

### 支持的缓动函数

- `Linear` - 线性
- `EaseInQuad` / `EaseOutQuad` / `EaseInOutQuad` - 二次方
- `EaseInCubic` / `EaseOutCubic` / `EaseInOutCubic` - 三次方
- `EaseInBack` / `EaseOutBack` / `EaseInOutBack` - 回弹
- `EaseOutElastic` - 弹性
- `EaseOutBounce` - 弹跳
- `CubicBezier(x1, y1, x2, y2)` - 自定义贝塞尔曲线

## 渲染管线

清诚 GUI 采用基于 **SDF（Signed Distance Field，带符号距离场）** 的现代 2D 渲染管线，在任意缩放级别下都能输出像素级平滑的边缘，告别传统三角形拼接的锯齿感。

### 核心技术

- **SDF 圆角矩形** - `draw_rounded_rect` 使用距离场 + `fwidth` 自适应抗锯齿，圆角在任何 DPI 下都清晰锐利
- **SDF 圆角描边** - `draw_rounded_rect_border` 通过环带距离场（外缘减内缘）绘制，替代旧版 16 段三角形拼接，顶点数从 ~136 降至 6
- **SDF 圆形** - `draw_circle` 复用圆角矩形路径（圆 = 半径 r 的圆角矩形），统一抗锯齿质量
- **高斯模糊阴影** - `draw_shadow` 在片段着色器内用高斯衰减计算阴影，单 pass 完成模糊，无需多次采样
- **MSAA 多重采样** - 通过 `glutin` 的 `multisampling(4)` + `GL_MULTISAMPLE` 启用 4x MSAA，进一步平滑几何边缘
- **Batch 合批** - 普通矩形/线条/三角形走批量顶点缓冲，单次 draw call 提交；SDF/图片/文字按 z-order 分离 flush

### 绘制顺序

每帧渲染遵循严格的 z-order，保证视觉层次正确：

1. `flush_batch()` - 提交所有批量几何（背景、线条）到底层
2. SDF 阴影 - 在背景之上绘制组件投影
3. SDF 圆角矩形/描边 - 绘制组件主体与边框
4. 图片纹理 - 绘制 Image 组件
5. 文字 - 最后绘制，位于最顶层

## 架构与项目结构

```
src/
├── app.rs              # 应用入口：窗口、事件循环、渲染调度
├── renderer/           # 渲染层：OpenGL 封装、SDF 着色器、batch、裁剪、脏矩形
├── text/               # 文本渲染：fontdue 字体、富文本、IME 输入
├── framework/          # 框架核心
│   ├── component.rs    # Component trait、ComponentTree、事件分发、焦点管理
│   ├── layout.rs       # Flex/Grid/Stack/Absolute 布局引擎
│   ├── style.rs        # Style/Color/Border/Shadow/Padding 类型与预设
│   ├── event.rs        # 事件系统、Action、冒泡控制
│   ├── animation.rs    # 动画系统与 12 种缓动函数
│   └── qingcheng.rs    # 清诚设计系统：色阶、语义色、间距、圆角
├── ui/
│   ├── widgets/        # 13 个组件实现
│   └── color.rs        # 颜色工具
├── gl_utils.rs         # OpenGL 着色器编译辅助
└── lib.rs              # 公共导出与 prelude
```

### 核心抽象

- **`Component` trait** - 所有组件实现统一接口：`render`、`handle_event`、`size_hint`、`set_rect`
- **`ComponentBase`** - 共享基础属性（id、rect、style、layout、可见性、启用状态），组件通过组合复用
- **`ComponentTree`** - 管理组件树，负责事件分发（单遍遍历）、焦点管理、查找
- **`LayoutEngine`** - 纯函数式布局计算，无副作用，便于测试

## 测试

清诚 GUI 拥有完善的单元测试覆盖，保证框架核心逻辑的可靠性：

```bash
cargo test
```

测试覆盖范围：

- **布局引擎** - Flex 单行/换行、Grid、Stack、`distribute_flex_sizes` 边界（零尺寸、负值、混合比例、溢出保护）
- **组件树** - 事件分发、焦点管理、组件查找、导航样式
- **核心类型** - `Rect.contains` 边界、`Event` 分类、`Rgba` hex 解析与透明度、`Style` 状态切换
- **组件单元** - Input 字符/中文增删、IME、回调；Label 缓存/对齐/省略；Slider 拖拽/钳制；Container 布局/可见性

测试遵循纯函数优先原则：布局引擎、事件分类、颜色数学等无副作用逻辑全部可独立测试，无需 GPU 上下文。

## Agent 友好设计

清诚 GUI 是首个为 AI agent 优化的 Rust GUI 框架。成熟框架坑 agent 的本质是隐式知识太多（响应式边界、rebuild 语义、CSS 优先级战争），而本框架用 Rust 类型系统 + 纯函数布局 + 显式生命周期，让 agent 能推理、少背诵。

### AGENTS.md — agent 的第一入口

项目根目录的 `AGENTS.md` 是写给 AI agent 看的速通指南：5 个核心概念、3 个必踩的坑、1 个最小可运行模板、13 个组件速查表。agent 打开项目第一眼就建立正确心智模型，不用翻全部源码。

### 分层 CLI — 省 token 查询

`qingcheng-cli`（命令 `qc`）提供渐进式信息披露，agent 按需下钻，不一次性加载全部文档：

```bash
# 构建 CLI
cargo build -p qingcheng-cli

# 1. 全貌扫描（~50 token）：只列名字
qc list components
qc list layouts
qc list styles

# 2. 单项深入（~200 token）：API 详摘
qc explain button
qc explain flex_row

# 3. 完整代码（~500 token）：可运行示例
qc example login-form
qc example counter

# 4. 设计配方（页面级最佳实践）：结构 + 间距节奏 + 内容分组 + 反模式 + 可运行代码
qc recipe login-page
qc recipe dashboard
qc recipe settings-panel

# 5. 编译验证：写完自检
qc verify src/main.rs
```

**省 token 原则**：先 `list` 扫全貌，再 `explain` 深入单项，`example` 拿完整代码，写页面前优先查 `recipe`。

### 为什么 agent 能更快上手

- **统一构造范式** - 13 个组件全部遵循 `new(id, ...) → with_*() → add_child(Box::new())`，记一条不用背 API
- **类型即文档** - Rust 编译器在写错时立刻报错，agent 不用靠运行时试错
- **纯函数布局** - `LayoutEngine` 无副作用，agent 推理布局结果像推理数学
- **显式状态** - 没有 React hooks 调用时机、Vue 响应式边界这类隐式规则

## 开发

### 环境要求

- Rust 1.85+
- OpenGL 3.3+ (Windows/Linux/macOS)

### 构建

```bash
cargo build --release
```

### 运行示例

```bash
cargo run --example showcase      # 综合展示（9 大板块：设计系统全景）
cargo run --example dashboard_demo # 仪表盘（亮色主题 + KPI 卡片 + Tabs + Slider 联动）
cargo run                          # 默认演示程序
```

## 文档

- [Agent 使用指南](AGENTS.md) — AI agent 速通入口（5 概念 + 3 坑 + 模板）
- [架构设计文档](docs/ARCHITECTURE.md)
- [API 参考](docs/API_REFERENCE.md)
- [组件使用指南](docs/COMPONENT_GUIDE.md)

## 贡献

欢迎提交 Issue 和 Pull Request！

## 许可证

本项目采用 MIT 或 Apache-2.0 双许可证，详见 [LICENSE-MIT](LICENSE-MIT) 与 [LICENSE-APACHE](LICENSE-APACHE)。

---

<p align="center">
  <strong>火焰 Flame · 生长 Growth</strong><br>
  <em>清诚 AI · 创造，无限可能</em>
</p>

> AI生成
