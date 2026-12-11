//! 应用框架 - 封装窗口、OpenGL、事件循环，提供开箱即用的 App API
//!
//! ```rust,no_run
//! use qingcheng_gui::prelude::*;
//!
//! App::new("我的应用", 800, 600).run(|root, toast, _dialog, _toast_req| {
//!     let mut btn = Button::new("btn", "点我")
//!         .with_rect(50.0, 50.0, 120.0, 40.0)
//!         .on_click(|| println!("Hello!"));
//!     root.add_child(Box::new(btn));
//! });
//! ```

use std::num::NonZeroU32;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use glow::Context;
use glutin::config::ConfigTemplateBuilder;
use glutin::context::{
    ContextApi, ContextAttributesBuilder, NotCurrentGlContext, PossiblyCurrentContext,
    PossiblyCurrentGlContext, Version,
};
use glutin::display::{GetGlDisplay, GlDisplay};
use glutin::surface::{GlSurface, Surface, SurfaceAttributesBuilder, SwapInterval, WindowSurface};
use glutin_winit::DisplayBuilder;
use raw_window_handle::HasWindowHandle;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{CursorIcon, Window, WindowId};

use crate::framework::{
    Action, Component, ComponentTree, Event, Key, Modifiers, MouseButton, Rect, qingcheng,
};
use crate::renderer::Renderer;
use crate::ui::widgets::{Container, Dialog, DialogManager, ToastManager, ToastType};

// ==================== 窗口配置 ====================

/// 窗口配置
#[derive(Clone)]
pub struct WindowConfig {
    /// 窗口标题
    pub title: String,
    /// 窗口宽度（逻辑像素）
    pub width: u32,
    /// 窗口高度（逻辑像素）
    pub height: u32,
    /// 清屏背景色 [r, g, b, a]
    pub background: [f32; 4],
    /// 自定义字体路径，为 None 时自动探测系统字体
    pub font_path: Option<String>,
    /// 是否可调整大小
    pub resizable: bool,
    /// 是否在窗口标题中显示 FPS/渲染耗时（开发诊断用，默认关闭）
    pub show_fps_in_title: bool,
    /// 当前主题模式
    pub theme: crate::framework::qingcheng::Theme,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            title: "清诚 GUI".to_string(),
            width: 800,
            height: 600,
            background: crate::framework::qingcheng::dark::BG_PRIMARY.to_array(),
            font_path: None,
            resizable: true,
            show_fps_in_title: false,
            theme: crate::framework::qingcheng::Theme::Light,
        }
    }
}

// ==================== App 构建器 ====================

/// 应用程序入口
///
/// # Example
///
/// ```rust,no_run
/// use qingcheng_gui::prelude::*;
///
/// App::new("Demo", 800, 600)
///     .background([0.95, 0.95, 0.97, 1.0])
///     .run(|root: &mut Container, _toast, _dialog, _toast_req| {
///         let label = Label::new("hello", "Hello World!")
///             .with_rect(20.0, 20.0, 200.0, 30.0);
///         root.add_child(Box::new(label));
///     });
/// ```
pub struct App {
    config: WindowConfig,
    /// 次窗口配置（None = 单窗口）
    secondary: Option<(WindowConfig, SecondaryBuilder)>,
    /// 运行时句柄（run 前可取，供回调/后台线程驱动组件树）
    handle: crate::app_handle::AppHandle,
}

impl App {
    /// 创建新的应用程序
    pub fn new(title: &str, width: u32, height: u32) -> Self {
        let config = WindowConfig {
            title: title.to_string(),
            width,
            height,
            ..Default::default()
        };
        let toast_request: Arc<Mutex<Option<(String, ToastType)>>> = Arc::new(Mutex::new(None));
        let handle = crate::app_handle::AppHandle::new(config.theme, toast_request);
        Self {
            config,
            secondary: None,
            handle,
        }
    }

    /// 取一份运行时句柄（可克隆、可跨线程）。
    ///
    /// 必须在 `run` 之前调用：`run` 会消费 `App`。
    /// 句柄方法只排队改动，框架在下一帧统一应用。
    pub fn handle(&self) -> crate::app_handle::AppHandle {
        self.handle.clone()
    }

    /// 注册次窗口（详情面板/工具箱等）。builder 与主窗口 run 闭包签名一致。
    pub fn with_secondary(
        mut self,
        title: &str,
        width: u32,
        height: u32,
        build_ui: impl FnOnce(
            &mut Container,
            &mut ToastManager,
            &mut DialogManager,
            &Arc<Mutex<Option<(String, ToastType)>>>,
        ) + 'static,
    ) -> Self {
        self.secondary = Some((
            WindowConfig {
                title: title.to_string(),
                width,
                height,
                ..Default::default()
            },
            Box::new(build_ui),
        ));
        self
    }

    /// 设置清屏背景色
    pub fn background(mut self, color: [f32; 4]) -> Self {
        self.config.background = color;
        self
    }

    /// 指定自定义字体路径（跳过系统字体探测）
    #[allow(dead_code)]
    pub fn font(mut self, path: impl Into<String>) -> Self {
        self.config.font_path = Some(path.into());
        self
    }

    /// 设置主题模式（亮色/暗色）
    pub fn with_theme(mut self, theme: crate::framework::qingcheng::Theme) -> Self {
        self.config.theme = theme;
        self
    }

    /// 在窗口标题栏显示 FPS / 渲染耗时（默认关闭，避免覆盖应用的标题）
    pub fn show_fps(mut self, show: bool) -> Self {
        self.config.show_fps_in_title = show;
        self
    }

    /// 运行应用
    ///
    /// `build_ui` 接收根容器和 toast/dialog 管理器，用于构建界面
    pub fn run(
        self,
        build_ui: impl FnOnce(
            &mut Container,
            &mut ToastManager,
            &mut DialogManager,
            &Arc<Mutex<Option<(String, ToastType)>>>,
        ) + 'static,
    ) {
        // 初始化日志
        let _ = env_logger::try_init();

        let event_loop: EventLoop<UserEvent> = EventLoop::with_user_event()
            .build()
            .expect("无法创建事件循环");
        event_loop.set_control_flow(ControlFlow::Wait);

        // 把唤醒器交给句柄：后台线程改完 UI 后能立即触发重绘
        self.handle.attach_proxy(event_loop.create_proxy());

        let mut state = AppState::new(self.config, self.secondary, self.handle, build_ui);
        event_loop.run_app(&mut state).expect("事件循环异常退出");
    }
}

// ==================== 内部运行时状态 ====================

/// 用户事件：目前只有“唤醒重绘”
#[derive(Debug, Clone, Copy)]
pub enum UserEvent {
    Wake,
}

type UiBuilder = Box<
    dyn FnOnce(
            &mut Container,
            &mut ToastManager,
            &mut DialogManager,
            &Arc<Mutex<Option<(String, ToastType)>>>,
        ) + 'static,
