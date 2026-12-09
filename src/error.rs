//! 清诚 GUI 错误类型定义
//!
//! 所有库内可能失败的操作都返回 `QcResult<T>`，而非 panic。

use std::fmt;

/// 清诚 GUI 统一错误类型
#[derive(Debug)]
pub enum QcError {
    /// 窗口创建失败
    WindowCreation(String),
    /// OpenGL 上下文创建失败
    GlContext(String),
    /// OpenGL 渲染错误
    GlRender(String),
    /// 字体加载失败
    FontLoad(String),
    /// 字体解析失败
    FontParse(String),
    /// 着色器编译失败
    ShaderCompile(String),
    /// 资源加载失败
    Resource(String),
    /// 平台不支持的操作
    Platform(String),
    /// 其他错误
    Other(String),
}

impl fmt::Display for QcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WindowCreation(msg) => write!(f, "窗口创建失败: {}", msg),
            Self::GlContext(msg) => write!(f, "OpenGL 上下文错误: {}", msg),
            Self::GlRender(msg) => write!(f, "OpenGL 渲染错误: {}", msg),
            Self::FontLoad(msg) => write!(f, "字体加载失败: {}", msg),
            Self::FontParse(msg) => write!(f, "字体解析失败: {}", msg),
            Self::ShaderCompile(msg) => write!(f, "着色器编译失败: {}", msg),
            Self::Resource(msg) => write!(f, "资源加载失败: {}", msg),
            Self::Platform(msg) => write!(f, "平台错误: {}", msg),
            Self::Other(msg) => write!(f, "{}", msg),
        }
    }
}

impl std::error::Error for QcError {}

/// 清诚 GUI 的 Result 类型别名
pub type QcResult<T> = Result<T, QcError>;

// 从常见的字符串错误转换
impl From<String> for QcError {
    fn from(s: String) -> Self {
        Self::Other(s)
    }
}

impl From<&str> for QcError {
    fn from(s: &str) -> Self {
        Self::Other(s.to_string())
    }
}

impl From<std::io::Error> for QcError {
    fn from(e: std::io::Error) -> Self {
        Self::Resource(e.to_string())
    }
}
