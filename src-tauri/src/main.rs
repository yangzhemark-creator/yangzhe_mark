//! 独立浏览器 - 主入口文件
//! 
//! 这是一个基于 Tauri 构建的现代化浏览器应用程序
//! 使用 Rust 作为后端，React 作为前端

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use independent_browser::run;

fn main() {
    // 初始化日志
    env_logger::init();
    
    // 运行应用程序
    run();
}