>;

type SecondaryBuilder = Box<
    dyn FnOnce(
            &mut Container,
            &mut ToastManager,
            &mut DialogManager,
            &Arc<Mutex<Option<(String, ToastType)>>>,
        ) + 'static,
>;

/// 次窗口（独立 GL 资源，按 window_id 路由事件）
struct SecondaryWindow {
    window: Window,
    gl_context: PossiblyCurrentContext,
    gl_surface: Surface<WindowSurface>,
    renderer: Renderer,
    tree: ComponentTree,
    toast_manager: ToastManager,
    dialog_manager: DialogManager,
    needs_redraw: bool,
}

impl SecondaryWindow {
    fn render(&mut self) {
        // ★ 渲染前激活本窗口 GL context（两个窗口 context 互相切换）
        let _ = self.gl_context.make_current(&self.gl_surface);
        let physical_size = self.window.inner_size();
        let logical_w = physical_size.width as f32;
        let logical_h = physical_size.height as f32;
        self.renderer.begin_frame(
            physical_size.width as f32,
            physical_size.height as f32,
            logical_w,
            logical_h,
            [0.95, 0.95, 0.97, 1.0],
        );
        self.tree.render(&mut self.renderer);
        self.toast_manager.render(&mut self.renderer);
        self.dialog_manager.render(&mut self.renderer);
        self.renderer.end_frame();
        let _ = self.gl_surface.swap_buffers(&self.gl_context);
    }
}

struct AppState {
    config: WindowConfig,
    build_ui: Option<UiBuilder>,
    /// 运行时句柄（与业务代码持有的是同一个 Arc）
    handle: crate::app_handle::AppHandle,

    // 主窗口 GL 资源
    window: Option<Window>,
    gl_context: Option<PossiblyCurrentContext>,
    gl_surface: Option<Surface<WindowSurface>>,
    renderer: Option<Renderer>,
    /// 主窗口 id（事件路由用，None = 尚未创建）
    main_window_id: Option<winit::window::WindowId>,

    // 次窗口（详情面板等，None = 单窗口）
    secondary: Option<SecondaryWindow>,
    /// 待创建的次窗口配置（resumed 时初始化）
    pending_secondary: Option<(WindowConfig, SecondaryBuilder)>,

    // UI 状态（主窗口）
    component_tree: ComponentTree,
    toast_manager: ToastManager,
    dialog_manager: DialogManager,
    /// Toast 请求——事件回调通过此机制触发 toast（回调是 'static，不能直接捕获 &mut ToastManager）
    pub toast_request: Arc<Mutex<Option<(String, crate::ui::widgets::ToastType)>>>,

    // 输入状态
    mouse_x: f32,
    mouse_y: f32,
    /// 鼠标左键是否按下（用于滚动条拖拽时触发 60fps 重绘）
    mouse_left_down: bool,
    ctrl_pressed: bool,
    shift_pressed: bool,
    alt_pressed: bool,

    // 时间与动画
    last_time: Instant,
    last_frame_time: Instant,
    needs_redraw: bool,
    force_redraw_frames: u32,
    frame_count: u64,
    is_occluded: bool,

    // 渲染耗时统计（诊断用，标题栏显示）
    render_time_ms: f32,
    render_time_max_ms: f32,

    // 缩放因子
    scale_factor: f32,

    // IME 候选窗跟随光标：是否已启用 + 上次设置的区域（避免每帧重复调系统 API）
    ime_allowed: bool,
    last_ime_caret: Option<(i32, i32, i32)>,

    // 当前主题
    #[allow(dead_code)]
    current_theme: crate::framework::qingcheng::Theme,
}

/// 从事件回调中触发 toast 提示
/// 事件回调是 'static 闭包，不能直接捕获 &mut ToastManager。
/// 使用此方法从回调中请求 toast，框架会在下一帧 update 中处理。
///
/// # Example
/// ```rust,no_run
/// use qingcheng_gui::prelude::*;
/// use qingcheng_gui::ui::widgets::ToastType;
/// use std::sync::{Arc, Mutex};
///
/// // 在 run 闭包外持有 toast_request：
/// let toast_request: Arc<Mutex<Option<(String, ToastType)>>> = Arc::new(Mutex::new(None));
///
/// // 在回调中：
/// request_toast(
///     Arc::clone(&toast_request),
///     "保存成功".to_string(),
///     ToastType::Success,
/// );
/// ```
pub fn request_toast(
    toast_request: Arc<Mutex<Option<(String, ToastType)>>>,
    message: String,
    toast_type: ToastType,
) {
    *toast_request.lock().unwrap() = Some((message, toast_type));
}

impl AppState {
    fn new(
        config: WindowConfig,
        secondary: Option<(WindowConfig, SecondaryBuilder)>,
        handle: crate::app_handle::AppHandle,
        build_ui: impl FnOnce(
            &mut Container,
            &mut ToastManager,
            &mut DialogManager,
            &Arc<Mutex<Option<(String, ToastType)>>>,
        ) + 'static,
    ) -> Self {
        let theme = config.theme;
        // toast 通道与句柄共用同一个 Arc，回调里不管是走句柄还是走第 4 个参数都能生效
        let toast_request = handle.toast_request();
        Self {
            config,
            build_ui: Some(Box::new(build_ui)),
            handle,
            secondary: None,
            pending_secondary: secondary,
            main_window_id: None,
            window: None,
            gl_context: None,
            gl_surface: None,
            renderer: None,
            component_tree: ComponentTree::new(),
            toast_manager: ToastManager::new(),
            dialog_manager: DialogManager::new(),
            toast_request,
            mouse_x: 0.0,
            mouse_y: 0.0,
            mouse_left_down: false,
            ctrl_pressed: false,
            shift_pressed: false,
            alt_pressed: false,
            last_time: Instant::now(),
            last_frame_time: Instant::now(),
            needs_redraw: false,
            force_redraw_frames: 2,
            frame_count: 0,
            is_occluded: false,

            render_time_ms: 0.0,
            render_time_max_ms: 0.0,
            scale_factor: 1.0,
            ime_allowed: false,
            last_ime_caret: None,
            current_theme: theme,
        }
    }

    // ==================== GL 初始化 ====================

