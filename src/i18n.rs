//! 国际化（i18n）—— 简单翻译机制
//!
//! 用法：
//! ```rust
//! use qingcheng_gui::i18n::{set_locale, tr};
//!
//! set_locale("zh-CN");
//! assert_eq!(tr("btn_ok"), "确定");
//!
//! set_locale("en-US");
//! assert_eq!(tr("btn_ok"), "OK");
//! ```

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

static LOCALES: LazyLock<Mutex<HashMap<String, HashMap<&'static str, &'static str>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static CURRENT_LOCALE: LazyLock<Mutex<String>> = LazyLock::new(|| Mutex::new("zh-CN".to_string()));

/// 内置翻译表
fn builtin_translations() -> HashMap<String, HashMap<&'static str, &'static str>> {
    let mut map = HashMap::new();

    // zh-CN
    let mut zh = HashMap::new();
    zh.insert("btn_ok", "确定");
    zh.insert("btn_cancel", "取消");
    zh.insert("btn_save", "保存");
    zh.insert("btn_open", "打开");
    zh.insert("btn_close", "关闭");
    zh.insert("btn_clear", "清空");
    zh.insert("btn_generate", "生成");
    zh.insert("input_title", "标题");
    zh.insert("input_placeholder", "请输入内容...");
    zh.insert("dialog_confirm", "确认");
    zh.insert("dialog_error", "错误");
    zh.insert("dialog_success", "成功");
    zh.insert("dialog_warning", "警告");
    zh.insert("toast_saved", "已保存");
    zh.insert("toast_deleted", "已删除");
    zh.insert("toast_error", "操作失败");
    zh.insert("select_placeholder", "请选择...");
    zh.insert("checkbox_agree", "同意协议");
    zh.insert("tab_basic", "基础组件");
    zh.insert("tab_form", "表单控件");
    zh.insert("tab_data", "数据展示");
    zh.insert("tab_feedback", "反馈组件");
    map.insert("zh-CN".to_string(), zh);

    // en-US
    let mut en = HashMap::new();
    en.insert("btn_ok", "OK");
    en.insert("btn_cancel", "Cancel");
    en.insert("btn_save", "Save");
    en.insert("btn_open", "Open");
    en.insert("btn_close", "Close");
    en.insert("btn_clear", "Clear");
    en.insert("btn_generate", "Generate");
    en.insert("input_title", "Title");
    en.insert("input_placeholder", "Enter text...");
    en.insert("dialog_confirm", "Confirm");
    en.insert("dialog_error", "Error");
    en.insert("dialog_success", "Success");
    en.insert("dialog_warning", "Warning");
    en.insert("toast_saved", "Saved");
    en.insert("toast_deleted", "Deleted");
    en.insert("toast_error", "Operation failed");
    en.insert("select_placeholder", "Select...");
    en.insert("checkbox_agree", "I agree");
    en.insert("tab_basic", "Basic");
    en.insert("tab_form", "Form");
    en.insert("tab_data", "Data");
    en.insert("tab_feedback", "Feedback");
    map.insert("en-US".to_string(), en);

    map
}

/// 设置当前 locale
pub fn set_locale(locale: &str) {
    if let Ok(mut map) = LOCALES.lock() {
        if map.is_empty() {
            *map = builtin_translations();
        }
        if let Ok(mut current) = CURRENT_LOCALE.lock() {
            *current = locale.to_string();
        }
    }
}

/// 获取当前 locale
pub fn current_locale() -> String {
    CURRENT_LOCALE
        .lock()
        .map(|l| l.clone())
        .unwrap_or_else(|_| "zh-CN".to_string())
}

/// 翻译函数
///
/// 如果找不到 key，返回 key 本身（方便开发时发现遗漏翻译）
pub fn tr(key: &str) -> String {
    let map = LOCALES.lock().unwrap_or_else(|e| e.into_inner());
    if map.is_empty() {
        let builtin = builtin_translations();
        let locale = CURRENT_LOCALE
            .lock()
            .map(|l| l.clone())
            .unwrap_or_else(|_| "zh-CN".to_string());
        if let Some(entries) = builtin.get(&locale) {
            return entries.get(key).copied().unwrap_or(key).to_string();
        }
        return key.to_string();
    }

    let locale = CURRENT_LOCALE
        .lock()
        .map(|l| l.clone())
        .unwrap_or_else(|_| "zh-CN".to_string());
    if let Some(entries) = map.get(&locale) {
        return entries.get(key).copied().unwrap_or(key).to_string();
    }
    key.to_string()
}

/// 注册自定义翻译——合并到已有翻译表，不覆盖内置翻译
pub fn register_translations(locale: &str, entries: HashMap<&'static str, &'static str>) {
    if let Ok(mut map) = LOCALES.lock() {
        if map.is_empty() {
            *map = builtin_translations();
        }
        // 合并：保留内置翻译，只添加/覆盖自定义 key
        let existing = map.entry(locale.to_string()).or_insert_with(HashMap::new);
        for (k, v) in entries {
            existing.insert(k, v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_i18n() {
        // 全部在一个测试函数里，避免并行执行干扰全局 locale 状态
        set_locale("zh-CN");
        assert_eq!(tr("nonexistent_key"), "nonexistent_key");
        assert_eq!(tr("btn_ok"), "确定");
        assert_eq!(tr("btn_cancel"), "取消");

        set_locale("en-US");
        assert_eq!(tr("btn_ok"), "OK");
        assert_eq!(tr("btn_cancel"), "Cancel");

        set_locale("zh-CN");
        assert_eq!(current_locale(), "zh-CN");
    }
}
