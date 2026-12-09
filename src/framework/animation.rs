#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub enum Easing {
    Linear,
    EaseInQuad,
    EaseOutQuad,
    EaseInOutQuad,
    EaseInCubic,
    EaseOutCubic,
    EaseInOutCubic,
    EaseInQuart,
    EaseOutQuart,
    EaseInOutQuart,
    EaseInBack,
    EaseOutBack,
    EaseInOutBack,
    EaseOutElastic,
    EaseOutBounce,
    /// 自定义贝塞尔曲线 (x1, y1, x2, y2)
    CubicBezier(f32, f32, f32, f32),
    /// 弹簧效果 (张力, 摩擦)
    Spring(f32, f32),
}

impl Easing {
    pub fn apply(&self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Easing::Linear => t,
            Easing::EaseInQuad => t * t,
            Easing::EaseOutQuad => 1.0 - (1.0 - t) * (1.0 - t),
            Easing::EaseInOutQuad => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
                }
            }
            Easing::EaseInCubic => t * t * t,
            Easing::EaseOutCubic => 1.0 - (1.0 - t).powi(3),
            Easing::EaseInOutCubic => {
                if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
                }
            }
            Easing::EaseInQuart => t * t * t * t,
            Easing::EaseOutQuart => 1.0 - (1.0 - t).powi(4),
            Easing::EaseInOutQuart => {
                if t < 0.5 {
                    8.0 * t * t * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(4) / 2.0
                }
            }
            Easing::EaseInBack => {
                let c1 = 1.70158;
                let c3 = c1 + 1.0;
                c3 * t * t * t - c1 * t * t
            }
            Easing::EaseOutBack => {
                let c1 = 1.70158;
                let c3 = c1 + 1.0;
                1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
            }
            Easing::EaseInOutBack => {
                let c1 = 1.70158;
                let c2 = c1 * 1.525;
                if t < 0.5 {
                    ((2.0 * t).powi(2) * ((c2 + 1.0) * 2.0 * t - c2)) / 2.0
                } else {
                    ((2.0 * t - 2.0).powi(2) * ((c2 + 1.0) * (t * 2.0 - 2.0) + c2) + 2.0) / 2.0
                }
            }
            Easing::EaseOutElastic => {
                if t == 0.0 {
                    0.0
                } else if t == 1.0 {
                    1.0
                } else {
                    let c4 = (2.0 * std::f32::consts::PI) / 3.0;
                    2.0_f32.powf(-10.0 * t) * ((t * 10.0 - 0.75) * c4).sin() + 1.0
                }
            }
            Easing::EaseOutBounce => {
                let n1 = 7.5625;
                let d1 = 2.75;
                if t < 1.0 / d1 {
                    n1 * t * t
                } else if t < 2.0 / d1 {
                    let t = t - 1.5 / d1;
                    n1 * t * t + 0.75
                } else if t < 2.5 / d1 {
                    let t = t - 2.25 / d1;
                    n1 * t * t + 0.9375
                } else {
                    let t = t - 2.625 / d1;
                    n1 * t * t + 0.984375
                }
            }
            Easing::CubicBezier(x1, y1, x2, y2) => cubic_bezier(t, *x1, *y1, *x2, *y2),
            Easing::Spring(tension, friction) => {
                // 简化的弹簧效果（使用阻尼振荡近似）
                let omega = tension.sqrt();
                let zeta = friction / (2.0 * omega);
                if zeta < 1.0 {
                    let wd = omega * (1.0 - zeta * zeta).sqrt();
                    let a = 1.0;
                    let b = zeta * omega / wd;
                    let envelope = (-zeta * omega * t).exp();
                    let oscillation = a * (wd * t).cos() + b * (wd * t).sin();
                    1.0 - envelope * oscillation
                } else {
                    // 过阻尼
                    1.0 - (-omega * t).exp()
                }
            }
        }
    }

    /// 获取缓动函数的名称（用于调试）
    #[allow(dead_code)]
    pub fn name(&self) -> &'static str {
        match self {
            Easing::Linear => "Linear",
            Easing::EaseInQuad => "EaseInQuad",
            Easing::EaseOutQuad => "EaseOutQuad",
            Easing::EaseInOutQuad => "EaseInOutQuad",
            Easing::EaseInCubic => "EaseInCubic",
            Easing::EaseOutCubic => "EaseOutCubic",
            Easing::EaseInOutCubic => "EaseInOutCubic",
            Easing::EaseInQuart => "EaseInQuart",
            Easing::EaseOutQuart => "EaseOutQuart",
            Easing::EaseInOutQuart => "EaseInOutQuart",
            Easing::EaseInBack => "EaseInBack",
            Easing::EaseOutBack => "EaseOutBack",
            Easing::EaseInOutBack => "EaseInOutBack",
            Easing::EaseOutElastic => "EaseOutElastic",
            Easing::EaseOutBounce => "EaseOutBounce",
            Easing::CubicBezier(_, _, _, _) => "CubicBezier",
            Easing::Spring(_, _) => "Spring",
        }
    }
}