    fn init_gl(&mut self, event_loop: &ActiveEventLoop) {
        let window_attributes = Window::default_attributes()
            .with_title(&self.config.title)
            .with_inner_size(winit::dpi::LogicalSize::new(
                self.config.width,
                self.config.height,
            ))
            .with_resizable(self.config.resizable)
            .with_visible(false);

        let display_builder = DisplayBuilder::new().with_window_attributes(Some(window_attributes));

        let (window, gl_config) = display_builder
            .build(
                event_loop,
                ConfigTemplateBuilder::new()
                    .with_multisampling(4)
                    .with_depth_size(24),
                |mut configs| {
                    configs
                        .next()
                        .expect("无法找到合适的 OpenGL 配置，请检查显卡驱动")
                },
            )
            .expect("无法创建窗口");

        let window = window.expect("窗口创建失败");
        self.scale_factor = window.scale_factor() as f32;

        let raw_handle = window.window_handle().expect("无法获取窗口句柄").as_raw();
        let gl_display = gl_config.display();

        let context_attributes = ContextAttributesBuilder::new()
            .with_context_api(ContextApi::OpenGl(Some(Version::new(3, 3))))
            .build(Some(raw_handle));

        let not_current = unsafe {
            gl_display
                .create_context(&gl_config, &context_attributes)
                .expect("无法创建 OpenGL 上下文")
        };

        let physical_size = window.inner_size();
        let surface_attrs = SurfaceAttributesBuilder::<WindowSurface>::new().build(
            raw_handle,
            NonZeroU32::new(physical_size.width).expect("窗口宽度无效"),
            NonZeroU32::new(physical_size.height).expect("窗口高度无效"),
        );

        let surface = unsafe {
            gl_display
                .create_window_surface(&gl_config, &surface_attrs)
                .expect("无法创建窗口表面")
        };

        let context = not_current
            .make_current(&surface)
            .expect("无法激活 OpenGL 上下文");

        // 启用垂直同步
        let _ = surface.set_swap_interval(
            &context,
            SwapInterval::Wait(NonZeroU32::new(1).expect("Swap interval must be > 0")),
        );

        let gl = unsafe {
            Context::from_loader_function(|s| {
                gl_display.get_proc_address(&std::ffi::CString::new(s).unwrap())
            })
        };

        // 确定字体路径
        let font_path = self
            .config
            .font_path
            .clone()
            .or_else(crate::text::find_system_font);

        let mut renderer = if let Some(ref path) = font_path {
            Renderer::with_font(gl, path)
        } else {
            // 跨平台兜底字体路径
            #[cfg(target_os = "windows")]
            let fallback = "C:/Windows/Fonts/arial.ttf";
            #[cfg(target_os = "macos")]
            let fallback = "/Library/Fonts/Arial.ttf";
            #[cfg(target_os = "linux")]
            let fallback = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf";
            #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
            let fallback = "arial.ttf";
            Renderer::with_font(gl, fallback)
        };
        renderer.set_scale_factor(self.scale_factor);

        // 构建 UI
        let mut root = Container::new("root")
            .with_rect(
                0.0,
                0.0,
                self.config.width as f32,
                self.config.height as f32,
            )
            .with_layout(crate::framework::Layout::flex_col());

        root.base.style.background = qingcheng::neutral::C50;

        if let Some(build) = self.build_ui.take() {
            build(
                &mut root,
                &mut self.toast_manager,
                &mut self.dialog_manager,
                &self.toast_request,
            );
        }

        self.component_tree.set_root(Box::new(root));

        self.component_tree
            .resize_root(self.config.width as f32, self.config.height as f32);

        // 显示欢迎信息
        log::info!(
            "清诚 GUI 初始化完成 - {}x{}",
            self.config.width,
            self.config.height
        );

        self.window = Some(window);
        self.gl_context = Some(context);
        self.gl_surface = Some(surface);
        self.renderer = Some(renderer);
    }

    // ==================== 渲染 ====================

    fn render_frame(&mut self) {
        // ★ 多窗口：渲染前显式激活本窗口 GL context（次窗口渲染会切走 context，
        // 不 make_current 则 GL 命令落空 → 黑屏闪烁）
        if let (Some(surface), Some(context)) = (&self.gl_surface, &mut self.gl_context) {
            let _ = context.make_current(surface);
        }
        // 静默失败链修复：GL 未初始化时 panic，不留空白窗口
        let (Some(renderer), Some(surface), Some(context), Some(window)) = (
            self.renderer.as_mut(),
            self.gl_surface.as_ref(),
            self.gl_context.as_ref(),
            self.window.as_ref(),
        ) else {
            panic!(
                "render_frame called before GL initialization — \
                    renderer={:?}, surface={:?}, context={:?}, window={:?}. \
                    This is a bug: init_gl must complete before the event loop runs.",
                self.renderer.is_some(),
                self.gl_surface.is_some(),
                self.gl_context.is_some(),
                self.window.is_some()
            );
        };
        let physical_size = window.inner_size();
        let logical_width = physical_size.width as f32 / self.scale_factor;
        let logical_height = physical_size.height as f32 / self.scale_factor;

        renderer.begin_frame(
            physical_size.width as f32,
            physical_size.height as f32,
            logical_width,
            logical_height,
            self.config.background,
        );

        let render_start = std::time::Instant::now();

        // 正常渲染
        self.component_tree.render(renderer);
        self.toast_manager.render(renderer);
        self.dialog_manager.render(renderer);

        // 调试渲染（如果开启）
        if renderer.is_debug_mode() {
            self.component_tree.debug_render(renderer, 0);
            // 绘制网格（可选）
            // renderer.draw_debug_grid(50.0);
        }

        renderer.end_frame();

        // 渲染耗时统计（诊断性能，标题栏显示）
        let render_ms = render_start.elapsed().as_secs_f32() * 1000.0;
        self.render_time_ms = render_ms;
        if render_ms > self.render_time_max_ms {
            self.render_time_max_ms = render_ms;
        }

        // 每 30 帧更新一次标题（仅开发诊断开启时；默认不篡改应用标题）
        self.frame_count += 1;
        if self.config.show_fps_in_title && self.frame_count.is_multiple_of(30) {
            let stats = renderer.stats();
            let title = format!(
                "{} | FPS: {:.0} | render: {:.2}ms (max {:.2})",
                self.config.title, stats.fps, self.render_time_ms, self.render_time_max_ms
            );
            window.set_title(&title);
        }

        // 调试：环境变量 QINGCHENG_DUMP=<png 路径> 时把指定帧的帧缓冲导出为 PNG。
        // 用于无显示/远程环境验证真实渲染结果（QINGCHENG_DUMP_FRAME 指定帧号，默认第 2 帧）。
        if self.frame_count
            == std::env::var("QINGCHENG_DUMP_FRAME")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(2)
        {
            if let Ok(path) = std::env::var("QINGCHENG_DUMP") {
                renderer.dump_framebuffer_png(&path);
            }
        }

        let _ = surface.swap_buffers(context);
    }

    // ==================== 更新 ====================

