# 清诚 GUI 全面代码审查

- 审查日期：2026-12-11
- 审查范围：`src/`（框架 / 渲染 / 文本 / 全部组件）、`examples/`、`qingcheng-cli/`、`docs/`、CI 与仓库工程配置
- 审查方式：逐文件通读 + 针对性复核（每条结论都回到源码确认）+ 构建/测试/lint 实跑
- 基线状态：`cargo test`（226 个单测）全过；`cargo clippy`（lib+bin）干净；工作区有未提交的调试代码

---

## 一、结论摘要

这个项目的**视觉完成度和单文件代码质量不低**：SDF 圆角、阴影分层、布局引擎的换行/对齐、文本缓存、多窗口 GL 隔离都有真实实现，不是空壳。

但距离“可被他人用来写应用的框架”还有明显差距，问题集中在四类：

1. **应用层能力缺失**：框架只提供了“启动时构建一次 UI”的入口，没有运行时改组件、没有每帧 tick、没有定时器。除 `request_add_child` / `request_toast` 外，应用无法在运行期更新界面。
2. **事件模型只做了一半**：MouseUp 精确分发，组件却按广播写清理逻辑；没有指针捕获；没有真正的焦点模型（Tab 是死的）。
3. **坐标与裁剪各算一套**：`set_rect` / `set_relative_rect` / `apply_layout` / `update_absolute_rect` / 滚动偏移互相补丁，导致 ListView、ScrollContainer、Image、Tabs 出现位置漂移和事件错位。
4. **框架里混入了某个示例应用的业务逻辑**（`nav_01`…`09`、`sec_hero`…、`main`），并且文档大面积描述不存在的 API。

按严重度统计（去重后）：

| 级别 | 数量 | 典型代表 |
|---|---|---|
| P0 阻断/崩溃/数据错 | 12 | 无运行时更新通道、Tab 焦点失效、拖动状态卡死、中文字节截断 panic、ListView 双发、TextEditor 字节错位、剪贴板空指针写 |
| P1 正确性/一致性 | 21 | `with_rect` 不生效、透明容器涂底色、圆角矩形逐次 flush、clip 与 batch 混用、Select 无法翻页、Toast 被秒删 |
| P2 文档/工程 | 20+ | `API_REFERENCE.md` 是另一套 API、`AGENTS.md` 首例编译失败、manifest 缺 4 个组件、CI 不查 fmt |

---

## 二、P0：阻断级问题

### P0-1 框架没有运行时更新通道，只能写“静态 UI”

- `src/app.rs:153-165`：`App::run(build_ui)` 的闭包是 `FnOnce`，`init_gl` 里 `self.build_ui.take()` 只调用一次（`app.rs:449`）。
- `App` 的公开方法只有 `new / with_secondary / background / font / with_theme / run`（`app.rs:99-165`）。
- 组件树在私有的 `AppState` 里，外部拿不到；`ComponentTree::find_component_mut`（`component.rs:538`）因此对使用者不可达。
- `AppState::set_theme` 是私有类型上的 `pub`，外部同样不可达（`app.rs:854`）。

影响：README 宣称的“动态文本 `set_text`”“运行时主题切换 `App::set_theme`”都无法从应用代码调用；任何需要定时刷新、轮询、外部事件驱动 UI 的应用都写不了。这是当前“只能做静态展示页”的根本原因。

建议：App 至少要提供
- `on_frame(|ctx| ...)` 每帧回调（拿得到 `&mut ComponentTree` 与 dt）；
- `set_timeout / set_interval`（或让 `request_redraw` 可外部触发）；
- `ctx.find_mut(id)` 的稳定入口；
- 回调与 UI 线程的通信队列（现有 `child_ops` 只能算半个）。

### P0-2 Tab 导航是“假实现”，焦点体系整体断裂

- `component.rs:643-652`：`collect_focusable` 把**所有可见且 enabled 的组件**都放进焦点序——容器、Label 全在内，不是“可获得焦点”的组件。
- `app.rs:776-791`：Tab 只改索引，然后**向整棵树广播 `Event::FocusIn`**。
- 全仓库除 `app.rs:786` 外，没有任何组件处理 `FocusIn` / `FocusOut`（`grep` 仅命中测试）。
- `Input` 的 `focused` 只由鼠标命中写入（`input.rs:203-215`）；`Button` 的 `focused` 只在测试里被手动置位（`button.rs:610`）。

影响：
- Tab 键不会把焦点交给任何组件，README 的“Tab/Shift+Tab 焦点循环、Enter/Space 激活”实际不可用；
- 即使补上 `FocusIn` 处理，广播语义也会让**所有**输入框同时获得焦点（现在就已经出现“多个输入框同时收字”的隐患）；
- 没有失焦事件，`Select` 点过一次之后 `focused` 永远为 true（`select.rs:250-262` 只能靠点自己清）。

### P0-3 MouseUp 精确分发 + 组件按广播写清理 → pressed / dragging 永久卡死

- 分发：`component.rs:448-451`，MouseDown/MouseUp 走 `handle_event_bubbling`，只有指针仍在 rect 内才会送达。
- 组件：`button.rs:261-277`、`checkbox.rs:134-141`、`slider.rs:184-187`、`scroll.rs:471-490`、`text_editor.rs:399-406` 都只在收到 MouseUp 时复位状态。

影响（真实用户操作即可触发）：
- Slider 按住拖出控件再松手 → `dragging` 永远为 true，之后鼠标在任意位置移动都会继续改值；
- Button 按下后移出松手 → 永久按下态 / 缩放卡住；
- 滚动条拖出容器松手 → `v_scrollbar_dragging` 卡住，且 `has_active_animations` 恒为 true → 永久 60fps 空转；
- TextEditor 拖选拖出窗口松手 → `selecting` 卡住，鼠标扫过就不断扩选。

