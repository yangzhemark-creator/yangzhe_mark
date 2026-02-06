//! Tauri 命令模块
//!
//! 定义前端可调用的后端命令

use tauri::{command, AppHandle, Manager, WindowEvent};
use serde::{Serialize, Deserialize};
use crate::tab_manager::{GLOBAL_TAB_MANAGER, Tab};
use crate::storage::get_storage;
use crate::config::GLOBAL_CONFIG;

// ========== 请求/响应结构 ==========

#[derive(Debug, Deserialize)]
pub struct CreateTabRequest {
    pub url: String,
    pub activate: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct TabResponse {
    pub success: bool,
    pub tab: Option<Tab>,
    pub message: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TabsResponse {
    pub success: bool,
    pub tabs: Vec<Tab>,
    pub active_tab_id: Option<String>,
}

// ========== 标签页命令 ==========

/// 创建新标签页
#[command]
pub fn create_tab(request: CreateTabRequest) -> TabResponse {
    match GLOBAL_TAB_MANAGER.lock() {
        Ok(mut manager) => {
            let activate = request.activate.unwrap_or(true);
            let tab = manager.create_tab(request.url, activate);
            TabResponse {
                success: true,
                tab: Some(tab),
                message: None,
            }
        }
        Err(e) => TabResponse {
            success: false,
            tab: None,
            message: Some(format!("无法获取标签页管理器: {}", e)),
        }
    }
}

/// 关闭标签页
#[command]
pub fn close_tab(tab_id: String) -> TabResponse {
    match GLOBAL_TAB_MANAGER.lock() {
        Ok(mut manager) => {
            match manager.close_tab(&tab_id) {
                Some(tab) => TabResponse {
                    success: true,
                    tab: Some(tab),
                    message: None,
                },
                None => TabResponse {
                    success: false,
                    tab: None,
                    message: Some("标签页不存在".to_string()),
                }
            }
        }
        Err(e) => TabResponse {
            success: false,
            tab: None,
            message: Some(format!("无法获取标签页管理器: {}", e)),
        }
    }
}

/// 切换到指定标签页
#[command]
pub fn switch_tab(tab_id: String) -> TabResponse {
    match GLOBAL_TAB_MANAGER.lock() {
        Ok(mut manager) => {
            match manager.switch_to_tab(&tab_id) {
                Some(tab) => TabResponse {
                    success: true,
                    tab: Some(tab.clone()),
                    message: None,
                },
                None => TabResponse {
                    success: false,
                    tab: None,
                    message: Some("标签页不存在".to_string()),
                }
            }
        }
        Err(e) => TabResponse {
            success: false,
            tab: None,
            message: Some(format!("无法获取标签页管理器: {}", e)),
        }
    }
}

/// 获取所有标签页
#[command]
pub fn get_tabs() -> TabsResponse {
    match GLOBAL_TAB_MANAGER.lock() {
        Ok(manager) => {
            let tabs = manager.get_all_tabs()
                .into_iter()
                .cloned()
                .collect();
            let active_tab_id = manager.get_active_tab().map(|t| t.id.clone());
            TabsResponse {
                success: true,
                tabs,
                active_tab_id,
            }
        }
        Err(e) => TabsResponse {
            success: false,
            tabs: vec![],
            active_tab_id: None,
        }
    }
}

/// 更新标签页标题
#[command]
pub fn update_tab_title(tab_id: String, title: String) -> Result<(), String> {
    match GLOBAL_TAB_MANAGER.lock() {
        Ok(mut manager) => {
            manager.update_tab_title(&tab_id, title);
            Ok(())
        }
        Err(e) => Err(format!("无法获取标签页管理器: {}", e)),
    }
}

/// 更新标签页URL
#[command]
pub fn update_tab_url(tab_id: String, url: String) -> Result<(), String> {
    match GLOBAL_TAB_MANAGER.lock() {
        Ok(mut manager) => {
            manager.update_tab_url(&tab_id, url);
            Ok(())
        }
        Err(e) => Err(format!("无法获取标签页管理器: {}", e)),
    }
}

// ========== 导航命令 ==========

#[command]
pub fn navigate_back() -> Result<(), String> {
    // 前端通过WebView API控制导航
    Ok(())
}

#[command]
pub fn navigate_forward() -> Result<(), String> {
    // 前端通过WebView API控制导航
    Ok(())
}

#[command]
pub fn refresh_page() -> Result<(), String> {
    // 前端通过WebView API控制刷新
    Ok(())
}

#[command]
pub fn stop_loading() -> Result<(), String> {
    // 前端通过WebView API停止加载
    Ok(())
}

// ========== 书签命令 ==========

#[derive(Debug, Serialize)]
pub struct BookmarksResponse {
    pub success: bool,
    pub bookmarks: Vec<crate::storage::Bookmark>,
}

/// 添加书签
#[command]
pub fn add_bookmark(title: String, url: String, folder: Option<String>) -> Result<(), String> {
    if let Some(storage_guard) = get_storage() {
        if let Some(storage) = storage_guard.as_ref() {
            storage.add_bookmark(&title, &url, folder.as_deref())
                .map_err(|e| format!("添加书签失败: {}", e))?;
        }
    }
    Ok(())
}

/// 删除书签
#[command]
pub fn remove_bookmark(id: String) -> Result<bool, String> {
    if let Some(storage_guard) = get_storage() {
        if let Some(storage) = storage_guard.as_ref() {
            return storage.remove_bookmark(&id)
                .map_err(|e| format!("删除书签失败: {}", e));
        }
    }
    Ok(false)
}

/// 获取所有书签
#[command]
pub fn get_bookmarks() -> BookmarksResponse {
    if let Some(storage_guard) = get_storage() {
        if let Some(storage) = storage_guard.as_ref() {
            match storage.get_all_bookmarks() {
                Ok(bookmarks) => BookmarksResponse { success: true, bookmarks },
                Err(e) => {
                    log::error!("获取书签失败: {}", e);
                    BookmarksResponse { success: false, bookmarks: vec![] }
                }
            }
        } else {
            BookmarksResponse { success: false, bookmarks: vec![] }
        }
    } else {
        BookmarksResponse { success: false, bookmarks: vec![] }
    }
}

/// 搜索书签
#[command]
pub fn search_bookmarks(query: String) -> BookmarksResponse {
    if let Some(storage_guard) = get_storage() {
        if let Some(storage) = storage_guard.as_ref() {
            match storage.search_bookmarks(&query) {
                Ok(bookmarks) => BookmarksResponse { success: true, bookmarks },
                Err(e) => {
                    log::error!("搜索书签失败: {}", e);
                    BookmarksResponse { success: false, bookmarks: vec![] }
                }
            }
        } else {
            BookmarksResponse { success: false, bookmarks: vec![] }
        }
    } else {
        BookmarksResponse { success: false, bookmarks: vec![] }
    }
}

// ========== 历史记录命令 ==========

#[derive(Debug, Serialize)]
pub struct HistoryResponse {
    pub success: bool,
    pub history: Vec<crate::storage::HistoryItem>,
}

/// 添加历史记录
#[command]
pub fn add_history_item(title: String, url: String) -> Result<(), String> {
    if let Some(storage_guard) = get_storage() {
        if let Some(storage) = storage_guard.as_ref() {
            storage.add_history(&title, &url)
                .map_err(|e| format!("添加历史记录失败: {}", e))?;
        }
    }
    Ok(())
}

/// 获取历史记录
#[command]
pub fn get_history(limit: Option<usize>) -> HistoryResponse {
    let limit = limit.unwrap_or(100);
    if let Some(storage_guard) = get_storage() {
        if let Some(storage) = storage_guard.as_ref() {
            match storage.get_history(limit) {
                Ok(history) => HistoryResponse { success: true, history },
                Err(e) => {
                    log::error!("获取历史记录失败: {}", e);
                    HistoryResponse { success: false, history: vec![] }
                }
            }
        } else {
            HistoryResponse { success: false, history: vec![] }
        }
    } else {
        HistoryResponse { success: false, history: vec![] }
    }
}

/// 搜索历史记录
#[command]
pub fn search_history(query: String, limit: Option<usize>) -> HistoryResponse {
    let limit = limit.unwrap_or(50);
    if let Some(storage_guard) = get_storage() {
        if let Some(storage) = storage_guard.as_ref() {
            match storage.search_history(&query, limit) {
                Ok(history) => HistoryResponse { success: true, history },
                Err(e) => {
                    log::error!("搜索历史记录失败: {}", e);
                    HistoryResponse { success: false, history: vec![] }
                }
            }
        } else {
            HistoryResponse { success: false, history: vec![] }
        }
    } else {
        HistoryResponse { success: false, history: vec![] }
    }
}

/// 清除历史记录
#[command]
pub fn clear_history() -> Result<(), String> {
    if let Some(storage_guard) = get_storage() {
        if let Some(storage) = storage_guard.as_ref() {
            storage.clear_history()
                .map_err(|e| format!("清除历史记录失败: {}", e))?;
        }
    }
    Ok(())
}

// ========== 配置命令 ==========

#[derive(Debug, Serialize, Deserialize)]
pub struct ConfigResponse {
    pub success: bool,
    pub config: Option<crate::config::BrowserConfig>,
}

/// 获取配置
#[command]
pub fn get_config() -> ConfigResponse {
    match GLOBAL_CONFIG.read() {
        Ok(config) => ConfigResponse {
            success: true,
            config: Some(config.clone()),
        },
        Err(_) => ConfigResponse {
            success: false,
            config: None,
        }
    }
}

/// 设置配置
#[command]
pub fn set_config(new_config: crate::config::BrowserConfig) -> Result<(), String> {
    match GLOBAL_CONFIG.write() {
        Ok(mut config) => {
            *config = new_config;
            Ok(())
        }
        Err(e) => Err(format!("无法写入配置: {}", e)),
    }
}

/// 获取默认搜索引擎
#[command]
pub fn get_default_search_engine() -> Option<crate::config::SearchEngine> {
    match GLOBAL_CONFIG.read() {
        Ok(config) => config.get_default_search_engine().cloned(),
        Err(_) => None,
    }
}

/// 设置默认搜索引擎
#[command]
pub fn set_default_search_engine(name: String) -> Result<(), String> {
    match GLOBAL_CONFIG.write() {
        Ok(mut config) => {
            config.set_default_search_engine(name);
            Ok(())
        }
        Err(e) => Err(format!("无法更新搜索引擎设置: {}", e)),
    }
}

// ========== 窗口控制命令 ==========

#[command]
pub fn minimize_window(window: tauri::Window) -> Result<(), String> {
    window.minimize().map_err(|e| e.to_string())
}

#[command]
pub fn maximize_window(window: tauri::Window) -> Result<(), String> {
    if window.is_maximized().map_err(|e| e.to_string())? {
        window.unmaximize().map_err(|e| e.to_string())
    } else {
        window.maximize().map_err(|e| e.to_string())
    }
}

#[command]
pub fn close_window(window: tauri::Window) -> Result<(), String> {
    window.close().map_err(|e| e.to_string())
}