    fn update_frame(&mut self) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_time).as_secs_f32().min(0.1);
        self.last_time = now;

        // ★ 运行时句柄：业务代码（含后台线程）排队的改动在这里统一应用。
        // 放在更新之前，保证本帧的布局/渲染就反映最新状态。
        let commands = self.handle.take_commands();
        if !commands.is_empty() {
            for cmd in commands {
                crate::app_handle::apply_command(&mut self.component_tree, cmd);
            }
            // 命令可能增删子组件/改可见性，布局必须重算否则 rect 过期
            self.component_tree.refresh_layout();
            self.needs_redraw = true;
        }
        if let Some(theme) = self.handle.take_theme() {
            self.current_theme = theme;
            self.component_tree.propagate_theme(theme);
            self.needs_redraw = true;
        }
        if let Some(req) = self.handle.take_dialog() {
            let mut dialog =
                Dialog::new("handle-dialog", &req.title, &req.message).with_type(req.kind);
            dialog.show();
            self.dialog_manager.show(dialog);
            self.needs_redraw = true;
        }
        if self.handle.take_redraw() {
            self.needs_redraw = true;
        }

        let events: Vec<Event> = Vec::new();
        let _actions = self.component_tree.update(dt, &events);

        self.toast_manager.update(dt, &events);
        self.dialog_manager.update(dt, &events);

        // 处理 toast 请求——事件回调通过 request_toast() 设置到此字段
        if let Some((msg, toast_type)) = self.toast_request.lock().unwrap().take() {
            self.toast_manager.show(&msg, toast_type);
        }

        // 处理子组件增删请求——事件回调通过 request_add_child/request_remove_child 设置。
        // 变更后重建焦点序：Tab 导航要覆盖运行时增删的组件
        if crate::child_ops::process_child_requests(&mut self.component_tree) {
            self.component_tree.rebuild_focus_order();
        }

        // 布局 Toast（右上角）
        if let Some(window) = self.window.as_ref() {
            let size = window.inner_size();
            let logical_w = size.width as f32 / self.scale_factor;
            self.toast_manager.layout(logical_w - 340.0, 20.0, 24.0);
        }

        // 动画状态由 about_to_wait 统一处理，不再在此设置 needs_redraw

        // IME 候选窗跟随光标（聚焦变化、光标移动、滚动都会反映到下一帧）
        self.sync_ime_caret();
    }

    /// 把 IME 候选窗锚到当前焦点组件的光标处。
    /// 只在“该不该启用 / 位置是否变化”时调用系统 API，避免每帧重复设置。
    fn sync_ime_caret(&mut self) {
        let caret = if self.dialog_manager.is_modal_active() {
            None // 模态框期间不向背后的输入框输入
        } else {
            self.component_tree.focused_ime_rect()
        };

        let Some(rect) = caret else {
            if self.ime_allowed {
                self.ime_allowed = false;
                self.last_ime_caret = None;
                if let Some(window) = self.window.as_ref() {
                    window.set_ime_allowed(false);
                }
            }
            return;
        };

        let scale = self.scale_factor;
        if !self.ime_allowed {
            self.ime_allowed = true;
            self.last_ime_caret = None;
            if let Some(window) = self.window.as_ref() {
                window.set_ime_allowed(true);
            }
        }

        let area = (
            (rect.x * scale) as i32,
            (rect.y * scale) as i32,
            ((rect.h * scale).max(1.0)) as i32,
        );
        if self.last_ime_caret == Some(area) {
            return;
        }
        self.last_ime_caret = Some(area);
        if let Some(window) = self.window.as_ref() {
            window.set_ime_cursor_area(
                winit::dpi::PhysicalPosition::new(area.0, area.1),
                winit::dpi::PhysicalSize::new(1, area.2),
            );
        }
    }

    // ==================== 事件处理 ====================

    fn handle_mouse_move(&mut self, x: f32, y: f32) {
        self.mouse_x = x;
        self.mouse_y = y;
        let event = Event::MouseMove { x, y };
        // 模态对话框期间：指针只驱动对话框（背后组件不响应 hover）
        if !self.dialog_manager.is_modal_active() {
            // 直接 dispatch_event 避免 ComponentTree::update 中多余的 root.update(0.0, &[]) 动画空转
            let _actions = self.component_tree.dispatch_event(&event);
        }
        let events = std::slice::from_ref(&event);
        self.toast_manager.update(0.0, events);
        self.dialog_manager.update(0.0, events);

        // ★ 更新光标样式
        if let Some(window) = self.window.as_ref() {
            let cursor = self.detect_cursor(x, y);
            window.set_cursor(cursor);
        }
        // 拖拽滚动条时左键按下，需要 60fps 重绘保证流畅（has_active_animations 只走 15fps）
        if self.mouse_left_down {
            self.request_redraw();
        }
    }

    /// 检测鼠标下方组件类型，返回对应光标
    fn detect_cursor(&self, x: f32, y: f32) -> CursorIcon {
        if let Some(root) = self.component_tree.root() {
            // 检查是否悬停在可交互组件上
            if let Some(target_id) = Self::find_hovered_component(root, x, y) {
                // Input 类组件显示 I-beam
                if target_id.starts_with("input") || target_id.starts_with("select") {
                    return CursorIcon::Text;
                }
                // 可点击组件显示手型
                if target_id.starts_with("btn") || target_id.starts_with("tab") {
                    return CursorIcon::Pointer;
                }
            }
        }
        CursorIcon::Default
    }

    /// 递归查找鼠标下的组件（只读版本）
    fn find_hovered_component(
        component: &dyn crate::framework::Component,
        x: f32,
        y: f32,
    ) -> Option<String> {
        if !component.is_visible() {
            return None;
        }
        if !component.hit_test((x, y)) {
            return None;
        }
        if let Some(children) = component.children() {
            for child in children.iter().rev() {
                if let Some(id) = Self::find_hovered_component(child.as_ref(), x, y) {
                    return Some(id);
                }
            }
        }
        Some(component.id().to_string())
    }

    fn handle_mouse_click(&mut self, x: f32, y: f32, button: MouseButton, pressed: bool) {
        let events = if pressed {
            vec![Event::MouseDown { x, y, button }]
        } else {
            vec![Event::MouseUp { x, y, button }]
        };

        if self.dialog_manager.has_visible_dialog() {
            // 模态：任何点击都只给对话框（点外部=按配置关闭，绝不穿透到背后组件）；
            // 非模态：点在对话框主体内时也不再分发给背后组件。
            let modal = self.dialog_manager.is_modal_active();
            let over_dialog = self.dialog_manager.hit_test(x, y);
            if modal || over_dialog {
                self.dialog_manager.update(0.0, &events);
                if !pressed {
                    // 弹窗弹出时可能有组件正处于按下/拖拽/选区态（例如按下按钮后
                    // 由定时任务或后台线程弹出模态框）。模态分支不再向组件树分发，
                    // 但必须广播一次释放，否则那个组件的 pressed/dragging 永远不复位。
                    let release = Event::PointerRelease;
                    self.component_tree.dispatch_event(&release);
                }
                self.request_redraw();
                return;
            }
            if !pressed {
                // 非模态：指针在对话框外抬起时也把释放事件给对话框，
                // 否则按在按钮上拖出去松手会让 pressed_button 永久卡住。
                self.dialog_manager.update(0.0, &events);
            }
        }
        {
            // 不在此处 request_redraw —— 等事件处理完毕后统一请求，
            // 避免在 dispatch_event 之前触发一次"旧状态"的冗余重绘
            let actions = self.component_tree.dispatch_event(events.first().unwrap());
            // MouseUp 走精确分发，指针落在组件外时按下的组件收不到释放事件。
            // 统一广播一次 PointerRelease，让 pressed/dragging/selecting 幂等复位。
            if !pressed {
                let release = Event::PointerRelease;
                self.component_tree.dispatch_event(&release);
            }
            self.toast_manager.update(0.0, &events);

            let need_redraw = true; // 默认：鼠标点击后需要重绘

            for action in &actions {
                match action {
                    Action::Clicked { component_id } => {
                        // 框架不再认识任何业务 id：侧边栏导航、区块跳转这类逻辑
                        // 由应用自己用 AppHandle 完成（见 examples/showcase.rs）
                        log::debug!("Clicked: {component_id}");
                    }
                    Action::RequestFocus { component_id } => {
                        // 真正转移焦点：旧焦点 set_focused(false)，新焦点 set_focused(true)。
                        // 不做这一步，多个输入框会同时处于 focused，键盘输入被重复插入。
                        self.component_tree.focus(component_id);
                        // IME 候选窗位置由 sync_ime_caret 按组件真实光标位置设置：
                        // 下一帧生效，且光标移动/滚动时会自动跟随。
                        self.last_ime_caret = None;
                    }
                    Action::Custom { name, data } if name == "scroll_to" => {
                        let section_id = String::from_utf8_lossy(data).to_string();
                        if let Some(scroll) = self.component_tree.find_component_mut("main") {
                            scroll.scroll_to_child(&section_id);
                        }
                    }
                    _ => {}
                }
            }

            // 点击没有请求焦点的位置（空白处、按钮、卡片……）时清除焦点。
            // 否则旧输入框会一直保留光标与 IME 焦点，点完别处继续打字还是进旧框。
            if pressed
                && !actions
                    .iter()
                    .any(|a| matches!(a, Action::RequestFocus { .. }))
            {
                let had_focus = self.component_tree.clear_focus();
                if had_focus {
                    // 失焦后 sync_ime_caret 会在下一帧关闭 IME；这里先让锚点失效
                    self.last_ime_caret = None;
                }
            }

            if need_redraw {
                self.request_redraw();
            }
        }
    }

    fn handle_key_event(
        &mut self,
        key: crate::framework::Key,
        modifiers: crate::framework::Modifiers,
        pressed: bool,
    ) {
        // ★ 模态对话框：键盘（含 Tab 焦点、Esc、Enter）只给对话框，不落到背后组件
        if self.dialog_manager.is_modal_active() {
            let event = if pressed {
                Event::KeyDown { key, modifiers }
            } else {
                Event::KeyUp { key, modifiers }
            };
            self.dialog_manager
                .update(0.0, std::slice::from_ref(&event));
            self.request_redraw();
            return;
        }

        // ★ Tab 键切换焦点（只含可聚焦组件，且真正转移焦点）
        if key == Key::Tab && pressed {
            if modifiers.shift {
                self.component_tree.focus_prev();
            } else {
                self.component_tree.focus_next();
            }
            self.request_redraw();
            return;
        }

        let event = if pressed {
            Event::KeyDown { key, modifiers }
        } else {
            Event::KeyUp { key, modifiers }
        };
        let _actions = self.component_tree.dispatch_event(&event);
        let events = std::slice::from_ref(&event);
        self.toast_manager.update(0.0, events);
        self.dialog_manager.update(0.0, events);
        // 键盘事件（Backspace、方向键等）处理后需要立即重绘
        self.request_redraw();
    }

    fn handle_char_input(&mut self, ch: char) {
        // 模态对话框期间不向背后组件插入字符
        if self.dialog_manager.is_modal_active() {
            return;
        }
        let event = Event::CharInput { ch };
        let _actions = self.component_tree.dispatch_event(&event);
        let events = std::slice::from_ref(&event);
        self.toast_manager.update(0.0, events);
        self.dialog_manager.update(0.0, events);
        self.request_redraw();
    }

    fn handle_resize(&mut self, width: u32, height: u32) {
        if let (Some(surface), Some(context)) = (self.gl_surface.as_ref(), self.gl_context.as_ref())
        {
            if let (Some(w), Some(h)) = (NonZeroU32::new(width), NonZeroU32::new(height)) {
                let _ = surface.resize(context, w, h);
            }
        }

        // 通知组件树窗口大小变化并触发布局重算
        let logical_w = width as f32 / self.scale_factor;
        let logical_h = height as f32 / self.scale_factor;
        self.component_tree.resize_root(logical_w, logical_h);

        // resize 后强制重绘几帧兜底：winit 在窗口 resize 期间可能吞掉
        // request_redraw（尺寸不稳定不渲染），force 标志保证 resize 完成后
        // 一定会重绘，避免"最大化后内容不刷新，要点一下鼠标才铺满"
        self.force_redraw_frames = self.force_redraw_frames.max(2);

        let events = vec![Event::WindowResize {
            width: logical_w,
            height: logical_h,
        }];
        let _actions = self.component_tree.update(0.0, &events);

        self.request_redraw();

        // 同步渲染：resize 完成后立即绘制，消除"黑影"（窗口已变大但
        // 内容未重绘的空白期）。RedrawRequested 是异步的，中间窗口
        // 新区域是黑的；同步渲染保证 resize 一结束画面立刻铺满。
        if self.renderer.is_some() && self.gl_surface.is_some() {
            self.render_frame();
        }
    }

    // ==================== 辅助方法 ====================

    /// 运行时切换主题（亮色/暗色）
    /// 切换后触发重绘，组件可通过 `current_theme()` 查询当前主题
    #[allow(dead_code)]
    pub fn set_theme(&mut self, theme: crate::framework::qingcheng::Theme) {
        self.current_theme = theme;
        // 传播主题到所有组件
        self.component_tree.propagate_theme(theme);
        self.request_redraw();
    }

    /// 获取当前主题
    #[allow(dead_code)]
    pub fn current_theme(&self) -> crate::framework::qingcheng::Theme {
        self.current_theme
    }

    fn request_redraw(&mut self) {
        self.needs_redraw = true;
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
    }

    /// 次窗口事件处理：独立组件树，事件分发 + 渲染
    fn handle_secondary_event(&mut self, _event_loop: &ActiveEventLoop, event: WindowEvent) {
        // 关闭请求：先处理（避免与下方 sec 借用冲突）
        if matches!(event, WindowEvent::CloseRequested) {
            if let Some(sec) = self.secondary.take() {
                let _not_current = sec.gl_context.make_not_current();
                drop(sec.gl_surface);
            }
            self.secondary = None;
            return;
        }
        let Some(sec) = self.secondary.as_mut() else {
            return;
        };
        match event {
            WindowEvent::RedrawRequested => {
                sec.render();
            }
            WindowEvent::Resized(size) => {
                // 更新次窗口根容器尺寸（内容铺满窗口）
                let logical_w = size.width as f32;
                let logical_h = size.height as f32;
                if let Some(root) = sec.tree.find_component_mut("secondary_root") {
                    root.set_rect(Rect::new(0.0, 0.0, logical_w, logical_h));
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let event = Event::MouseMove {
                    x: position.x as f32,
                    y: position.y as f32,
                };
                let _ = sec.tree.dispatch_event(&event);
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let btn = match button {
                    winit::event::MouseButton::Left => MouseButton::Left,
                    winit::event::MouseButton::Right => MouseButton::Right,
                    winit::event::MouseButton::Middle => MouseButton::Middle,
                    _ => MouseButton::Left,
                };
                let pressed = state == winit::event::ElementState::Pressed;
                let event = if pressed {
                    Event::MouseDown {
                        x: 0.0,
                        y: 0.0,
                        button: btn,
                    }
                } else {
                    Event::MouseUp {
                        x: 0.0,
                        y: 0.0,
                        button: btn,
                    }
                };
                // 坐标取上次 mouse 位置（简化：次窗口 hover 用 0,0 也够用——事件分发按 rect 命中）
                let _ = sec.tree.dispatch_event(&event);
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (dx, dy) = match delta {
                    winit::event::MouseScrollDelta::LineDelta(x, y) => (x * 20.0, y * 20.0),
                    winit::event::MouseScrollDelta::PixelDelta(pos) => (pos.x as f32, pos.y as f32),
                };
                let event = Event::MouseScroll {
                    dx,
                    dy,
                    x: 0.0,
                    y: 0.0,
                };
                let _ = sec.tree.dispatch_event(&event);
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let winit::keyboard::Key::Named(key) = event.logical_key {
                    if let Some(key) = winit_key_to_framework_key(key) {
                        let pressed = event.state == winit::event::ElementState::Pressed;
                        let event = if pressed {
                            Event::KeyDown {
                                key,
                                modifiers: Modifiers::default(),
                            }
                        } else {
                            Event::KeyUp {
                                key,
                                modifiers: Modifiers::default(),
                            }
                        };
                        let _ = sec.tree.dispatch_event(&event);
                    }
                }
            }
            _ => {}
        }
        sec.needs_redraw = true;
    }

    /// 次窗口 GL 初始化（与主窗口独立，简单可靠）
    fn init_secondary(
        &mut self,
        event_loop: &ActiveEventLoop,
        config: WindowConfig,
        build_ui: SecondaryBuilder,
    ) {
        let window_attributes = Window::default_attributes()
            .with_title(&config.title)
            .with_inner_size(winit::dpi::LogicalSize::new(config.width, config.height))
            .with_resizable(config.resizable)
            .with_visible(true);

        let display_builder = DisplayBuilder::new().with_window_attributes(Some(window_attributes));

        let (window, gl_config) = display_builder
            .build(
                event_loop,
                ConfigTemplateBuilder::new()
                    .with_multisampling(4)
                    .with_depth_size(24),
                |mut configs| {
                    configs
                        .next()
                        .expect("无法找到合适的 OpenGL 配置（次窗口）")
                },
            )
            .expect("无法创建次窗口");

        let window = window.expect("次窗口创建失败");

        let raw_handle = window.window_handle().expect("无法获取次窗口句柄").as_raw();
        let gl_display = gl_config.display();

        let context_attributes = ContextAttributesBuilder::new()
            .with_context_api(ContextApi::OpenGl(Some(Version::new(3, 3))))
            .build(Some(raw_handle));

        let not_current = unsafe {
            gl_display
                .create_context(&gl_config, &context_attributes)
                .expect("无法创建次窗口 OpenGL 上下文")
        };

        let physical_size = window.inner_size();
        let surface_attrs = SurfaceAttributesBuilder::<WindowSurface>::new().build(
            raw_handle,
            NonZeroU32::new(physical_size.width).expect("次窗口宽度无效"),
            NonZeroU32::new(physical_size.height).expect("次窗口高度无效"),
        );

        let surface = unsafe {
            gl_display
                .create_window_surface(&gl_config, &surface_attrs)
                .expect("无法创建次窗口表面")
        };

        let context = not_current
            .make_current(&surface)
            .expect("无法激活次窗口 OpenGL 上下文");

        let _ = surface.set_swap_interval(
            &context,
            SwapInterval::Wait(NonZeroU32::new(1).expect("Swap interval must be > 0")),
        );

        let gl = unsafe {
            glow::Context::from_loader_function(|s| {
                gl_display.get_proc_address(&std::ffi::CString::new(s).unwrap())
            })
        };

        let renderer = Renderer::new(gl);

        // 构建次窗口 UI（独立 toast/dialog 实例）
        let mut root = Container::new("secondary_root");
        root.base.rect = Rect::new(0.0, 0.0, config.width as f32, config.height as f32);
        root.set_layout(
            crate::framework::Layout::flex_col().align(crate::framework::Align::Stretch),
        );

        let mut sec_toast = ToastManager::new();
        let mut sec_dialog = DialogManager::new();
        let toast_request = self.toast_request.clone();
        (build_ui)(&mut root, &mut sec_toast, &mut sec_dialog, &toast_request);

        let mut tree = ComponentTree::new();
        tree.set_root(Box::new(root));

        self.secondary = Some(SecondaryWindow {
            window,
            gl_context: context,
            gl_surface: surface,
            renderer,
            tree,
            toast_manager: sec_toast,
            dialog_manager: sec_dialog,
            needs_redraw: true,
        });
        // 同步首帧：make_current 已加，窗口表面就绪后立即渲染
        self.secondary.as_mut().unwrap().render();
    }
}