测试没抓到是因为单测直接调用 `update()` 塞一个“组件外 MouseUp”，真实分发根本不会产生这种事件（如 `button.rs:585-589`、`slider.rs:443-447`）。

建议：引入指针捕获（按下时记录 captured id，拖动期间 MouseMove/MouseUp 定向投递），或在窗口失焦/`MouseUp` 未命中时统一清空所有 pressed/dragging 状态。

### P0-4 ListView / NavigationView 事件重复投递、坐标不向子级传播

- `list_view.rs:123-130`：`update` 无条件转发给所有子组件，不检查 `base.in_bubble`；而 `handle_event_bubbling` 已经先让子组件处理过一次（`component.rs:113-118`）。
- `list_view.rs:150-164`：`handle_event` 又把 MouseDown 按行转发一次。
- 结果：一次点击可能走“子冒泡 + 自身 handle_event + update 广播”三条路径。
- `list_view.rs:102-105`：`update_absolute_rect` 只更新自己，不递归子行 → 列表在滚动容器里移动后，行 rect 全部停留在旧位置（可见行与可点行错位）。
- `navigation_view.rs:111-118` 同样没有 `in_bubble` 判断；`navigation_view.rs:92-95` 同样不传播坐标。

### P0-5 ScrollContainer 重新布局时丢掉滚动偏移

- `scroll.rs:222-234`（Flex 分支；Stack/Grid/Absolute 同）：`abs_rect = content_rect.x/y + final_rect.x/y`，**没有减 `scroll_x/scroll_y`**。
- 只有 `update` 中 `scroll_changed` 时才补一次 `update_absolute_rect`（`scroll.rs:504-513`）。
- 动态加/删行（`on_children_changed`）会直接 `apply_layout`，偏移不变，内容瞬间跳回未滚动位置。

### P0-6 裁剪体系与批处理混用

- `draw_rect` 只入队顶点（`renderer/mod.rs:741-747`），到 `end_frame` 的 `flush_batch` 才统一提交，此时 `clip_stack` 已被 `pop_clip` 清空、scissor 已恢复全屏 → **纯色矩形完全不受 `push_clip` 影响**。
- `draw_rounded_rect` / `draw_shadow` / `draw_image` 会先 `flush_batch` 再立即绘制（`renderer/mod.rs:749-753, 801-815, 823-836`），所以只有这些“立即绘制”的图元受裁剪。
- 文字：`end_frame` 只在 `cmd.clip` 为 `Some` 时设 scissor（`renderer/mod.rs:385-391`），`None` 时不复位 → **一条被裁剪的文字之后，所有未裁剪文字都会继承上一个裁剪矩形**。Toast / Dialog / 底部工具条文字位于滚动区之外时会被错误裁掉。

影响：滚动内容会越界绘制；TextEditor 选区高亮会盖到编辑框外；Toast/Dialog 文字可能整段消失。这也让“文字不显示”类问题极难定位。

### P0-7 Tabs 把非激活页也交给 hit-test

- `tabs.rs:418-425`：`children()` 只返回激活页（注释也这么写）。
- `tabs.rs:427-431`：`children_mut()` 返回**全部**页面。
- `component.rs:90-96` 的 `handle_event_bubbling` 用的是 `children_mut()`。

影响：内容区一次点击会命中所有重叠的页（`tabs.rs:321-333` 给所有页同一个 content_rect），隐藏页里的按钮会一起触发。注释与实际分发路径相反，属于典型“以为防住了”。

### P0-8 TextEditor：字符/字节口径混用

- `text_editor.rs:270-275`：`move_end` 用 `line.len()`（字节）当字符数累加；而 `prefix_len`/`split_offset` 是字符口径（`249-251`、`116-124`）。
- `text_editor.rs:603-605`：渲染选区时 `line_end = line_start + line.len()`（字节）与字符口径的 `sel_range` 混用。

影响：任意含中文的行，按 End 会跳到错误位置（常常直接跳到下一行/文末），第二行起的选区高亮整体偏移、长度错误。

### P0-9 TextEditor：行尾与空行不画光标，且完全没有滚动

- `text_editor.rs:678-687`：光标用 `for idx in 0..widths.len() { if idx == cur_col }` 绘制；`cur_col == 行字符数`（行尾，最常见）或空行（`widths` 为空）时循环不命中 → 光标消失。
- `scroll_y` 只读不写（`15`、`343`、`597`），没有 MouseScroll 分支、没有 caret-into-view（`scroll.rs` 之外全无赋值）。

影响：长文档只能看到第一屏，光标经常“看不见”，编辑器不可用于真实文本。

### P0-10 Label 按字节截断，中文直接 panic

- `label.rs:225-229`：`if line.len() > 50 { line.truncate(47); }`——字节长度判断、字节位置截断。
- 17 个汉字 = 51 字节，`truncate(47)` 不落在 UTF-8 边界 → panic。
- `label.rs:248-250`：`last.truncate(last.len() - 3)` 同样会 panic（中英混排常见）。

现有测试只用 ASCII 长串（`label.rs:548-553`），恰好绕过。

### P0-11 剪贴板 Win32 unsafe 有三处硬缺陷

- `clipboard.rs:57-58`：`GlobalLock` 的返回值没有判空就 `copy_nonoverlapping` → 空指针写。
- `clipboard.rs:60-62`：`SetClipboardData` 失败被忽略，仍然返回 `true`，且该 HGLOBAL 会泄漏。
- `clipboard.rs:83-86`：读剪贴板靠 `while *ptr.add(len) != 0` 找结尾，没有 `GlobalSize` 上界 → 读到畸形数据会越界。

### P0-12 框架代码里写死了示例应用的业务逻辑