/// 计算三次贝塞尔曲线
fn cubic_bezier(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    // 使用牛顿迭代法求解 x 值对应的 t
    let mut t = t;
    for _ in 0..8 {
        let x = 3.0 * (1.0 - t) * (1.0 - t) * t * x1 + 3.0 * (1.0 - t) * t * t * x2 + t * t * t;
        let dx = 3.0 * (1.0 - t) * (1.0 - t) * x1
            + 6.0 * (1.0 - t) * t * (x2 - x1)
            + 3.0 * t * t * (1.0 - x2);
        if dx.abs() < 1e-6 {
            break;
        }
        t = t - (x - t) / dx;
        t = t.clamp(0.0, 1.0);
    }

    // 计算 y 值
    3.0 * (1.0 - t) * (1.0 - t) * t * y1 + 3.0 * (1.0 - t) * t * t * y2 + t * t * t
}

impl Default for Easing {
    fn default() -> Self {
        Easing::EaseOutQuad
    }
}

/// 动画状态
#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(dead_code)]
pub enum AnimationState {
    Idle,      // 空闲状态
    Running,   // 正在运行
    Paused,    // 暂停
    Completed, // 已完成
    Cancelled, // 已取消
}

/// 基础动画结构
#[derive(Clone, Debug)]
pub struct Animation {
    pub from: f32,
    pub to: f32,
    pub current: f32,
    pub duration: f32,
    pub elapsed: f32,
    pub easing: Easing,
    pub state: AnimationState,
    /// 是否循环播放：None = 无限循环，Some(n) = 循环 n 次
    pub loop_count: Option<u32>,
    /// 当前循环次数
    current_loop: u32,
    /// 是否往返播放（yoyo）
    pub yoyo: bool,
    /// 延迟开始时间
    pub delay: f32,
    delay_elapsed: f32,
    /// 完成回调标记（外部检查）
    pub just_completed: bool,
}

impl Animation {
    pub fn new(initial: f32) -> Self {
        Self {
            from: initial,
            to: initial,
            current: initial,
            duration: 0.25,
            elapsed: 0.25,
            easing: Easing::EaseOutQuad,
            state: AnimationState::Idle,
            loop_count: Some(1), // 默认播放 1 次
            current_loop: 0,
            yoyo: false,
            delay: 0.0,
            delay_elapsed: 0.0,
            just_completed: false,
        }
    }

    #[allow(dead_code)]
    pub fn duration(mut self, duration: f32) -> Self {
        self.duration = duration;
        self
    }

    #[allow(dead_code)]
    pub fn easing(mut self, easing: Easing) -> Self {
        self.easing = easing;
        self
    }

    #[allow(dead_code)]
    pub fn loop_count(mut self, count: u32) -> Self {
        self.loop_count = Some(count);
        self
    }

    #[allow(dead_code)]
    pub fn infinite_loop(mut self) -> Self {
        self.loop_count = None;
        self
    }

    #[allow(dead_code)]
    pub fn yoyo(mut self) -> Self {
        self.yoyo = true;
        self
    }

    #[allow(dead_code)]
    pub fn delay(mut self, delay: f32) -> Self {
        self.delay = delay;
        self
    }

