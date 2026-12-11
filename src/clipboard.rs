//! 剪贴板读写（Windows user32 FFI，零新依赖）
//! 支持 CF_UNICODETEXT（UTF-16LE），文本复制/粘贴。

/// UTF-8 字符串 → UTF-16LE 字节（含结尾 null）
fn to_utf16(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// UTF-16LE 字节 → String（去掉结尾 null）
fn from_utf16(buf: &[u8]) -> String {
    let count = buf.len() / 2;
    let u16s: Vec<u16> = (0..count)
        .map(|i| u16::from_le_bytes([buf[2 * i], buf[2 * i + 1]]))
        .take_while(|&u| u != 0)
        .collect();
    String::from_utf16_lossy(&u16s)
}

#[cfg(target_os = "windows")]
mod imp {
    use super::{from_utf16, to_utf16};

    type HMem = *mut std::ffi::c_void;

    unsafe extern "system" {
        fn OpenClipboard(hwnd: *mut std::ffi::c_void) -> i32;
        fn CloseClipboard() -> i32;
        fn EmptyClipboard() -> i32;
        fn SetClipboardData(format: u32, data: HMem) -> HMem;
        fn GetClipboardData(format: u32) -> HMem;
        fn GlobalAlloc(flags: u32, bytes: usize) -> HMem;
        fn GlobalLock(h: HMem) -> *mut std::ffi::c_void;
        fn GlobalUnlock(h: HMem) -> i32;
        fn GlobalFree(h: HMem) -> HMem;
        fn GlobalSize(h: HMem) -> usize;
    }

    const CF_UNICODETEXT: u32 = 13;
    const GMEM_MOVEABLE: u32 = 0x0002;
    const GMEM_ZEROINIT: u32 = 0x0040;

    /// 写入剪贴板。成功返回 true。
    pub fn set_text(text: &str) -> bool {
        unsafe {
            if OpenClipboard(std::ptr::null_mut()) == 0 {
                return false;
            }
            if EmptyClipboard() == 0 {
                CloseClipboard();
                return false;
            }
            let utf16 = to_utf16(text);
            let bytes = utf16.len() * 2;
            let h = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, bytes);
            if h.is_null() {
                CloseClipboard();
                return false;
            }
            let ptr = GlobalLock(h) as *mut u16;
            if ptr.is_null() {
                GlobalFree(h);
                CloseClipboard();
                return false;
            }
            std::ptr::copy_nonoverlapping(utf16.as_ptr(), ptr, utf16.len());
            GlobalUnlock(h);
            // SetClipboardData 成功后内存所有权转移给系统；失败时必须自己释放。
            if SetClipboardData(CF_UNICODETEXT, h).is_null() {
                GlobalFree(h);
                CloseClipboard();
                return false;
            }
            CloseClipboard();
            true
        }
    }

    /// 读取剪贴板。失败或为空返回 None。
    pub fn get_text() -> Option<String> {
        unsafe {
            if OpenClipboard(std::ptr::null_mut()) == 0 {
                return None;
            }
            let h = GetClipboardData(CF_UNICODETEXT);
            if h.is_null() {
                CloseClipboard();
                return None;
            }
            let ptr = GlobalLock(h) as *const u16;
            if ptr.is_null() {
                CloseClipboard();
                return None;
            }
            // 用 GlobalSize 定界，不能无上界地扫到 null（逻辑坏数据会越界读）
            let byte_len = GlobalSize(h);
            if byte_len < 2 {
                GlobalUnlock(h);
                CloseClipboard();
                return None;
            }
            let max_units = byte_len / 2;
            let mut len = 0usize;
            while len < max_units && *ptr.add(len) != 0 {
                len += 1;
            }
            let bytes = std::slice::from_raw_parts(ptr as *const u8, len * 2);
            let text = from_utf16(bytes);
            GlobalUnlock(h);
            CloseClipboard();
            if text.is_empty() { None } else { Some(text) }
        }
    }
}

#[cfg(target_os = "windows")]
pub use imp::{get_text, set_text};

#[cfg(not(target_os = "windows"))]
pub fn set_text(_text: &str) -> bool {
    false
}
#[cfg(not(target_os = "windows"))]
pub fn get_text() -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_utf16_roundtrip_ascii() {
        let s = "hello";
        let u16s = to_utf16(s);
        assert_eq!(u16s.len(), 6); // 5 字符 + null
        assert_eq!(u16s[5], 0);
        let bytes: Vec<u8> = u16s
            .iter()
            .flat_map(|&u| u.to_le_bytes().to_vec())
            .collect();
        assert_eq!(from_utf16(&bytes), "hello");
    }

    #[test]
    fn test_utf16_roundtrip_chinese() {
        let s = "清诚 GUI";
        let u16s = to_utf16(s);
        let bytes: Vec<u8> = u16s
            .iter()
            .flat_map(|&u| u.to_le_bytes().to_vec())
            .collect();
        assert_eq!(from_utf16(&bytes), "清诚 GUI");
    }

    #[test]
    fn test_utf16_roundtrip_newline() {
        let s = "line1\nline2";
        let u16s = to_utf16(s);
        let bytes: Vec<u8> = u16s
            .iter()
            .flat_map(|&u| u.to_le_bytes().to_vec())
            .collect();
        assert_eq!(from_utf16(&bytes), "line1\nline2");
    }
}