- `component.rs:577-634`：`update_nav_styles` 硬编码 `nav_XX` 的 id 规则、`flame::C50` 等业务配色。
- `app.rs:579-618`：`update_scroll_spy` 硬编码 `main` 与 `sec_hero…sec_presets` 九个分区。
- `app.rs:700-728`：`nav_01 → sec_hero` 的映射写在鼠标点击处理里。

影响：框架与 `examples/showcase.rs` 绑定；别人换个命名就静默失效；这些“通用能力”也无法复用。框架层不应知道任何业务 id。

---

## 三、P1：正确性与一致性

### P1-1 `with_rect` 不同步 `base.size`，flex 下尺寸被静默覆盖

`ComponentBase::with_rect` 会同步 size（`component.rs:276-284`），但各组件自己写的 `with_rect` 只设置 rect：

| 组件 | 位置 | 默认 size | 结果 |
|---|---|---|---|
| Button | `button.rs:110-114` | 120×40 | 传入尺寸被忽略 |
| Label | `label.rs:116-122` | 200×24 | 同上 |
| Select | `select.rs:77-82` | 200×36 | 同上 |
| Checkbox | `checkbox.rs:52-56` | 0×0 | 靠 rect 兜底，碰巧可用 |
| Slider | `slider.rs:68-72` | 0×32 | 宽度永远 auto-grow，`with_rect` 无效 |
| Input | `input.rs:53-57` | 200×36 | Stretch 写法 `with_rect(0,0,0,40)` 不生效 |
| Container | `container.rs:43-47` | 0×0 | `with_rect` 高度被内容尺寸取代 |

因为 `Container` 默认 `flex_col`（`container.rs:30`），最常用的 `root.add_child(btn.with_rect(0,0,300,80))` 会得到 120×40。`Slider` 连 `with_size` 都没有。

### P1-2 透明容器会涂一层页面底色，覆盖父级

`container.rs:505-511`：`background.a < 0.01` 时改用 `bg_primary(theme)` 并实心绘制。所谓“透明容器”实际是“白色/黑色容器”，叠在有背景的父容器上会盖掉父级颜色、阴影和渐变。正确做法是 alpha≈0 直接跳过绘制。

### P1-3 每个圆角矩形/阴影都 flush 一次，draw call 爆炸

`renderer/mod.rs:749-753`：`draw_rounded_rect` 先 `flush_batch` 再画 SDF。卡片背景、边框、阴影（Container 一层阴影就 4 次圆角绘制）、按钮、Tabs 指示器每帧都是独立 draw call。几百个卡片就是上千次 draw call。README 的“高性能”在当前结构下不成立。

### P1-4 Image 组件契约混乱

- `image.rs:229-231`：`size_hint` 只返回图片原始像素，忽略 `base.size`/`rect`，也没有 `with_size` → 大图撑爆布局、小图无法放大、加载失败占位图塌成 1×1。
- `image.rs:198-201`：`set_rect` 把绝对坐标同时写进 `relative_rect`；Absolute 布局下再 `update_absolute_rect` 会二次叠加父偏移 → 每次 resize 图片往右下漂移。
- `image.rs:41-44`：`texture` / `texture_uploaded` 从未写入，`existing_texture` 恒为 `None` → 每帧对整张像素做哈希（`renderer/mod.rs:843-847`）。
- 渲染不乘 `effective_opacity`（`image.rs:252-261`）→ 淡入淡出对图片无效。

### P1-5 Select 下拉只能看 5 项、键盘一按就收起、阴影被自己裁掉

- `scroll_offset` 只在初始化写 0（`select.rs:69`），没有任何地方递增，也没有 MouseScroll 分支；超过 `200/34≈5` 项后永远看不到、点不到。
- `select_option` 末尾无条件 `expanded = false`（`select.rs:136`），键盘 ↓ 选一下就关闭，无法连续浏览。
- `select.rs:482-505` 先 `push_clip` 再画阴影，阴影光晕被裁在框内 → 阴影不可见。
- 全文件零测试。

### P1-6 Tabs 指示器首帧偏右、宽度“粘住”、内容淡入是死代码

- `tabs.rs:301-303`：先用**旧宽度**算 `indicator_x`，再更新宽度；首次 `indicator_width=0` → 指示线从 tab 中心向右伸一半。
- `tabs.rs:393-413`：`size_hint` 回退到上一次的 `rect.w`，窗口缩小时宽度不跟随。
- `content_opacity` 从未参与渲染（`tabs.rs:527-802` 不读），且 `from < 0.1` 的淡入条件在 `from=1.0` 时不成立 → 切换无过渡且白白驱动重绘。

### P1-7 Slider 视觉轨道与取值映射不一致

- 取值按 `style.padding`（默认 0）映射（`slider.rs:93-98`），视觉轨道固定内缩 12px（`slider.rs:207-211`）→ 轨道两端取值偏差约 4%，点住滑块会跳。
- `range(5,5)` 时 `(value-min)/(max-min)` 除零产生 NaN（`slider.rs:218`）；`min > max` 时 `clamp` panic；`range()` 后不重设 value，默认 0.5 可能落在区间外。

### P1-8 焦点与失焦缺失带来的连带问题

- `Select` 点过一次后 `focused` 永真（见 P0-2），之后在别处按 ↑/↓/Space/Esc 仍会操作它。
- `Checkbox` 没有键盘支持、没有禁用支持（不检查 `base.enabled`），Tab 聚焦后无法勾选。
- `Button` 的键盘激活分支（`button.rs:280`）在生产路径上永远进不去。

### P1-9 Toast 会被 dt=0 的更新“秒删”

- `Toast::new` 的 `opacity_anim` 初值为 0（`toast.rs:39`），`is_dismissed` 判定 `current < 0.01`（`toast.rs:115-117`）。
- `app.rs` 在 MouseMove / 键盘 / 点击路径都用 `update(0.0, …)`，`ToastManager::update` 会 `retain(!is_dismissed)`（`toast.rs:283-291`）。
- 弹出后若先来一个 MouseMove（很常见），toast 会在还没画出来时被移除。

