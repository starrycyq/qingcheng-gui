//! 运行时子组件增删——事件回调中动态添加/移除子组件
//!
//! `run` 闭包是 `FnOnce`，只在初始化时执行一次。事件回调是 `'static` 闭包，
//! 不能捕获 `&mut Container`。本模块通过 `thread_local` 请求队列绕过此限制：
//! 回调中调用 `request_add_child` / `request_remove_child` 设置请求，
//! 框架在 `update_frame` 中处理请求，找到目标容器并增删子组件。
//!
//! # Example
//! ```rust,no_run
//! use qingcheng_gui::prelude::*;
//! use qingcheng_gui::child_ops::{request_add_child, request_remove_child};
//!
//! // 在事件回调中：
//! let child = Box::new(Label::new("new_item", "新条目"));
//! request_add_child("list_section".to_string(), child);
//!
//! request_remove_child("list_section".to_string(), "item_3".to_string());
//! ```

use std::cell::RefCell;

use crate::framework::Component;

/// 子组件增删请求
pub enum ChildRequest {
    /// 添加子组件到指定容器
    Add {
        parent_id: String,
        child: Box<dyn Component>,
    },
    /// 从指定容器移除子组件
    Remove { parent_id: String, child_id: String },
}

thread_local! {
    static CHILD_REQUESTS: RefCell<Vec<ChildRequest>> = const { RefCell::new(Vec::new()) };
}

/// 请求添加子组件到指定容器（容器按 id 查找）
///
/// 在事件回调中调用，框架在下一帧 `update_frame` 中处理。
pub fn request_add_child(parent_id: String, child: Box<dyn Component>) {
    CHILD_REQUESTS.with(|reqs| {
        reqs.borrow_mut()
            .push(ChildRequest::Add { parent_id, child });
    });
}

/// 请求从指定容器移除子组件（子组件按 id 查找）
pub fn request_remove_child(parent_id: String, child_id: String) {
    CHILD_REQUESTS.with(|reqs| {
        reqs.borrow_mut().push(ChildRequest::Remove {
            parent_id,
            child_id,
        });
    });
}

/// 处理所有待处理的子组件增删请求（由框架 `update_frame` 调用）
/// 处理线程局部的子组件增删请求。返回是否有实际变更（用于焦点序重建）。
pub(crate) fn process_child_requests(tree: &mut crate::framework::ComponentTree) -> bool {
    let mut changed = false;
    CHILD_REQUESTS.with(|reqs| {
        let requests = reqs.borrow_mut().drain(..).collect::<Vec<_>>();
        for req in requests {
            match req {
                ChildRequest::Add { parent_id, child } => {
                    if let Some(parent) = tree.find_component_mut(&parent_id) {
                        if let Some(children) = parent.children_mut() {
                            children.push(child);
                            changed = true;
                        }
                        // 通知容器重新布局（动态加的行否则 rect 恒 0）
                        parent.on_children_changed();
                    }
                }
                ChildRequest::Remove {
                    parent_id,
                    child_id,
                } => {
                    if let Some(parent) = tree.find_component_mut(&parent_id) {
                        if let Some(children) = parent.children_mut() {
                            let before = children.len();
                            children.retain(|c| c.id() != child_id.as_str());
                            if children.len() != before {
                                changed = true;
                                parent.on_children_changed();
                            }
                        }
                    }
                }
            }
        }
    });
    if changed {
        // 只通知直接父容器不够：外层 ScrollContainer 的内容高度/滚动范围
        // 也必须刷新，否则动态加的行滚不到。递归重排一次整棵树。
        tree.refresh_layout();
        tree.rebuild_focus_order();
    }
    changed
}