    pub fn set_target(&mut self, target: f32) {
        if (target - self.to).abs() > 0.001 {
            self.from = self.current;
            self.to = target;
            self.elapsed = 0.0;
            self.delay_elapsed = 0.0;
            self.state = AnimationState::Running;
            self.just_completed = false;
        }
    }

    pub fn update(&mut self, dt: f32) {
        let dt = dt.min(0.05);
        self.just_completed = false;

        // 处理延迟
        if self.delay_elapsed < self.delay {
            self.delay_elapsed += dt;
            if self.delay_elapsed < self.delay {
                return;
            }
        }

        if self.state != AnimationState::Running {
            return;
        }

        self.elapsed += dt;
        let t = (self.elapsed / self.duration).min(1.0);
        let eased_t = self.easing.apply(t);
        self.current = self.from + (self.to - self.from) * eased_t;

        if t >= 1.0 {
            self.current = self.to;
            self.just_completed = true;
            self.handle_completion();
        }
    }

    fn handle_completion(&mut self) {
        // 处理循环：loop_count 为 None 表示无限循环，Some(n) 表示循环 n 次
        match self.loop_count {
            Some(count) if self.current_loop >= count - 1 => {
                // 已达到指定循环次数，停止
                self.state = AnimationState::Completed;
            }
            Some(_) => {
                // 还有剩余循环次数
                self.current_loop += 1;
                if self.yoyo {
                    std::mem::swap(&mut self.from, &mut self.to);
                }
                self.elapsed = 0.0;
                self.state = AnimationState::Running;
            }
            None => {
                // None = 无限循环
                if self.yoyo {
                    std::mem::swap(&mut self.from, &mut self.to);
                }
                self.elapsed = 0.0;
                self.state = AnimationState::Running;
            }
        }
    }

    pub fn is_done(&self) -> bool {
        self.state == AnimationState::Completed
    }

    /// 动画是否活跃（正在运行或刚完成）
    pub fn is_active(&self) -> bool {
        self.state == AnimationState::Running || self.just_completed
    }

    pub fn value(&self) -> f32 {
        self.current
    }

    #[allow(dead_code)]
    pub fn reset(&mut self, value: f32) {
        self.from = value;
        self.to = value;
        self.current = value;
        self.elapsed = self.duration;
        self.state = AnimationState::Idle;
        self.current_loop = 0;
        self.just_completed = false;
    }

    #[allow(dead_code)]
    pub fn pause(&mut self) {
        if self.state == AnimationState::Running {
            self.state = AnimationState::Paused;
        }
    }

    #[allow(dead_code)]
    pub fn resume(&mut self) {
        if self.state == AnimationState::Paused {
            self.state = AnimationState::Running;
        }
    }

    #[allow(dead_code)]
    pub fn cancel(&mut self) {
        self.state = AnimationState::Cancelled;
    }

    /// 获取当前进度 (0.0 - 1.0)
    #[allow(dead_code)]
    pub fn progress(&self) -> f32 {
        if self.duration > 0.0 {
            (self.elapsed / self.duration).clamp(0.0, 1.0)
        } else {
            1.0
        }
    }
}