### P1-10 Dialog：不是真模态，且回调里弹不出来

- `modal` 字段只有 setter、无消费者（`dialog.rs:50-51,130-134`）。
- 打开时只拦截鼠标（`app.rs:690-692`），键盘仍派发到组件树 → 底层输入框仍可输入。
- `Action::OpenModal / CloseModal / ShowToast`（`event.rs:245-247`）全仓库无生产者、无消费者；`DialogManager` 只在构建时暴露一次，`on_click` 是 `'static` 闭包拿不到它 → **按钮点击无法弹对话框**（Toast 有 `toast_request` 队列，Dialog 没有对应机制）。

### P1-11 child_ops 只通知直接父容器

`child_ops.rs:71-79,88`：找到 parent 后 `parent.on_children_changed()`，不向上通知。向 ScrollContainer 内的 ListView 加行时，外层 Scroll 的 `content_height/max_scroll_y` 不刷新 → 新行滚不到。另：队列是 `thread_local`（`child_ops.rs:38-40`），后台线程调用会永久滞留；找不到 parent 时静默丢弃。

### P1-12 文本“延迟绘制”导致文字永远在最上层

所有文字排队到 `end_frame` 统一绘制（`renderer/mod.rs:927-941`），而图形是立即/分批绘制。任何“后画图形盖住文字”的需求都做不到；组件的规避写法（如 `select.rs:436` 注释）只是权宜。跨组件重叠时会出现文字穿透。

### P1-13 i18n 未接线，且每次 `tr()` 重建全表

- `i18n.rs:100-115`：`map.is_empty()` 时构建 `builtin_translations()` 只放在局部变量里，不回填 `LOCALES`；没调用过 `set_locale` 的应用每次 `tr()` 都重建两张 HashMap。
- 全仓库无任何组件调用 `tr()`，弹窗按钮文案写死中文（`dialog.rs:84,107-116`）→ 切换语言不会改变任何 UI。

### P1-14 `error.rs` 是装饰性模块

`error.rs:3` 声称“库内可能失败的操作都返回 `QcResult`”，但 `QcError/QcResult` 在 `src/` 中除自身定义外零使用；`app.rs` 全 `expect`，`gl_utils.rs` 用 `assert!`，`clipboard` 返回 bool。承诺与行为矛盾。

### P1-15 file_dialog 在 UI 线程开同步模态

`file_dialog.rs:16-32` 用 `rfd` 同步 API，通常从 `on_click`（Button 的 update 内）调用，等于在 winit 事件处理中途重入消息循环。扩展名过滤每个后缀单独一个 filter，名字就是 "png"；保存默认名 `untitled` 且不带扩展名。

### P1-16 多窗口：次窗口输入基本不可用

- `app.rs:913-919`：次窗口 MouseDown/MouseUp 坐标固定 `(0,0)`。
- `app.rs:921-928`：滚轮坐标固定 `(0,0)`。
- 不处理 CharInput / IME / ModifiersChanged；`handle_secondary_event` 末尾无条件 `needs_redraw = true`。
- 次窗口 resize 只改根 rect，不做布局重算。

### P1-17 ListView 点击行号计算可越界

`list_view.rs:159`：`((y - rect.y) / row_height).floor() as usize`，`y < rect.y` 时负数 `as usize` 饱和为 0；`y` 超出底部时 `get_mut` 返回 None（安全），但顶部外会命中第 0 行。

### P1-18 渲染器每帧向本机绝对路径写诊断日志

`renderer/mod.rs:365-368, 379-383, 935-940`、`text/mod.rs:1005-1008`、`input.rs:242-255,408-411`：`E:/Projects/qingcheng_gui/.temp/kb_diag.txt`，每个 >3 字节的文本绘制都 open + write 一次。`.temp/kb_diag.txt` 已 14,603,261 字节。这是未完成的调试代码，必须移除（诊断走 `log::trace!`）。

### P1-19 圆角矩形/阴影的 Z 序与 batch 交互

`draw_rounded_rect` 每次 flush 会打断 batch，但它本身不记录 clip；`draw_sdf_rounded` 直接用当前 scissor。组件里“先画阴影再画背景”的顺序正确，但阴影会越过父容器边界（Container 没有 push_clip）。

### P1-20 事件 `is_broadcast` 与实际分发不一致

`event.rs:229-234` 把 MouseDown/MouseUp 都称为 broadcast，但 `component.rs:448-451` 实际走精确分发。语义与实现相反，是 P0-3 的认知根源，也会误导后续维护者。

### P1-21 Cargo/元数据占位符

`Cargo.toml:5-8`：`authors = ["QingCheng Team <qingcheng@example.com>"]`、`repository = "https://github.com/qingcheng/qingcheng-gui"`。开源发布前必须改成真实仓库与署名（按约定：starrycyq）。

---

## 四、P2：文档、工程与测试

### P2-1 `docs/API_REFERENCE.md` 描述的是另一套 API

几乎整份不可用：`gui_framework::...`（crate 名错误）、`Component::handle_event -> Vec<Event>`（实际 `EventResult`）、`children() -> &[…]`（实际 `Option<&[…]>`）、`FlexLayout/GridLayout/FlexDirection/JustifyContent/AlignItems`、`AnimationController`、`AnimatedProperty`、`EventBus`、`Renderer::clear/set_viewport/draw_triangle`、`utils::math`、`qingcheng::spacing/typography` —— 在 `src/` 中均不存在。

建议：以 rustdoc 为准重建，或标为历史文档并从 README 入口移除。

### P2-2 `AGENTS.md` 的核心示例编译失败

