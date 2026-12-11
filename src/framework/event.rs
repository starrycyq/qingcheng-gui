use super::style::Rgba;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    Back,
    Forward,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(dead_code)]
pub enum Key {
    #[allow(dead_code)]
    A,
    #[allow(dead_code)]
    B,
    #[allow(dead_code)]
    C,
    #[allow(dead_code)]
    D,
    #[allow(dead_code)]
    E,
    #[allow(dead_code)]
    F,
    #[allow(dead_code)]
    G,
    #[allow(dead_code)]
    H,
    #[allow(dead_code)]
    I,
    #[allow(dead_code)]
    J,
    #[allow(dead_code)]
    K,
    #[allow(dead_code)]
    L,
    #[allow(dead_code)]
    M,
    #[allow(dead_code)]
    N,
    #[allow(dead_code)]
    O,
    #[allow(dead_code)]
    P,
    #[allow(dead_code)]
    Q,
    #[allow(dead_code)]
    R,
    #[allow(dead_code)]
    S,
    #[allow(dead_code)]
    T,
    #[allow(dead_code)]
    U,
    #[allow(dead_code)]
    V,
    #[allow(dead_code)]
    W,
    #[allow(dead_code)]
    X,
    #[allow(dead_code)]
    Y,
    #[allow(dead_code)]
    Z,
    #[allow(dead_code)]
    Num0,
    #[allow(dead_code)]
    Num1,
    #[allow(dead_code)]
    Num2,
    #[allow(dead_code)]
    Num3,
    #[allow(dead_code)]
    Num4,
    #[allow(dead_code)]
    Num5,
    #[allow(dead_code)]
    Num6,
    #[allow(dead_code)]
    Num7,
    #[allow(dead_code)]
    Num8,
    #[allow(dead_code)]
    Num9,
    #[allow(dead_code)]
    Space,
    #[allow(dead_code)]
    Enter,
    #[allow(dead_code)]
    Escape,
    #[allow(dead_code)]
    Backspace,
    #[allow(dead_code)]
    Tab,
    #[allow(dead_code)]
    Shift,
    #[allow(dead_code)]
    Ctrl,
    #[allow(dead_code)]
    Alt,
    #[allow(dead_code)]
    Up,
    #[allow(dead_code)]
    Down,
    #[allow(dead_code)]
    Left,
    #[allow(dead_code)]
    Right,
    #[allow(dead_code)]
    Home,
    #[allow(dead_code)]
    End,
    #[allow(dead_code)]
    PageUp,
    #[allow(dead_code)]
    PageDown,
    #[allow(dead_code)]
    Delete,
    #[allow(dead_code)]
    Insert,
    #[allow(dead_code)]
    F1,
    #[allow(dead_code)]
    F2,
    #[allow(dead_code)]
    F3,
    #[allow(dead_code)]
    F4,
    #[allow(dead_code)]
    F5,
    #[allow(dead_code)]
    F6,
    #[allow(dead_code)]
    F7,
    #[allow(dead_code)]
    F8,
    #[allow(dead_code)]
    F9,
    #[allow(dead_code)]
    F10,
    #[allow(dead_code)]
    F11,
    #[allow(dead_code)]
    F12,
    #[allow(dead_code)]
    Unknown,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum Event {
    MouseMove {
        x: f32,
        y: f32,
    },
    MouseDown {
        x: f32,
        y: f32,
        button: MouseButton,
    },
    MouseUp {
        x: f32,
        y: f32,
        button: MouseButton,
    },
    /// 指针释放兜底：MouseUp 可能落在组件外/窗口外而丢失。
    /// 框架在每次 MouseUp 后与窗口失焦时广播一次，组件收到后必须幂等清空
    /// pressed / dragging / selecting 等按下态。
    PointerRelease,
    MouseScroll {
        dx: f32,
        dy: f32,
        x: f32,
        y: f32,
    },
    KeyDown {
        key: Key,
        modifiers: Modifiers,
    },
    KeyUp {
        key: Key,
        modifiers: Modifiers,
    },
    CharInput {
        ch: char,
    },
    /// IME 预编辑（输入法候选状态）
    ImePreedit {
        text: String,
    },
    /// IME 提交（输入法确认输入）
    ImeCommit {
        text: String,
    },
    /// IME 禁用
    ImeDisabled,
    FocusIn,
    FocusOut,
    /// 文件拖入（Windows 拖放）
    FileDrop {
        path: String,
    },
    WindowResize {
        width: f32,
        height: f32,
    },
}

#[derive(Debug, Clone, Copy, Default)]
#[allow(dead_code)]
pub struct Modifiers {
    pub shift: bool,
    #[allow(dead_code)]
    pub ctrl: bool,
    #[allow(dead_code)]
    pub alt: bool,
    #[allow(dead_code)]
    pub meta: bool,
}

impl Event {
    pub fn position(&self) -> Option<(f32, f32)> {
        match self {
            Event::MouseMove { x, y }
            | Event::MouseDown { x, y, .. }
            | Event::MouseUp { x, y, .. }
            | Event::MouseScroll { x, y, .. } => Some((*x, *y)),
            _ => None,
        }
    }

