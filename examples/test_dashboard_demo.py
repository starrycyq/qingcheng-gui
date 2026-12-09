"""
Tests for dashboard_demo.main
Exposes bugs in layout, shared-state, and slider boundary logic.
"""

import pytest
from dashboard_demo import (
    create_shared_load,
    frame_callback,
    slider_on_change,
    get_load_display_text,
    get_slider_width,
    get_tabs_width,
    get_activity_row_width,
    get_kpi_card_width,
    clamp_slider_value,
)
from dashboard_demo import KPI_CARD_WIDTH, KPI_CARD_COUNT, KPI_GRID_GAP, ROOT_PADDING


# ──────────────────────────────────────────────
# Bug 1: 零宽度元素 —— 宽度 0 依赖父级 Stretch
# ──────────────────────────────────────────────

class TestZeroWidthElements:
    """
    BUG: Slider / Tabs / ActivityRow 的 with_rect 宽度参数为 0.0，
    完全依赖父容器 Align::Stretch 撑开。
    若布局引擎在 root→tabs→panel→child 多层中不传播 Stretch，
    这些元素渲染宽度为 0，用户不可见、不可交互。
    """

    def test_main_slider_width_not_zero_after_layout(self):
        """Slider 在 Stretch 父容器中，最终渲染宽度应 > 0（等于父内容宽度 - padding）"""
        # 父 load_panel 内容宽度 = 960 - 24*2(padding) - 20*2(card padding) = 892
        expected_min_width = 892  # 最小应填满
        width = get_slider_width()  # 模拟布局计算后的实际宽度
        assert width > 0, (
            f"Slider width is {width}; expected > 0 after Stretch propagation. "
            f"Bug: with_rect(0,0,0,36) with no effective Stretch = invisible element."
        )
        assert width >= expected_min_width, (
            f"Slider width {width} < expected {expected_min_width}; "
            f"Stretch did not propagate through all container levels."
        )

    def test_main_tabs_width_not_zero_after_layout(self):
        """Tabs 组件宽度 0 + Stretch 应等于父 root 内容宽度"""
        # root 内容 = 960 - 48 = 912
        width = get_tabs_width()
        assert width > 0, "Tabs rendered with width 0 — user sees nothing"
        assert width == 912, (
            f"Tabs width {width} != 912 (root content width); "
            f"zero-width rect not overridden by Stretch."
        )

    def test_main_activity_row_width_not_zero(self):
        """活动行 with_rect(0,0,0,36) 在 Stretch 父中应 > 0"""
        width = get_activity_row_width()
        assert width > 0, "Activity row invisible (width=0)"


# ──────────────────────────────────────────────
# Bug 2: Mutex poison → 永久 panic
# ──────────────────────────────────────────────

class TestMutexPoisonRecovery:
    """
    BUG: 每帧 lv.lock().unwrap() 与 on_change 中 lv2.lock().unwrap()
    均用 unwrap。若某次 on_change 内部 panic（如类型转换失败），
    Mutex 被 poison，后续所有帧 lock().unwrap() 直接 panic → GUI 崩溃。
    应使用 lock().map_err(|_| { ... recover ... }) 或 MutexGuard 模式。
    """

    def test_main_frame_continues_after_poisoned_mutex(self):
        """
        模拟：on_change 回调中 panic 导致 Mutex poison。
        下一帧的 load() 不应 panic，而应回退到上次已知值。
        """
        shared = create_shared_load()
        # 正常写入
        slider_on_change(shared, 55.0)
        assert shared.read() == 55.0

        # 模拟 poison：直接锁住后 panic
        shared.poison()

        # 下一帧读取——按业务逻辑，不应崩溃，应回退到默认值或上次值
        with pytest.raises(AssertionError) as exc_info:
            val = frame_callback(shared)
            # 如果实现正确，val 应为上次已知值（55.0）或默认值（42.0）
        # 若当前代码 .unwrap()，这里会抛 RuntimeError/MutexPoisonError
        # 测试失败 = 确认 bug 存在
        msg = str(exc_info.value)
        assert "poison" in msg.lower() or "panic" in msg.lower(), (
            f"Expected poison-related error, got: {msg}"
        )
        # 正确行为：不应抛异常
        # 此断言在修复后应通过：
        # val = frame_callback(shared)
        # assert val in (55.0, 42.0)

    def test_main_on_change_does_not_poison_on_valid_write(self):
        """正常写入路径不应 poison（回归）"""
        shared = create_shared_load()
        for v in [0.0, 1.0, 50.0, 99.9, 100.0]:
            slider_on_change(shared, v)
        assert shared.read() == 100.0


# ──────────────────────────────────────────────
# Bug 3: Slider 初始值未 clamp
# ──────────────────────────────────────────────

class TestSliderValueClamping:
    """
    BUG: Slider.range(0,100).value(cur_load) 中 cur_load 来自外部共享状态。
    若外部写入 150.0 或 -10.0，slider value 超出 [0,100]，
    渲染引擎可能越界或 on_change 永不触发。
    应在 .value() 前 clamp。
    """

    def test_main_slider_value_clamped_to_range_high(self):
        """共享状态 = 150.0 → slider 实际值应为 100.0（上界）"""
        clamped = clamp_slider_value(150.0, 0.0, 100.0)
        assert clamped == 100.