- `AGENTS.md:14-18`：`app.run(|root, toast, dialog| { … })` 只有 3 个参数，实际 4 个（`app.rs:153-156`）。
- `AGENTS.md:59-62`：声称 flex 下 `with_rect` 的 w/h 作为期望尺寸；实际组件级 `with_rect` 不写 size（见 P1-1）。
- `AGENTS.md:64-67`：声称“闭包每帧重建组件树”；实际 `FnOnce` 只调用一次。
- `AGENTS.md:174-176`：`find_by_id` 不存在（实际 `find_component`）。
- `AGENTS.md:231`：`Dialog::add_button` 不存在（实际 `with_buttons`）。
- `AGENTS.md:143`：Stretch 示例 `.with_rect(0,0,0,40)` 不生效。

`AGENTS.md` 是给 agent 看的第一入口，这类错误会让 agent 生成必然编译失败的代码。

### P2-3 `docs/api-manifest.json` 与源码漂移

- 只收录 13 个组件，缺 `Table / TextEditor / ListView / NavigationView`；CLI 的数据源就是它。
- 所有 examples/recipes 都用 3 参数 `App::run`，`qc example` 输出的代码无法编译。
- `Layout::grid(cols, rows)` 不存在；`Slider::new("vol", 0.0, 100.0)` 参数数量错误；`ToastManager::show(Toast)` 类型不符。
- 颜色值过期（flame C500 实际 `#F05A28`，manifest 写 `#E85A2B` 等）。
- `gen_manifest.rs:607-622` 整段覆盖 `components/styles`，会抹掉人工维护内容，与文件注释相反。

### P2-4 组件数量 13/15/17 三套口径

实际 17 个（`widgets/mod.rs:1-16`、`lib.rs:95-101`）。README 说 15，AGENTS 说 13，API_REFERENCE 只写 11，manifest 收 13。`ListView`/`NavigationView` 在多数文档中完全缺失。

### P2-5 README 的功能声明与代码不符

| 声明 | 实际 |
|---|---|
| `App::set_theme` 运行时切换 | `App` 无此方法，只有私有 `AppState::set_theme` |
| `Layout::grid(3,2).gap(8.0)` | 无 `grid()` 构造函数；`gap()` 只作用于 Flex |
| `Animation::new(0.0).target(1.0).speed(10.0)` | 无 `target()/speed()` |
| “10 阶色阶” | flame/growth 为 11 阶，neutral 为 12 阶 |
| “15 个 / 13 个组件” | 17 个 |
| MSRV 1.85+ | `Cargo.toml` 为 1.88 |
| LICENSE badge 指向 `LICENSE` | 仓库只有 `LICENSE-MIT` / `LICENSE-APACHE` |
| “键盘导航 Tab 焦点” | 见 P0-2，实际不可用 |
| “17 种缓动” | 枚举确有 17 个，但文档列表只列 12 种 |

### P2-6 `ARCHITECTURE.md` 把规划写成已实现

SDF 字体/字体图集/GlyphCache、脏矩形、增量布局、对象池、`Layout` trait、`AnimatedProperty`、`src/bin/*`、`ui/components.rs`、`utils/` —— 均不存在。文件树与实际严重不符。建议明确区分“现状”与“规划”。

### P2-7 CI 覆盖不足

- `.github/workflows/ci.yml` 只查 lib+bin 的 clippy，不查 examples；`cargo clippy --all-targets` 目前在 `showcase.rs` 有 83 处 `uninlined_format_args`。
- 不检查 `cargo fmt`：`cargo fmt --check` 有大量 diff（`dashboard_demo.rs` 等）。
- 只在 `windows-latest` 跑，而 README 宣称跨平台，剪贴板却只有 Win32 实现。
- 没有 `cargo doc`、没有 `--release` 构建、没有文档-代码一致性检查。
- `cargo clippy --tests` 有 1 条 warning（`label.rs:512` needless_borrow）。

### P2-8 仓库卫生

- `.cargoconfig.toml`（根目录）文件名错误，cargo 不读取（应为 `.cargo/config.toml`）；内容只有 `git-fetch-with-cli`。
- `src/.coverage`、`src/**/.pytest_cache/`、`examples/.coverage`、`__pycache__` 是本地工具残留，未跟踪但污染工作区；`.gitignore` 未忽略 `.pytest_cache`。
- `examples/test_dashboard_demo.py` 与 `examples/tests/dashboard_demo_test.py` 内容完全相同（SHA256 一致），重复。
- `examples/font_test.rs` 是未跟踪的一次性字体实验（硬编码 `C:/Windows/Fonts/msyh.ttc`），会被 `cargo build --examples` 编进去。
- 工作区遗留调试：`input.rs` 亮绿 24px 实验、5 个文件里的 diag 写盘、多处尾部空行。
- 无 `.gitattributes`，Windows 下 CRLF 警告；无 `rust-toolchain.toml`。
- `.temp/` 下有 14.6MB `kb_diag.txt` 和几十张截图（已被 gitignore，但会拖慢本地操作）。

### P2-9 测试的真实覆盖很低

226 个单测全过，但：

- 绝大多数测试直接构造组件并调用 `update()`，绕开了 `ComponentTree::dispatch_event` 的真实分发；MouseUp 卡死、Tabs 双发、焦点广播这些核心缺陷都测不到。
- `Select`、`Tabs`、`Image`、`ListView`、`NavigationView` 基本零测试（或只有静态构造测试）。
- 中文截断、`with_rect` + flex、Slider 端点、滚动偏移、clip 行为均无测试。
- `examples/dashboard_demo.rs:12-13` 注释声称“每帧刷新标签”，但 `FnOnce` 只构建一次，示例行为与注释不符。

---

## 五、“输入框文字不显示”专项（仍未闭环）

已知证据（`.temp/kb_diag.txt`，绿色 24px 实验）：