impl Default for Animation {
    fn default() -> Self {
        Self::new(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_easing_linear() {
        let easing = Easing::Linear;
        assert_eq!(easing.apply(0.0), 0.0);
        assert_eq!(easing.apply(0.5), 0.5);
        assert_eq!(easing.apply(1.0), 1.0);
    }

    #[test]
    fn test_easing_ease_in_quad() {
        let easing = Easing::EaseInQuad;
        assert_eq!(easing.apply(0.0), 0.0);
        assert_eq!(easing.apply(0.5), 0.25); // 0.5^2
        assert_eq!(easing.apply(1.0), 1.0);
    }

    #[test]
    fn test_easing_ease_out_quad() {
        let easing = Easing::EaseOutQuad;
        assert_eq!(easing.apply(0.0), 0.0);
        // 1 - (1 - 0.5)^2 = 1 - 0.25 = 0.75
        assert!((easing.apply(0.5) - 0.75).abs() < 0.001);
        assert_eq!(easing.apply(1.0), 1.0);
    }

    #[test]
    fn test_animation_new() {
        let anim = Animation::new(50.0);
        assert_eq!(anim.current, 50.0);
        assert_eq!(anim.from, 50.0);
        assert_eq!(anim.to, 50.0);
    }

    #[test]
    fn test_animation_set_target() {
        let mut anim = Animation::new(0.0);
        anim.set_target(100.0);
        assert_eq!(anim.to, 100.0);
        assert_eq!(anim.from, 0.0);
        assert_eq!(anim.state, AnimationState::Running);
    }

    #[test]
    fn test_animation_update() {
        let mut anim = Animation::new(0.0);
        anim.set_target(100.0);
        anim.duration = 1.0; // 1 second duration

        // Update for 0.5 seconds
        anim.update(0.5);
        // With EaseOutQuad, at t=0.5, value should be around 75
        assert!(anim.current > 0.0 && anim.current < 100.0);
    }

    #[test]
    fn test_animation_is_done() {
        let mut anim = Animation::new(0.0);
        // Animation::new sets state = Idle, so not done
        assert!(!anim.is_done());

        anim.set_target(100.0);
        // After set_target, state = Running, not done
        assert!(!anim.is_done());

        // update() limits dt to 0.05, so we need multiple updates
        // duration is 0.25, so we need at least 5 updates of 0.05 each
        for _ in 0..6 {
            anim.update(0.05);
        }
        assert!(anim.is_done());
    }

    #[test]
    fn test_animation_value() {
        let anim = Animation::new(42.0);
        assert_eq!(anim.value(), 42.0);
    }

    #[test]
    fn test_easing_clamp() {
        let easing = Easing::Linear;
        assert_eq!(easing.apply(-0.5), 0.0);
        assert_eq!(easing.apply(1.5), 1.0);
    }

    #[test]
    fn test_animation_default_plays_once() {
        // 默认 loop_count = Some(1)，播放一次后应完成
        let mut anim = Animation::new(0.0);
        anim.set_target(100.0);
        anim.duration = 0.1;

        // 推进到完成
        for _ in 0..4 {
            anim.update(0.05);
        }

        assert!(anim.is_done(), "default animation should complete after 1 play");
    }

    #[test]
    fn test_animation_infinite_loop() {
        // infinite_loop() 设置 loop_count = None，应无限循环
        let mut anim = Animation::new(0.0)
            .infinite_loop();
        anim.duration = 0.1;
        anim.set_target(100.0);

        // 推进多个周期
        for _ in 0..20 {
            anim.update(0.05);
        }

        assert!(!anim.is_done(), "infinite loop should never complete");
        assert_eq!(anim.state, AnimationState::Running);
    }

    #[test]
    fn test_animation_loop_count() {
        // loop_count(3) 应循环 3 次后完成
        let mut anim = Animation::new(0.0)
            .loop_count(3);
        anim.duration = 0.1;
        anim.set_target(100.0);

        // 每次循环需要 2 个 update（0.05 * 2 = 0.1 = duration）
        // 3 次循环 = 6 个 update
        for _ in 0..6 {
            anim.update(0.05);
        }

        assert!(anim.is_done(), "should complete after 3 loops");
    }

    #[test]
    fn test_animation_yoyo() {
        // yoyo 模式：第一次 0→100，完成后交换，第二次 100→0
        let mut anim = Animation::new(0.0)
            .loop_count(2)
            .yoyo();
        anim.duration = 0.1;
        anim.set_target(100.0);

        // 第一次循环：0 → 100
        anim.update(0.05);
        anim.update(0.05);
        // 完成后 handle_completion 已交换 from/to
        assert_eq!(anim.from, 100.0); // 交换后 from=100
        assert_eq!(anim.to, 0.0);     // 交换后 to=0
        assert!(!anim.is_done());

        // 第二次循环：100 → 0
        anim.update(0.05);
        anim.update(0.05);

        assert!(anim.is_done(), "should complete after 2 yoyo loops");
    }

    #[test]
    fn test_animation_is_done_simplified() {
        // is_done() 现在只检查 state == Completed
        let mut anim = Animation::new(0.0);
        assert!(!anim.is_done()); // Idle

        anim.set_target(100.0);
        assert!(!anim.is_done()); // Running

        anim.state = AnimationState::Completed;
        assert!(anim.is_done());
    }
}