impl ApplicationHandler<UserEvent> for AppState {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            self.init_gl(event_loop);
            self.main_window_id = self.window.as_ref().map(|w| w.id());
            // 先显示窗口，再渲染多帧确保内容完整呈现。
            // 之前的做法是先渲染再显示，但 Windows 窗口管理器在 set_visible(true)
            // 时可能重置表面，导致首帧内容丢失 → 用户看到半空白。
            if let Some(window) = self.window.as_ref() {
                window.set_visible(true);
            }
            self.force_redraw_frames = 4;
            self.render_frame();
            // 首帧自检：vertex_count 全 0 说明渲染管线有问题
            if let Some(renderer) = self.renderer.as_ref() {
                let stats = renderer.stats();
                if stats.vertex_count == 0 && stats.text_command_count == 0 {
                    log::warn!(
                        "First frame rendered with 0 vertices and 0 text commands — \
                         the window may appear blank. Check that components have \
                         valid rects and that GL context is active. \
                         (fps={:.0}, frame_time={:.1}ms)",
                        stats.fps,
                        stats.frame_time_ms
                    );
                }
            }
            self.request_redraw();
            // 次窗口：改由 about_to_wait 异步初始化（避免阻塞主窗口首帧）
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        // ★ 次窗口事件路由：独立组件树 + 独立渲染
        if let Some(sec) = self.secondary.as_mut() {
            if id == sec.window.id() {
                self.handle_secondary_event(event_loop, event);
                return;
            }
        }
        match event {
            WindowEvent::CloseRequested => {
                // 清理 GL 资源
                if let (Some(context), Some(surface)) =
                    (self.gl_context.take(), self.gl_surface.take())
                {
                    // make_not_current 消费 context，返回 NotCurrentContext，不再需要显式 drop
                    let _not_current = context.make_not_current();
                    drop(surface);
                }
                self.window = None;
                self.renderer = None;
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                self.last_frame_time = Instant::now();
                self.update_frame();
                self.render_frame();
                if self.force_redraw_frames > 0 {
                    self.force_redraw_frames -= 1;
                }
            }
            WindowEvent::Occluded(occluded) => {
                self.is_occluded = occluded;
                if !occluded {
                    self.force_redraw_frames = 3;
                    self.request_redraw();
                }
            }
            WindowEvent::Focused(focused) => {
                if focused {
                    self.force_redraw_frames = 3;
                    self.request_redraw();
                } else {
                    // 失焦时收不到 MouseUp：广播释放，清空按下/拖拽态
                    let event = Event::PointerRelease;
                    self.component_tree.dispatch_event(&event);
                    self.request_redraw();
                }
            }
            WindowEvent::CursorLeft { .. } => {
                // 指针离开窗口后松手，MouseUp 不会送达，必须兜底释放
                let event = Event::PointerRelease;
                self.component_tree.dispatch_event(&event);
                self.request_redraw();
            }
            WindowEvent::Resized(new_size) => {
                self.handle_resize(new_size.width, new_size.height);
            }
            WindowEvent::DroppedFile(path) => {
                // 文件拖入：转发给组件树（文件管理器类应用的核心能力）
                let event = Event::FileDrop {
                    path: path.to_string_lossy().to_string(),
                };
                let _actions = self.component_tree.dispatch_event(&event);
                self.request_redraw();
            }
            WindowEvent::CursorMoved { position, .. } => {
                let x = position.x as f32 / self.scale_factor;
                let y = position.y as f32 / self.scale_factor;
                self.handle_mouse_move(x, y);
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let x = self.mouse_x;
                let y = self.mouse_y;
                let btn = match button {
                    winit::event::MouseButton::Left => MouseButton::Left,
                    winit::event::MouseButton::Right => MouseButton::Right,
                    winit::event::MouseButton::Middle => MouseButton::Middle,
                    winit::event::MouseButton::Back => MouseButton::Back,
                    winit::event::MouseButton::Forward => MouseButton::Forward,
                    winit::event::MouseButton::Other(_) => MouseButton::Middle,
                };
                let pressed = state == winit::event::ElementState::Pressed;
                self.handle_mouse_click(x, y, btn, pressed);
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (dx, dy) = match delta {
                    winit::event::MouseScrollDelta::LineDelta(x, y) => (x * 20.0, y * 20.0),
                    winit::event::MouseScrollDelta::PixelDelta(pos) => (pos.x as f32, pos.y as f32),
                };
                let event = Event::MouseScroll {
                    dx,
                    dy,
                    x: self.mouse_x,
                    y: self.mouse_y,
                };
                let _actions = self.component_tree.dispatch_event(&event);
                // Event 非 Copy，用 from_ref 共享同一引用，避免 move
                let event_ref = std::slice::from_ref(&event);
                self.toast_manager.update(0.0, event_ref);
                self.dialog_manager.update(0.0, event_ref);
                self.request_redraw();
            }
            WindowEvent::KeyboardInput {
                event: key_event, ..
            } => {
                // Ctrl+T 切换调试模式
                if key_event.state == winit::event::ElementState::Pressed
                    && matches!(&key_event.logical_key, winit::keyboard::Key::Character(c) if c == "t" || c == "T")
                    && self.ctrl_pressed
                {
                    if let Some(renderer) = self.renderer.as_mut() {
                        renderer.toggle_debug_mode();
                    }
                }

                if let Some(key_text) = key_event.text {
                    if key_event.state == winit::event::ElementState::Pressed
                        && !key_text.is_empty()
                        && !self.ctrl_pressed
                    {
                        for ch in key_text.chars() {
                            // 跳过控制字符（Backspace \u{8}、Tab \u{9}、Enter \u{a} 等），
                            // 它们由 KeyDown 事件单独处理，避免被当作普通文字插入
                            if !ch.is_control() {
                                self.handle_char_input(ch);
                            }
                        }
                    }
                }

                let mods = crate::framework::Modifiers {
                    shift: self.shift_pressed,
                    ctrl: self.ctrl_pressed,
                    alt: self.alt_pressed,
                    meta: false,
                };
                let pressed = key_event.state == winit::event::ElementState::Pressed;

                match &key_event.logical_key {
                    winit::keyboard::Key::Named(key) => {
                        if let Some(k) = winit_key_to_framework_key(*key) {
                            self.handle_key_event(k, mods, pressed);
                        }
                    }
                    winit::keyboard::Key::Character(s) if self.ctrl_pressed => {
                        // Ctrl+字母：映射成 Key::C/V/A/X/Z 等，否则快捷键永远到不了
                        // 任何组件（之前只映射 NamedKey，TextEditor 的剪贴板分支是死代码）。
                        let mut chars = s.chars();
                        if let (Some(ch), None) = (chars.next(), chars.next()) {
                            if let Some(k) = ascii_letter_key(ch) {
                                self.handle_key_event(k, mods, pressed);
                            }
                        }
                    }
                    _ => {}
                }
            }
            WindowEvent::ModifiersChanged(mod_state) => {
                // 更新所有修饰键状态
                self.ctrl_pressed = mod_state.state().control_key();
                self.shift_pressed = mod_state.state().shift_key();
                self.alt_pressed = mod_state.state().alt_key();
            }
            WindowEvent::ScaleFactorChanged {
                scale_factor,
                inner_size_writer: _,
            } => {
                self.scale_factor = scale_factor as f32;
                if let Some(renderer) = self.renderer.as_mut() {
                    renderer.set_scale_factor(self.scale_factor);
                }
                self.request_redraw();
            }
            WindowEvent::Ime(ime) => {
                match ime {
                    winit::event::Ime::Enabled => {
                        // IME 已启用，无需分发事件
                    }
                    winit::event::Ime::Preedit(text, _) => {
                        // 模态对话框期间 IME 不向背后组件输入
                        if self.dialog_manager.is_modal_active() {
                            return;
                        }
                        let event = Event::ImePreedit { text };
                        let _actions = self.component_tree.dispatch_event(&event);
                        self.toast_manager.update(0.0, std::slice::from_ref(&event));
                        self.dialog_manager
                            .update(0.0, std::slice::from_ref(&event));
                        self.request_redraw();
                    }
                    winit::event::Ime::Commit(text) => {
                        if self.dialog_manager.is_modal_active() {
                            return;
                        }
                        let event = Event::ImeCommit { text };
                        let _actions = self.component_tree.dispatch_event(&event);
                        self.toast_manager.update(0.0, std::slice::from_ref(&event));
                        self.dialog_manager
                            .update(0.0, std::slice::from_ref(&event));
                        self.request_redraw();
                    }
                    winit::event::Ime::Disabled => {
                        let event = Event::ImeDisabled;
                        let _actions = self.component_tree.dispatch_event(&event);
                        self.toast_manager.update(0.0, std::slice::from_ref(&event));
                        self.dialog_manager
                            .update(0.0, std::slice::from_ref(&event));
                        self.request_redraw();
                    }
                }
            }
            _ => {}
        }
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            // 句柄（可能来自后台线程）请求刷新：置脏并触发一次重绘
            UserEvent::Wake => {
                self.needs_redraw = true;
                if let Some(window) = self.window.as_ref() {
                    window.request_redraw();
                }
            }
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        // ★ 句柄请求退出（后台任务完成后调 handle.quit()）
        if self.handle.quit_requested() {
            if let (Some(context), Some(surface)) = (self.gl_context.take(), self.gl_surface.take())
            {
                let _not_current = context.make_not_current();
                drop(surface);
            }
            self.window = None;
            self.renderer = None;
            event_loop.exit();
            return;
        }

