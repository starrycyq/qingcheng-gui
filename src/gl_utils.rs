//! OpenGL 工具函数 — 着色器编译、程序链接等共享逻辑
//!
//! 错误处理策略：着色器编译/链接失败属于不可恢复的 GPU 驱动错误，
//! 采用 fail-fast 策略（panic），与 GPU 驱动行为一致。
//! 可恢复错误（如字体加载失败）应使用 `QcResult<T>`。

use glow::Context;
use glow::HasContext;

/// 编译并链接顶点着色器和片段着色器为一个 GL 程序
///
/// 失败时 panic 并输出详细的着色器日志（与 GPU 驱动错误一致的 fail-fast 策略）
pub unsafe fn create_program(gl: &Context, vs: &str, fs: &str) -> glow::NativeProgram {
    unsafe {
        let vertex = gl.create_shader(glow::VERTEX_SHADER).unwrap();
        gl.shader_source(vertex, vs);
        gl.compile_shader(vertex);
        assert!(
            gl.get_shader_compile_status(vertex),
            "Vertex shader compile error:\n{}",
            gl.get_shader_info_log(vertex)
        );

        let fragment = gl.create_shader(glow::FRAGMENT_SHADER).unwrap();
        gl.shader_source(fragment, fs);
        gl.compile_shader(fragment);
        assert!(
            gl.get_shader_compile_status(fragment),
            "Fragment shader compile error:\n{}",
            gl.get_shader_info_log(fragment)
        );

        let program = gl.create_program().unwrap();
        gl.attach_shader(program, vertex);
        gl.attach_shader(program, fragment);
        gl.link_program(program);
        assert!(
            gl.get_program_link_status(program),
            "Shader link error:\n{}",
            gl.get_program_info_log(program)
        );

        gl.detach_shader(program, vertex);
        gl.detach_shader(program, fragment);
        gl.delete_shader(vertex);
        gl.delete_shader(fragment);

        program
    }
}