- 文本命令已生成：`text="asdasdasdas" pos=(32.0,375.6) clip=None`，在 9 条命令中排第 8。
- 字形纹理正常：`w=180 h=31 nonzero=1875`。
- 值正常：`value="asdasdasdas" focused=true`。
- 同一帧中 `pos=(16.0,17.2)` 的标题、带 clip 的列表行、以及同 y 的 `+ 添加` 都能显示。

因此可排除：字体加载、字形光栅化、纹理上传、文本入队、坐标越界（同 y 的另一条文字可见）。

尚未排除的三个状态问题（都已确认是真实 bug，但需实验判定是否为本问题的直接原因）：

1. `end_frame` 对 `clip=None` 的文字不复位 scissor（P0-6），会继承上一条文字的裁剪矩形；
2. `render_main_text` 末尾 `disable(BLEND)`（`text/mod.rs:900`），而 `end_frame` 只在循环外 `enable(BLEND)` 一次 → 第 2 条及之后的文字都在关闭混合的状态下绘制；
3. 文本 `ty` 用 14px 度量、实际按 24px 绘制（仅实验引入的偏移）。

建议的决定性实验（30 分钟内可完成）：

- 在 `end_frame` 每条命令前统一 `enable(BLEND)`，且 `clip=None` 时 `scissor(0,0,w,h)`；
- 在绘制输入框文字后立即 `glReadPixels` 该矩形区域，统计非背景像素：>0 说明“画上了但被盖/被裁”，=0 说明“根本没画到帧缓冲”，可直接二分定位。

---

## 六、建议修复顺序

按“解除阻塞 → 修正语义 → 补齐能力 → 收尾”的顺序，分四批，每批都可独立验收：

**第 1 批：清理与止血（半天）**
1. 移除全部 `kb_diag` 写盘与绿色实验，恢复 Input 样式；
2. 删除 `examples/font_test.rs`、重复 py 文件、`src` 下的 `.coverage/.pytest_cache`，修正 `.cargoconfig.toml`；
3. `cargo fmt` + 把 `cargo fmt --check`、`clippy --all-targets` 加进 CI（先把 showcase 的 83 处格式化警告清掉）。

**第 2 批：渲染与事件正确性（2–3 天）**
4. `end_frame` 每条文字前重置 BLEND/scissor（修 P0-6、P1-18）；
5. 引入指针捕获或统一释放状态（修 P0-3）；
6. Tabs `children_mut` 只暴露激活页（修 P0-7）；
7. Label 截断改为按字符边界（修 P0-10）；
8. 剪贴板三处 unsafe 修正（修 P0-11）。

**第 3 批：布局与容器语义（3–5 天）**
9. 统一 `with_rect/with_size` 语义（修 P1-1）；
10. ScrollContainer 布局保留滚动偏移、内容尺寸随子级变化重算、裁剪与命中一致（修 P0-5、P1-11）；
11. ListView / NavigationView 坐标传播 + `in_bubble`（修 P0-4）；
12. Image / Tabs / Select / Slider 的契约与交互修正（P1-4~P1-7）。

**第 4 批：能力补齐（1–2 周）**
13. App 运行时更新通道（tick、定时器、find_mut、主题切换）（修 P0-1）；
14. 焦点模型（FocusIn/Out 定向投递、可聚焦标记）（修 P0-2）；
15. Dialog 请求队列 + 真模态；TextEditor 文本模型重做（字符口径、滚动、IME preedit、undo）；
16. 框架去 demo 化；
17. 文档重写：AGENTS.md 首例、API_REFERENCE（或删）、manifest 重新生成 + CI 校验。

---

## 七、附：复核后不成立的疑点

为避免过度返工，以下说法经查证**不成立或影响可忽略**：

- 字体光栅化：`fontdue` 对「开/始/A」均能产出非零位图，纹理上传参数正确（`R8/RED/UNPACK_ALIGNMENT=1`）。
- 文本 Z 序：`end_frame` 确实先 flush 全部几何再画文字，文字不会被后画的矩形盖住。
- 布局引擎的 wrap 行高/对齐：`test_wrap_align_*` 的断言与实现一致。
- `draw_text` 的纹理缓存按 `text+size+font+spacing` 作 key，命中与淘汰逻辑正确（128 上限，LRU）。
- MouseDown/MouseUp 的 hit-test 逆序（后添加的先命中）与 `contains` 半开区间语义正确。
- SDF 圆角/阴影着色器本身工作正常（视觉效果已由示例验证）。

---

## 八、修复进展（同日，未提交）

### 已完成

- **P0-9 文字渲染状态 bug**：`end_frame` 每条文字前重设 BLEND；`clip=None` 时显式恢复全屏 scissor；`push_clip/pop_clip` 入口 flush 批处理顶点，纯色矩形也受裁剪。
- **P0-2 焦点**：`Component` 新增 `is_focusable/set_focused`，`ComponentTree::focus` 互斥转移，Tab 走 `focus_next/focus_prev`；6 个交互组件实现焦点标记。
- **事件与拖拽态**：新增 `Event::PointerRelease`，MouseUp 后与失焦/离开窗口时广播，Button/Checkbox/Slider/Scroll/TextEditor 幂等复位。
- **P0-1 运行时更新通道**：新增 `AppHandle`（可克隆、`Send + Sync`）+ 命令队列 + winit 用户事件唤醒；支持改文本/值/样式/显隐/尺寸、增删子组件、滚动到子组件、切主题、toast、弹窗、重绘、退出。`dashboard_demo` 的滑块可实时刷新数值标签，`showcase` 的侧边栏跳转与高亮改由应用自己实现。
- **框架去 demo 化**：删除 `ComponentTree::update_nav_styles`、`App` 的 `update_scroll_spy` / `active_nav` / `scroll_dirty`、`nav_01..09 → sec_*` 硬编码跳转。
- **组件缺陷**：Tabs 指示器改为跟随文字宽度并收进标签栏；`with_rect` 同步 `base.size`；Select/Slider/Scroll/Tabs/ListView/NavigationView 的布局、裁剪、事件分发与滚动修复（详见工作区 diff）。
- **文档**：`api-manifest.json` 重新生成（17 个组件）；`AGENTS.md` 修正 4 参数 `run`、组件数、`find_component`、Dialog 按钮 API，新增 AppHandle 与 ListView/NavigationView；`README.md` 修正组件数与列表、`Layout::grid`/`stack`、Animation 示例、主题能力表述；`COMPONENT_GUIDE.md` 补 ListView/NavigationView；`API_REFERENCE.md` 按源码全量重写。
- **API 补齐**：新增 `Layout::grid/stack/absolute/gap_xy` 并让 `gap` 对 Grid 生效；新增 `Component::set_text` 覆盖（Input/Badge）；`Renderer::dump_framebuffer_png` 与 `QINGCHENG_DUMP` 调试导出。

