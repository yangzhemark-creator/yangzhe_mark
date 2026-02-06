//! 独立浏览器 - 核心库
//!
//! 本模块包含浏览器的核心功能实现：
//! - 标签页管理
//! - 配置管理
//! - 数据持久化
//! - 网络请求处理
//! - 前后端通信命令

pub mod tab_manager;
pub mod config;
pub mod storage;
pub mod commands;

use tauri::Manager;
use std::sync::Mutex;
use once_cell::sync::Lazy;

/// 全局状态管理
pub static APP_STATE: Lazy<Mutex<AppState>> = Lazy::new(|| {
    Mutex::new(AppState::new())
});

/// 应用程序状态结构
pub struct AppState {
    pub initialized: bool,
    pub config_path: Option<std::path::PathBuf>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            initialized: false,
            config_path: None,
        }
    }
}

/// 应用程序入口函数
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // 初始化应用程序
            let app_handle = app.handle();
            
            // 初始化存储
            tauri::async_runtime::block_on(async {
                if let Err(e) = storage::init_storage().await {
                    log::error!("存储初始化失败: {}", e);
                }
            });
            
            // 加载配置
            if let Ok(mut state) = APP_STATE.lock() {
                state.config_path = Some(app.path_resolver().app_config_dir().unwrap_or_default());
                state.initialized = true;
            }
            
            log::info!("独立浏览器初始化完成");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // 标签页相关命令
            commands::create_tab,
            commands::close_tab,
            commands::switch_tab,
            commands::get_tabs,
            commands::update_tab_title,
            commands::update_tab_url,
            
            // 导航相关命令
            commands::navigate_back,
            commands::navigate_forward,
            commands::refresh_page,
            commands::stop_loading,
            
            // 书签相关命令
            commands::add_bookmark,
            commands::remove_bookmark,
            commands::get_bookmarks,
            commands::search_bookmarks,
            
            // 历史记录相关命令
            commands::add_history_item,
            commands::get_history,
            commands::clear_history,
            commands::search_history,
            
            // 配置相关命令
            commands::get_config,
            commands::set_config,
            commands::get_default_search_engine,
            commands::set_default_search_engine,
            
            // 窗口控制命令
            commands::minimize_window,
            commands::maximize_window,
            commands::close_window,
        ])
        .run(tauri::generate_context!())
        .expect("运行应用程序时发生错误");
}
