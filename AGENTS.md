# AGENTS.md — Agent 使用指南

> 这是给 AI agent 看的文件。用这个框架写 UI 前，先读完这里，能避开 90% 的坑。
> 如果需要查具体 API，运行 `qc list` / `qc explain <name>` / `qc example <name>`（见末尾 CLI）。

## 这个框架是什么

清诚 GUI 是一个 **Rust 原生 GUI 框架**，不是 Web 框架。输出是 OpenGL 桌面窗口，不是 HTML/DOM。
不要写 HTML、CSS、JavaScript。所有 UI 用 Rust 代码描述。

## 5 个核心概念（全部 API 围绕这 5 件事）

### 1. App 是入口
```rust
let app = App::new("标题", 800, 600);
app.run(|root: &mut Container, toast: &mut ToastManager, dialog: &mut DialogManager, toast_req| {
    // 在这里构建 UI，root 是根容器
    // toast / dialog / toast_req 是运行时句柄，当前只在构建阶段传入
});
```
`app.run` 的闭包只在初始化时调用一次，用来构建组件树。组件状态通过 `update` 方法在事件循环中更新，不要在闭包外持有组件引用。

**运行期改界面用 `AppHandle`**（闭包是 `FnOnce`，回调是 `'static`，都拿不到 `&mut` 组件树）：

```rust
let app = App::new("计数器", 480, 240);
let ui = app.handle();                    // 必须在 run 之前取，可克隆、可跨线程
app.run(move |root, _toast, _dialog, _toast_req| {
    let ui_click = ui.clone();
    let btn = Button::new("inc", "+1")
        .with_rect(20.0, 20.0, 120.0, 40.0)
        .on_click(move || ui_click.set_text("count", "已点击"));
    root.add_child(Box::new(btn));
    root.add_child(Box::new(Label::new("count", "0").with_rect(20.0, 80.0, 120.0, 30.0)));
});
```

常用方法：`set_text` / `set_value` / `update_style` / `set_visible` / `set_enabled` / `set_rect` /
`add_child` / `remove_child` / `scroll_to_child` / `set_theme` / `toast` / `show_dialog` / `request_redraw` / `quit`。
所有调用只排队，框架下一帧统一应用；后台线程调用会自动唤醒事件循环。

### 2. 组件统一构造范式（关键！所有组件都这样）
```rust
let btn = Button::new("id", "文本")          // 1. new(id, ...) 必传唯一 id
    .with_rect(x, y, w, h)                    // 2. with_rect 设置位置尺寸（可选）
    .on_click(|| { /* 回调 */ });             // 3. 链式 builder 设置属性
root.add_child(Box::new(btn));                // 4. 装进 Box 加到父容器
```
**17 个组件全部遵循 `new(id, ...) → with_*() → add_child(Box::new())` 范式。** 记住这一条，组件 API 不用背。

### 3. 样式用 Style builder + 预设
```rust
// 方式 A：用预设（推荐，保证视觉一致）
btn.base.style = presets::qingcheng_flame();

// 方式 B：自定义
btn.base.style = Style::default()
    .background(Rgba::new(0.9, 0.35, 0.17, 1.0))
    .corner_radius(8.0)
    .padding(Padding::symmetric(16.0, 10.0));
```
注意：样式赋值给 `base.style`，不是构造参数。

### 4. 布局是容器的属性
```rust
let mut row = Container::new("row")
    .with_layout(Layout::flex_row().gap(12.0).align(Align::Center));
row.add_child(Box::new(btn_a));
row.add_child(Box::new(btn_b));
```
布局规则设在**父容器**上，子组件只管被排列。Flex 是主布局，支持 row/col/wrap。

**轴语义（关键）**：
- `flex_row`：主轴=水平（子组件横向排列），`align` 控制垂直对齐，`justify` 控制水平分布
- `flex_col`：主轴=垂直（子组件纵向排列），`align` 控制水平对齐，`justify` 控制垂直分布
- 所以 `flex_col().align(Align::Center)` = 子组件水平居中（最常用的垂直列表居中写法）
- `justify` 用 `.justify(Justify::Center)` 等设置，控制主轴方向的剩余空间分布

**`with_rect` 在 Flex 布局下的行为**：
- `x, y` 会被布局引擎覆盖（位置由布局决定，不要手填）
- `w, h` 作为组件的期望尺寸被布局使用
- 所以 Flex 下写 `.with_rect(0.0, 0.0, 280.0, 40.0)` 即可，x/y 填 0