        // ★ 次窗口异步初始化：主窗口首帧后第一次 about_to_wait 时初始化，
        // 避免同步创建第二个 GL context 阻塞主窗口（实测阻塞约 6 秒）
        if self.pending_secondary.is_some() && self.window.is_some() {
            if let Some((sec_config, sec_builder)) = self.pending_secondary.take() {
                self.init_secondary(event_loop, sec_config, sec_builder);
            }
        }

        // ★ 主/次窗口重绘条件完全独立：次窗口待重绘不再连带主窗口狂刷
        // （之前主窗口包含 sec_redraw → 次窗口有 pending 时主窗口 60fps 连刷 → 闪烁）
        let main_needs = self.needs_redraw
            || self.force_redraw_frames > 0
            || self.component_tree.has_active_animations()
            || self.toast_manager.has_active_animations()
            || self.dialog_manager.has_active_animations();
        let sec_needs = self
            .secondary
            .as_ref()
            .map(|s| s.needs_redraw)
            .unwrap_or(false);

        if main_needs || sec_needs {
            // 全部 60fps：交互（needs_redraw/force）和动画（hover/press 动画）
            // 都必须流畅播放。15fps 只会让 0.2s 的 hover 动画播成 3 帧，
            // 肉眼可见的一顿一顿（"响应不够流畅"的根因）。
            let frame_interval = std::time::Duration::from_secs_f32(1.0 / 60.0);
            let elapsed = self.last_frame_time.elapsed();

            if elapsed >= frame_interval {
                // 主窗口：只在主窗口自身需要时重绘
                if main_needs {
                    if let Some(window) = self.window.as_ref() {
                        window.request_redraw();
                    }
                    self.needs_redraw = false;
                }
                // 次窗口：只在次窗口自身需要时重绘
                if sec_needs {
                    if let Some(sec) = self.secondary.as_mut() {
                        if sec.needs_redraw {
                            sec.window.request_redraw();
                            sec.needs_redraw = false;
                        }
                    }
                }
                // force_redraw_frames 消耗在主窗口渲染帧里
            } else {
                // 还没到下一帧时间，安排 WakeUp
                let target = self.last_frame_time + frame_interval;
                event_loop.set_control_flow(ControlFlow::WaitUntil(target));
            }
        } else {
            event_loop.set_control_flow(ControlFlow::Wait);
        }
    }
}