    #[allow(dead_code)]
    pub fn is_mouse_event(&self) -> bool {
        match self {
            Event::MouseMove { .. }
            | Event::MouseDown { .. }
            | Event::MouseUp { .. }
            | Event::MouseScroll { .. } => true,
            _ => false,
        }
    }

    #[allow(dead_code)]
    pub fn is_keyboard_event(&self) -> bool {
        match self {
            Event::KeyDown { .. } | Event::KeyUp { .. } | Event::CharInput { .. } => true,
            _ => false,
        }
    }

    pub fn is_move_event(&self) -> bool {
        matches!(self, Event::MouseMove { .. })
    }

    pub fn is_release_event(&self) -> bool {
        matches!(self, Event::MouseUp { .. })
    }

    #[allow(dead_code)]
    pub fn is_press_event(&self) -> bool {
        matches!(self, Event::MouseDown { .. })
    }

    pub fn is_broadcast(&self) -> bool {
        // 与 ComponentTree::dispatch_event_static 的实际行为保持一致：
        // 只有 MouseDown/MouseUp 走 hit-test 冒泡，其余都是整树广播。
        !matches!(self, Event::MouseDown { .. } | Event::MouseUp { .. })
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum Action {
    Clicked { component_id: String },
    Toggled { component_id: String, state: bool },
    ValueChanged { component_id: String, value: f32 },
    TextChanged { component_id: String, text: String },
    SelectionChanged { component_id: String, index: usize },
    OpenModal { component_id: String },
    CloseModal,
    ShowToast { text: String, color: Rgba },
    RequestFocus { component_id: String },
    Custom { name: String, data: Vec<u8> },
}

/// 事件处理结果，支持冒泡控制
#[derive(Debug, Clone)]
pub struct EventResult {
    pub actions: Vec<Action>,
    /// 是否停止事件冒泡
    pub stop_bubble: bool,
    /// 是否阻止默认行为
    pub prevent_default: bool,
}

impl EventResult {
    pub fn none() -> Self {
        Self {
            actions: Vec::new(),
            stop_bubble: false,
            prevent_default: false,
        }
    }

    #[allow(dead_code)]
    pub fn handled() -> Self {
        Self {
            actions: Vec::new(),
            stop_bubble: true,
            prevent_default: true,
        }
    }

    #[allow(dead_code)]
    pub fn with_actions(actions: Vec<Action>) -> Self {
        Self {
            actions,
            stop_bubble: false,
            prevent_default: false,
        }
    }

    #[allow(dead_code)]
    pub fn bubble_stop(mut self) -> Self {
        self.stop_bubble = true;
        self
    }

    #[allow(dead_code)]
    pub fn prevent_default(mut self) -> Self {
        self.prevent_default = true;
        self
    }
}

#[allow(dead_code)]
pub struct EventContext {
    pub mouse_pos: (f32, f32),
    pub mouse_pressed: [bool; 3],
    pub modifiers: Modifiers,
    pub focused_component: Option<String>,
    pub scroll_offset: (f32, f32),
    /// 当前事件是否已停止冒泡
    pub event_stopped: bool,
}

impl Default for EventContext {
    fn default() -> Self {
        Self {
            mouse_pos: (0.0, 0.0),
            mouse_pressed: [false; 3],
            modifiers: Modifiers::default(),
            focused_component: None,
            scroll_offset: (0.0, 0.0),
            event_stopped: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // === Event::position ===

    #[test]
    fn test_position_mouse_move() {
        let e = Event::MouseMove { x: 10.0, y: 20.0 };
        assert_eq!(e.position(), Some((10.0, 20.0)));
    }

    #[test]
    fn test_position_mouse_down() {
        let e = Event::MouseDown {
            x: 5.0,
            y: 15.0,
            button: MouseButton::Left,
        };
        assert_eq!(e.position(), Some((5.0, 15.0)));
    }

    #[test]
    fn test_position_mouse_up() {
        let e = Event::MouseUp {
            x: 30.0,
            y: 40.0,
            button: MouseButton::Right,
        };
        assert_eq!(e.position(), Some((30.0, 40.0)));
    }

    #[test]
    fn test_position_mouse_scroll() {
        let e = Event::MouseScroll {
            dx: 0.0,
            dy: -10.0,
            x: 50.0,
            y: 60.0,
        };
        assert_eq!(e.position(), Some((50.0, 60.0)));
    }

    #[test]
    fn test_position_keyboard_events_none() {
        let key_event = Event::KeyDown {
            key: Key::Enter,
            modifiers: Modifiers::default(),
        };
        assert_eq!(key_event.position(), None);

        let char_event = Event::CharInput { ch: 'a' };
        assert_eq!(char_event.position(), None);
    }

    #[test]
    fn test_position_focus_window_events_none() {
        assert_eq!(Event::FocusIn.position(), None);
        assert_eq!(Event::FocusOut.position(), None);

        let resize = Event::WindowResize {
            width: 800.0,
            height: 600.0,
        };
        assert_eq!(resize.position(), None);
    }

    // === Event classification ===

    #[test]
    fn test_is_mouse_event() {
        assert!(Event::MouseMove { x: 0.0, y: 0.0 }.is_mouse_event());
        assert!(
            Event::MouseDown {
                x: 0.0,
                y: 0.0,
                button: MouseButton::Left
            }
            .is_mouse_event()
        );
        assert!(
            Event::MouseUp {
                x: 0.0,
                y: 0.0,
                button: MouseButton::Left
            }
            .is_mouse_event()
        );
        assert!(
            Event::MouseScroll {
                dx: 0.0,
                dy: 0.0,
                x: 0.0,
                y: 0.0
            }
            .is_mouse_event()
        );

        assert!(
            !Event::KeyDown {
                key: Key::A,
                modifiers: Modifiers::default()
            }
            .is_mouse_event()
        );
        assert!(!Event::FocusIn.is_mouse_event());
    }

    #[test]
    fn test_is_keyboard_event() {
        assert!(
            Event::KeyDown {
                key: Key::A,
                modifiers: Modifiers::default()
            }
            .is_keyboard_event()
        );
        assert!(
            Event::KeyUp {
                key: Key::A,
                modifiers: Modifiers::default()
            }
            .is_keyboard_event()
        );
        assert!(Event::CharInput { ch: 'x' }.is_keyboard_event());

        assert!(!Event::MouseMove { x: 0.0, y: 0.0 }.is_keyboard_event());
    }

    #[test]
    fn test_is_move_event() {
        assert!(Event::MouseMove { x: 0.0, y: 0.0 }.is_move_event());
        assert!(
            !Event::MouseDown {
                x: 0.0,
                y: 0.0,
                button: MouseButton::Left
            }
            .is_move_event()
        );
    }

    #[test]
    fn test_is_release_event() {
        assert!(
            Event::MouseUp {
                x: 0.0,
                y: 0.0,
                button: MouseButton::Left
            }
            .is_release_event()
        );
        assert!(
            !Event::MouseDown {
                x: 0.0,
                y: 0.0,
                button: MouseButton::Left
            }
            .is_release_event()
        );
    }

    #[test]
    fn test_is_press_event() {
        assert!(
            Event::MouseDown {
                x: 0.0,
                y: 0.0,
                button: MouseButton::Left
            }
            .is_press_event()
        );
        assert!(
            !Event::MouseUp {
                x: 0.0,
                y: 0.0,
                button: MouseButton::Left
            }
            .is_press_event()
        );
    }

    #[test]
    fn test_is_broadcast() {
        // 鼠标移动/按下/释放/滚动 都是广播事件
        assert!(Event::MouseMove { x: 0.0, y: 0.0 }.is_broadcast());
        // MouseDown/MouseUp 是 hit-test 精确分发，不是广播
        assert!(
            !Event::MouseDown {
                x: 0.0,
                y: 0.0,
                button: MouseButton::Left
            }
            .is_broadcast()
        );
        assert!(
            !Event::MouseUp {
                x: 0.0,
                y: 0.0,
                button: MouseButton::Left
            }
            .is_broadcast()
        );
        assert!(
            Event::MouseScroll {
                dx: 0.0,
                dy: 0.0,
                x: 0.0,
                y: 0.0
            }
            .is_broadcast()
        );

        // 键盘/焦点事件是广播
        assert!(
            Event::KeyDown {
                key: Key::A,
                modifiers: Modifiers::default()
            }
            .is_broadcast()
        );
        assert!(Event::FocusIn.is_broadcast());
    }

    // === Modifiers ===

    #[test]
    fn test_modifiers_default() {
        let m = Modifiers::default();
        assert!(!m.shift);
        assert!(!m.ctrl);
        assert!(!m.alt);
        assert!(!m.meta);
    }

    // === EventContext ===

    #[test]
    fn test_event_context_default() {
        let ctx = EventContext::default();
        assert_eq!(ctx.mouse_pos, (0.0, 0.0));
        assert_eq!(ctx.mouse_pressed, [false; 3]);
        assert!(ctx.focused_component.is_none());
        assert!(!ctx.event_stopped);
    }
}