**跨帧状态保持**：
- 同一 `id` 的组件，其内部状态（如 Input 的输入值、Checkbox 的勾选）**跨帧自动保留**
- 框架按 id 跟踪组件状态，闭包每帧重建的是组件树结构，不是状态
- 所以你可以在闭包外用 `Arc<Mutex<T>>` 持续读写组件的最新值

### 5. 事件用闭包回调
```rust
btn.on_click(|| println!("clicked"));
input.on_change(|v: &str| println!("{}", v));
input.on_submit(|v: &str| println!("{}", v));
slider.on_change(|v: f32| println!("{}", v));
checkbox.on_toggle(|checked: bool| println!("{}", checked));
```
回调是 `'static` 闭包，不能捕获非 `'static` 引用。要改外部状态用 `Arc<Mutex<T>>`。

## 设计原则（写出好看的 UI 必读）

> 组件 API 只教"怎么造零件"，下面教"怎么装配成好看的产品"。
> 写页面前先跑 `qc list recipes` 看有没有现成配方，再 `qc recipe <name>` 拿设计级代码。

### 间距系统（不要全程同一个 gap）
- `4` 紧凑：标题和副标题形成视觉单元
- `12` 常规：表单内输入框之间
- `16` 宽松：页面区块之间
- `24` 分组：卡片内大组之间（标题组 ↔ 表单组 ↔ 按钮组）
- `32` 大区块：卡片内边距

### 三层分层（不要把元素直接堆在背景上）
```
背景层: root.base.style = Style::default().background(qingcheng::light::BG_PRIMARY)
卡片层: container.base.style = qingcheng_card()  // 圆角+阴影+边框
控件层: Input / Button / Label（放在卡片容器内）
```
没有卡片层 = 元素"飘"在背景上，看起来很廉价。

### 配色方案（照抄即可，不要自己挑灰阶）

**默认用亮色主题**（`qingcheng::light::*`），角色与取值一一对应：

