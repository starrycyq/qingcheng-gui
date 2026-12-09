//! 文件对话框——跨平台打开/保存文件
//!
//! 使用 rfd crate，封装为简单 API。

use std::path::PathBuf;

/// 打开文件选择器
///
/// # Example
/// ```rust,no_run
/// use qingcheng_gui::file_dialog::open_file;
/// if let Some(path) = open_file(None, Some("选择图片"), &["png", "jpg"]) {
///     println!("选择了: {}", path.display());
/// }
/// ```
pub fn open_file(
    start_dir: Option<&str>,
    title: Option<&str>,
    extensions: &[&str],
) -> Option<PathBuf> {
    let mut dialog = rfd::FileDialog::new().set_title(title.unwrap_or("打开文件"));

    if let Some(dir) = start_dir {
        dialog = dialog.set_directory(dir);
    }

    for ext in extensions {
        dialog = dialog.add_filter(*ext, &[ext]);
    }

    dialog.pick_file()
}

/// 保存文件选择器
///
/// # Example
/// ```rust,no_run
/// use qingcheng_gui::file_dialog::save_file;
/// if let Some(path) = save_file(None, Some("保存文件"), &["png"]) {
///     println!("保存到: {}", path.display());
/// }
/// ```
pub fn save_file(
    start_dir: Option<&str>,
    title: Option<&str>,
    extensions: &[&str],
) -> Option<PathBuf> {
    let mut dialog = rfd::FileDialog::new()
        .set_title(title.unwrap_or("保存文件"))
        .set_file_name("untitled");

    if let Some(dir) = start_dir {
        dialog = dialog.set_directory(dir);
    }

    for ext in extensions {
        dialog = dialog.add_filter(*ext, &[ext]);
    }

    dialog.save_file()
}

/// 选择目录
///
/// # Example
/// ```rust,no_run
/// use qingcheng_gui::file_dialog::pick_directory;
/// if let Some(dir) = pick_directory(None, Some("选择目录")) {
///     println!("选择了: {}", dir.display());
/// }
/// ```
#[allow(dead_code)]
pub fn pick_directory(start_dir: Option<&str>, title: Option<&str>) -> Option<PathBuf> {
    let dialog = rfd::FileDialog::new()
        .set_title(title.unwrap_or("选择目录"))
        .set_directory(start_dir.unwrap_or("."));

    dialog.pick_folder()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_open_file_signature() {
        // 不实际调用 GUI，只验证函数签名可编译
        let _ = open_file as fn(Option<&str>, Option<&str>, &[&str]) -> Option<PathBuf>;
    }

    #[test]
    fn test_save_file_signature() {
        let _ = save_file as fn(Option<&str>, Option<&str>, &[&str]) -> Option<PathBuf>;
    }

    #[test]
    fn test_pick_directory_signature() {
        let _ = pick_directory as fn(Option<&str>, Option<&str>) -> Option<PathBuf>;
    }
}