// ==================== 辅助：winit Key → framework Key 映射 ====================

/// ASCII 字母 → framework Key（用于 Ctrl+C/V/A/X/Z 等快捷键）
fn ascii_letter_key(ch: char) -> Option<crate::framework::Key> {
    use crate::framework::Key;
    Some(match ch.to_ascii_lowercase() {
        'a' => Key::A,
        'b' => Key::B,
        'c' => Key::C,
        'd' => Key::D,
        'e' => Key::E,
        'f' => Key::F,
        'g' => Key::G,
        'h' => Key::H,
        'i' => Key::I,
        'j' => Key::J,
        'k' => Key::K,
        'l' => Key::L,
        'm' => Key::M,
        'n' => Key::N,
        'o' => Key::O,
        'p' => Key::P,
        'q' => Key::Q,
        'r' => Key::R,
        's' => Key::S,
        't' => Key::T,
        'u' => Key::U,
        'v' => Key::V,
        'w' => Key::W,
        'x' => Key::X,
        'y' => Key::Y,
        'z' => Key::Z,
        _ => return None,
    })
}

fn winit_key_to_framework_key(key: winit::keyboard::NamedKey) -> Option<crate::framework::Key> {
    use crate::framework::Key;
    use winit::keyboard::NamedKey;

    match key {
        NamedKey::Enter => Some(Key::Enter),
        NamedKey::Backspace => Some(Key::Backspace),
        NamedKey::Delete => Some(Key::Delete),
        NamedKey::Escape => Some(Key::Escape),
        NamedKey::Tab => Some(Key::Tab),
        NamedKey::Space => Some(Key::Space),
        NamedKey::ArrowLeft => Some(Key::Left),
        NamedKey::ArrowRight => Some(Key::Right),
        NamedKey::ArrowUp => Some(Key::Up),
        NamedKey::ArrowDown => Some(Key::Down),
        NamedKey::Home => Some(Key::Home),
        NamedKey::End => Some(Key::End),
        NamedKey::PageUp => Some(Key::PageUp),
        NamedKey::PageDown => Some(Key::PageDown),
        NamedKey::Shift => Some(Key::Shift),
        NamedKey::Control => Some(Key::Ctrl),
        NamedKey::Alt => Some(Key::Alt),
        _ => None,
    }
}