| 角色 | 取值 | 用途 |
|------|------|------|
| 页面背景 | `light::BG_PRIMARY` (#FAF9F8 暖白) | root 背景 |
| 卡片背景 | `light::BG_SECONDARY` (#FFFFFF) / `qingcheng_card()` | 卡片、面板 |
| 次级面板/悬停底 | `light::BG_TERTIARY` (#F3F2F1) | 次级容器、hover 态 |
| 主文字 | `light::TEXT_PRIMARY` (#232323 深炭) | 标题、正文 |
| 次要文字 | `light::TEXT_SECONDARY` (#585858) | 副标题、描述 |
| 辅助文字 | `light::TEXT_TERTIARY` (#8B8B8B) | 时间戳、占位符 |
| 数值/强调 | `flame::C500` (火焰橙) | KPI 数值、当前值、主按钮 |
| 边框 | `light::BORDER_DEFAULT` (#E6E5E4) | 卡片边框、分割线 |

```rust
// 示例：一个标题 + 副标题 + 数值的卡片
card.add_child(Box::new(
    Label::new("title", "总用户").with_text_size(13.0).with_foreground(qingcheng::light::TEXT_SECONDARY)
));
card.add_child(Box::new(
    Label::new("value", "12,847").with_text_size(28.0).with_foreground(qingcheng::flame::C500)
));
card.add_child(Box::new(
    Label::new("desc", "较上月 +8.2%").with_text_size(12.0).with_foreground(qingcheng::light::TEXT_TERTIARY)
));
```
**反模式**：不要从 `neutral::C50~C900` 里自己挑灰阶——挑出来的层次多半混乱（C400 太浅、C900 太硬）。直接用 `light::*` 角色色板。
**暗色主题**：需要暗色时用 `qingcheng::dark::*`（同样的角色命名，同样的取法）。

### 内容分组（组间距 > 组内间距）
```rust
// 卡片内三组，组间 gap(24)
card.with_layout(Layout::flex_col().gap(24.0).align(Align::Stretch))

// 每组内部 gap(12)，标题组用 gap(4) 更紧凑
header.with_layout(Layout::flex_col().gap(4.0).align(Align::Center))
form.with_layout(Layout::flex_col().gap(12.0).align(Align::Stretch))
```

### Stretch 模式（子组件宽度自动填满）
```rust
// flex_col + align(Stretch) = 子组件宽度自动填满容器
// 输入框/按钮只需指定高度，宽度写 0
let input = Input::new("email", "邮箱").with_rect(0.0, 0.0, 0.0, 40.0);
```

### 居中模式
```rust
// 垂直 + 水平居中（如登录卡片）
root.base.layout = Layout::flex_col()
    .justify(Justify::Center)   // 主轴(垂直)居中
    .align(Align::Center);      // 交叉轴(水平)居中
```

### 设计配方（qc recipe）
写页面前先查配方，拿到结构 + 间距 + 内容清单 + 反模式 + 可运行代码：
```bash
qc list recipes              # 看有哪些配方
qc recipe login-page         # 登录页设计配方
qc recipe settings-panel     # 设置面板设计配方
qc recipe dashboard          # 仪表盘设计配方
```

## 3 个必踩的坑（新手 100% 踩）

### 坑 1：忘了 `Box::new()` 和 `add_child`
```rust
// 错：组件不会渲染
root.children.push(btn);

// 对：必须装箱并走 add_child
root.add_child(Box::new(btn));
```

### 坑 2：`id` 不唯一
所有组件的 `id` 必须全局唯一，否则事件分发和 `find_component` 会错乱。
用语义化前缀：`"login-btn"`、`"email-input"`，不要用 `"button1"`。

### 坑 3：回调捕获了引用
```rust
// 错：value 是引用，不是 'static
let value = String::new();
input.on_change(|v| value = v.to_string());

// 对：用 move + Arc<Mutex> 改外部状态
let value = Arc::new(Mutex::new(String::new()));
let vc = value.clone();
input.on_change(move |v| *vc.lock().unwrap() = v.to_string());
```

## 最小可运行模板（复制即用）

```rust
use qingcheng_gui::prelude::*;
use qingcheng_gui::presets::*;

fn main() {
    let app = App::new("我的应用", 800, 600);
    app.run(|root: &mut Container, _toast, _dialog, _toast_req| {
        root.base.style = Style::default()
            .background(qingcheng::light::BG_PRIMARY);

        let mut btn = Button::new("demo-btn", "点我")
            .with_rect(50.0, 50.0, 120.0, 40.0)
            .on_click(|| println!("Hello!"));
        btn.base.style = qingcheng_flame();
        root.add_child(Box::new(btn));

        let input = Input::new("demo-input", "输入...")
            .with_rect(50.0, 110.0, 240.0, 36.0)
            .on_change(|v| println!("输入: {}", v));
        root.add_child(Box::new(input));
    });
}
```

## 17 个组件速查

| 组件 | new 签名 | 常用 builder |
|------|----------|-------------|
| Button | `new(id, text)` | `with_rect`, `with_size`, `on_click`, `with_disabled`, `with_icon` |
| Label | `new(id, text)` | `with_rect`, `with_size`, `with_text_size`, `with_foreground`, `with_font_style`, `with_overflow`（Wrap 自动断行） |
| AppHandle | `app.handle()` | `set_text`, `set_value`, `update_style`, `set_visible`, `set_enabled`, `add_child`, `remove_child`, `remove_descendant`（递归删）, `scroll_to_child`, `set_theme`, `toast`, `show_dialog`, `request_redraw`, `quit` |
| Input | `new(id, placeholder)` | `with_rect`, `with_value`, `on_change`, `on_submit`（方向键/Home/End/Delete/点击定位/选区/Ctrl+A/C/V/X） |
| Checkbox | `new(id, label)` | `with_rect`, `on_toggle`, `checked` |
| Slider | `new(id)` | `with_rect`, `range`, `value`, `on_change` |
| Select | `new(id, placeholder)` | `with_rect`, `with_options`, `on_change` |
| Container | `new(id)` | `with_rect`, `with_layout`, `clickable`, `on_click`, `add_child` |
| ScrollContainer | `new(id)` | `with_rect`, `with_layout`, `add_child` |
| Table | `new(id, headers)` | `with_rows`, `with_row_height`, `with_cell_foreground`（套 ScrollContainer 滚动） |
| TextEditor | `new(id, text)` | `with_size`, `set_text`, `undo`/`redo`/`can_undo`/`can_redo`, `preedit`（多行编辑/选区/IME，Ctrl+Z 撤销、Ctrl+Shift+Z / Ctrl+Y 重做） |
| Tabs | `new(id)` | `with_tabs`, `with_position`, `with_type`, `add_child` |
| Dialog | `new(id, title, message)` | `with_type`, `with_buttons`（`DialogButton::new(label, action)`）、`with_modal`（默认模态，会拦截鼠标/键盘/IME） |
| Toast | `new(id, message, type)` | 用 ToastManager.show() 管理 |
| Badge | `new(id, text)` | `with_variant`, `with_shape` |
| Image | `from_file(path)` / `from_bytes(data, name)` | `with_fit`, `with_rect` |
| ListView | `new(id)` | `with_row_height`, `add_row`（行高固定，配合 ScrollContainer 滚动） |
| NavigationView | `new(id)` | `add_page`, `select_page`, `active_index` |

## 预设样式速查

```rust
use qingcheng_gui::presets::*;
btn.base.style = qingcheng_flame();    // 火焰主色按钮
btn.base.style = qingcheng_growth();   // 生长绿色按钮
btn.base.style = qingcheng_brand();    // 品牌蓝色按钮
btn.base.style = qingcheng_ghost();    // 幽灵描边按钮
container.base.style = qingcheng_card();      // 卡片容器
input.base.style = qingcheng_input();         // 输入框
```

**色板模块**：`qingcheng` 模块已通过 `prelude::*` 引入。
推荐用**角色化色板**（照抄即可，见上方「配色方案」表）：`light::*`（亮色默认：BG_PRIMARY/TEXT_PRIMARY/TEXT_SECONDARY/TEXT_TERTIARY/BORDER_DEFAULT）、`dark::*`（暗色：同样的角色命名）。
主色色板：`flame`（火焰橙，C500 为主色）、`growth`（生长绿）、`semantic`（ERROR/WARNING/SUCCESS/INFO）。
灰阶 `neutral::C50~C900` 仍可用，但写新页面优先用 `light::*`/`dark::*` 角色色板，层次更协调。

## CLI 工具（省 token 查询）

按需分层查询，不要一次加载全部文档：

```bash
qc list components            # 全貌：只列组件名（~50 token）
qc list layouts               # 布局类型
qc list styles                # 预设样式
qc list recipes               # 设计配方（页面级最佳实践）
qc explain button             # 单项 API 详摘（~200 token）
qc example login-form         # 完整可运行示例（~500 token）
qc recipe login-page          # 设计配方：结构+间距+内容清单+反模式+代码
qc verify src/main.rs         # 编译检查
```

**省 token 原则**：先 `list` 扫全貌，再 `explain` 深入单项，最后才 `example`/`recipe` 拿完整代码。
**写页面优先查 recipe**：recipe 比 example 多了设计原则（间距节奏、内容分组、反模式），抄 recipe 出来的 UI 更好看。

## 测试

- `cargo test --workspace`：279 单元 + `tests/event_paths.rs`（13 端到端）+ `tests/smoke.rs`（4 全 API 冒烟）+ 文档测试
- 冒烟测试 `tests/smoke.rs`：17 个组件全部构造器接满 + 全事件变体电池（含修饰键组合），断言不崩溃；改 API 后先跑它，编译期就能暴露签名/字段变化
- 视觉验证只能靠 examples（`showcase` / `dashboard_demo` / `feature_test` / `todo_app` / `workbench`）+ 帧缓冲导出，CI 覆盖不了
- 示例应用 `examples/todo_app.rs`：待办清单（增删改查 + 优先级标签 + 勾选完成 + 本地持久化），演示 `AppHandle` 运行期增删行、`ScrollContainer` 滚动、`Arc<Mutex>` 跨帧状态
- 示例应用 `examples/workbench.rs`：个人工作台（左侧导航 + 多页面切换 + 概览统计 + 待办清单 + 笔记编辑 + 设置页暗色切换），演示 `set_visible` 页面切换、`apply_theme` 全量样式更新、`TextEditor` 多行编辑

## 不要做的事

- 不要写 HTML/CSS/JS，这是 Rust 原生 GUI
- 不要在 `app.run` 闭包外构建组件树
- 不要用 `root.children.push()`，必须 `add_child(Box::new())`
- 不要用重复 id
- 不要在回调里捕获非 `'static` 引用
- 不要自己实现 `Component` trait 除非真要做新组件（先用 Container 组合）

## 第六轮：API 毛刺修复（实测暴露后修）

- **Flex/Stack/Grid 布局跳过隐藏子组件**：`set_visible(false)` 的子组件不再占布局空间，页面切换不抖
- **`remove_descendant`**：递归删除后代组件，不用管在树的哪一层（`remove_child` 只查直接子组件）
- **`Label::new` 接受 `String`**：`format!` 出来的直接传，不用先绑变量
- **`ScrollContainer::with_layout`**：跟其他组件链式风格一致
- **`Style::auto_theme()` + `resolve_colors`**：样式标记为「主题自动」后，render 时从当前主题解析颜色，切换主题后无需逐个 `update_style`
- **Select 点击产出 `RequestFocus`**：否则 `handle_mouse_click` 调 `clear_focus` 会把下拉框收起
- **Container `hit_test` 递归检查子组件**：容器高度为 0 时子组件在 rect 外，点击命不中

> AI生成