### 复核结论修正

- **「修复后白屏」不成立**：HEAD 版本同样白屏；帧缓冲导出显示渲染完全正常（`glReadPixels` 读到正确像素、无 GL 错误）。用户在真实桌面环境运行确认显示正常，白屏只是脚本启动方式导致的环境现象。后续视觉验证改用帧缓冲导出。

### 本轮收尾

- `Cargo.toml` 的 authors / repository 改为真实信息（`starrycyq`、`github.com/starrycyq/qingcheng-gui`）；README 的 LICENSE 徽章改指 `LICENSE-MIT`。
- CI 增加 `cargo fmt --all -- --check`，clippy 改为 `--all-targets`（lib + tests + examples）。

### 第二轮：能力补齐

- **Dialog 真模态**：`Dialog::is_modal()` / `contains_point()`、`DialogManager::is_modal_active()` / `hit_test()`；`App` 在分发前拦截——模态时鼠标移动不进入组件树，点击只命中对话框，键盘（含 Tab/Esc/Enter）、字符输入、IME 预编辑与提交都不下发给组件；非模态对话框只吃落在自身矩形内的点击，且 MouseUp 一定送达对话框，避免 `pressed_button` 卡住。
- **修复对话框尺寸为 0 的缺陷**：`Dialog::new` 只写 `base.size`（不在组件树中，无人调用 `set_rect`），而 `centered_rect` 读的是 `base.rect` → 宽高恒为 0，既画不出也点不中。改为优先读 `base.size`，并补 `test_dialog_has_non_zero_size` 回归；另用一个临时示例经 `DialogManager` 真实弹窗并导出帧缓冲，实测窗口 900×700（125% DPI）下对话框落在 313..811 × 313..561 像素（≈ 400×200 逻辑像素居中），遮罩覆盖全窗，确认不再为 0。
- **TextEditor 撤销/重做**：`EditorSnapshot` 快照 + `EditKind { Insert, Delete, Discrete }`；栈上限 100，同类连续编辑 0.8s 内合并为一步；`undo()/redo()/can_undo()/can_redo()` 公开；Ctrl+Z / Ctrl+Shift+Z / Ctrl+Y 绑定；粘贴、删选区、IME 提交用 `edit_as_one()` 包成单一撤销单元；`set_text()` 清空撤销栈。
- **TextEditor IME 预编辑**：`Event::ImePreedit` 只写 `preedit`，不写正文、不动光标；渲染为淡底 + 下划线 + 停在预编辑末尾的光标；`ImeCommit` 后清空并成为一次可撤销编辑；失焦清空。逐像素核对帧缓冲导出，确认下划线与光标均实际绘制（此前“没有下划线”是裁剪区域误判）。
- **事件路径端到端测试**：新增 `tests/event_paths.rs`（11 例），全部经 `ComponentTree::dispatch_event` 真实分发，覆盖点击/释放越界/隐藏组件/滑杆按位置取值与拖拽/Tabs 切页/Tab 焦点路由/滚轮滚动/`with_rect` 与 Flex 尺寸/模态遮罩不穿透；为此给 `Component` 增加默认方法 `scroll_offset()` 以便断言滚动位置。
- **文档同步**：`API_REFERENCE.md` 补 TextEditor 撤销重做与 IME 预编辑语义、Dialog 模态语义与新方法。

### 第三轮：继续深挖出的缺陷

不看测试是否通过，而是按「用户实际会怎么操作」重走一遍，又发现 5 个此前没覆盖到的问题：

1. **回车后继续打字回到上一行**：`insert_newline` 的光标算成 `prefix_len(line) + col`，指向换行符**之前**。表现是「a|b」中按回车再打 X，得到 `aX\nb` 而不是 `a\nXb`。原有测试只断言了文本内容，没断言光标，所以一直没暴露。已改为落在新行行首，并补 `test_editor_type_after_newline_stays_on_new_line`。
2. **CRLF 未归一化**：Windows 剪贴板和 IME 提交常见 `\r\n`，`insert_char` 只把 `\n` 当换行，`\r` 作为普通字符进入行内容——看不见，却让字符口径的光标/选区/`text()` 全部错位。`new`/`set_text`/粘贴/文件拖入/IME 提交统一走 `normalize_newlines`，`insert_char` 丢弃其余控制字符。
3. **单行 Input 会接收控制字符**：粘贴或输入法提交里的 `\r`、`\t`、NUL 会进入 `value`。已改为直接丢弃。
4. **模态弹窗吞掉 MouseUp 导致底层组件卡按下态**：若弹出模态框时某组件正处于按下/拖拽/选区状态，释放事件只给了对话框，底层 `pressed`/`dragging` 永远不复位。模态分支现在在 MouseUp 时补广播一次 `Event::PointerRelease`。
5. **点空白处不清焦点**：`dispatch_event` 只把 MouseDown 发给命中的组件，Input 里「点外部则失焦」的分支实际是死代码，于是点完空白或按钮后光标和 IME 焦点仍留在旧输入框，继续打字还进旧框。新增 `ComponentTree::clear_focus()`，应用层在 MouseDown 未产生 `RequestFocus` 时清焦并 `set_ime_allowed(false)`；补测试 `test_clear_focus_releases_focus`、`clicking_non_text_area_produces_no_focus_request`。

### 第四轮：补齐三个功能缺口

- **Input 编辑能力**：方向键左右、Home/End、Delete、点击定位光标（按实测字符宽度命中字符边界）、Shift+方向键 / 拖拽选字、Ctrl+A 全选、Ctrl+C 复制 / Ctrl+X 剪切 / Ctrl+V 粘贴（多行文本里换行/制表统一转空格）、选区高亮。渲染改用 render 时实测的每字符真实宽度（之前用 0.6×字号估算，长文本光标越走越偏），并加了横向滚动保证光标始终可见、裁剪保证文字不溢出。
- **Dialog 键盘导航**：Tab / Shift+Tab 在按钮间循环（首尾回绕），Enter 触发当前焦点按钮（之前固定触发 primary，键盘用户只能靠鼠标），新增按钮焦点环高亮；点击按钮也会把焦点同步过去。
- **IME 候选窗跟随光标**：`Component` 新增默认方法 `ime_caret_rect()`，Input 返回光标所在列（含横向滚动与 preedit 宽度），TextEditor 返回当前行光标位置（含纵向滚动）；`AppState` 每帧 `sync_ime_caret()` 只在「该不该启用 / 位置是否变化」时调系统 API。聚焦切换、点空白失焦、光标移动、滚动都会反映到下一帧。
- 视觉验证：临时示例导出帧缓冲，两个输入框的长文本完整可读、无裁切溢出、对齐规整。
- **全 API 冒烟测试**：新增 `tests/smoke.rs`（4 例）——17 个组件全部链式构造器接满 + 全事件变体电池（含修饰键组合）喂给 `update`/`dispatch_event`，断言不崩溃；另覆盖 ComponentTree 焦点/查找/布局/主题、DialogManager/ToastManager 全 show_*、Layout/Rgba/Animation/Style/Action 全变体。写它时编译期就逼着把每个 API 的真实签名核对了一遍（`Action::Toggled` 的字段是 `state` 不是 `checked`、`TextAlign` 在 prelude 不在 widgets 等）。
- **手动功能演示**：新增 `examples/feature_test.rs`，按 Input 编辑 / TextEditor 撤销重做 / Dialog 模态键盘导航 / 焦点与 IME 跟随四块组织，供人工实测真机行为（IME 候选窗、剪贴板）。

### 第五轮：补齐边界情景

- **Table 点击选中行**：新增 `selected: Option<usize>` + `on_select` 回调 + `row_at()` 命中检测；点击数据行选中（橙色淡底高亮），点表头/空白取消选中；补 3 个测试。
- **Scroll 拖拽滚动条**：代码已实现（MouseDown 在滚动条上 → dragging，MouseMove 跟随，MouseUp/PointerRelease 停止），补 4 个测试（拖拽、PointerRelease 兜底、滚轮、clamp 到 max）。写测试时发现 `auto_content_size` 在无子组件时会把 content_height 清零 → max_scroll_y 归零 → scroll_y 被 clamp 回 0，测试必须加子组件才稳定。
- **Select 键盘导航**：代码已实现（Up/Down/Enter/Space/Escape），补 5 个测试（导航/越界/Space 展开/Escape 收起/失焦收起）。写测试时发现未展开时 Down 只展开不导航，测试先 Space 展开再导航。
- **PointerRelease 幂等复位**：补端到端测试验证 Button 的 pressed 和 ScrollContainer 的 dragging 在 PointerRelease 后复位，MouseUp 不再触发点击。

### 第六轮：实测暴露的 API 毛刺修复

workbench 应用实测暴露了六个框架层毛刺，全部修复：

1. **Flex/Stack/Grid 布局跳过隐藏子组件**：之前 `set_visible(false)` 的子组件仍占布局空间，页面切换会抖。现在三种布局都过滤不可见子组件，只对可见子组件计算位置和尺寸。
2. **`remove_descendant` 递归删除**：`remove_child` 只查直接子组件，删嵌套组件要先收集 id 逐个删。新增 `Component::remove_descendant` 默认方法（Container 覆盖为递归），`AppHandle::remove_descendant` 命令。
3. **`Label::new` 接受 `String`**：之前只收 `&str`，`format!` 出来的 String 得先绑变量。改为 `impl Into<String>`。
4. **`ScrollContainer::with_layout` builder**：跟其他组件链式风格一致，不用事后 `scroll.base.layout = ...`。
5. **`Style::auto_theme()` + `resolve_colors`**：样式标记为「主题自动」后，render 时从当前主题解析颜色（`qingcheng::resolve_colors(&style, theme)`），切换主题后无需逐个 `update_style`。
6. **Select 点击产出 `RequestFocus`**：之前点击展开后不产出 RequestFocus，`handle_mouse_click` 调 `clear_focus` → `set_focused(false)` → `expanded=false`，下拉框立刻收起。加上 RequestFocus 后焦点保留，下拉框保持展开。
7. **Container `hit_test` 递归检查子组件**：容器高度为 0 时（size_hint 不算子组件），子组件在 rect 外，点击命不中。现在 hit_test 也递归检查子组件。

### 仍待处理

1. 无障碍能力（当前明确不支持，未规划）；
2. 视觉回归仍靠人工查看帧缓冲导出，尚无自动截图比对基线。

> 本报告随修复进展更新；源码改动仍在工作区，尚未提交。

> AI生成
