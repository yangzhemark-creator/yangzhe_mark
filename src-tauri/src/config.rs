//! 配置管理模块
//!
//! 负责浏览器配置的读取、保存和管理

use serde::{Serialize, Deserialize};
use std::path::PathBuf;
use anyhow::Result;

/// 搜索引擎配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchEngine {
    pub name: String,
    pub url_template: String,
    pub icon: Option<String>,
}

impl SearchEngine {
    pub fn new(name: impl Into<String>, url_template: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            url_template: url_template.into(),
            icon: None,
        }
    }

    /// 构建搜索URL
    pub fn build_search_url(&self, query: &str) -> String {
        self.url_template.replace("{query}", &urlencoding::encode(query))
    }
}

/// 浏览器配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserConfig {
    /// 版本号
    pub version: String,
    /// 主页URL
    pub homepage: String,
    /// 默认搜索引擎
    pub default_search_engine: String,
    /// 可用搜索引擎列表
    pub search_engines: Vec<SearchEngine>,
    /// 启动时恢复上次会话
    pub restore_session: bool,
    /// 启用暗黑模式
    pub dark_mode: bool,
    /// 显示书签栏
    pub show_bookmarks_bar: bool,
    /// 下载路径
    pub download_path: Option<PathBuf>,
    /// 默认缩放比例
    pub default_zoom: f64,
    /// 字体大小
    pub font_size: u8,
    /// 启用JavaScript
    pub enable_javascript: bool,
    /// 启用图片
    pub enable_images: bool,
    /// 阻止弹窗
    pub block_popups: bool,
    /// 发送不跟踪请求
    pub do_not_track: bool,
    /// 清除浏览数据时保留的项目
    pub clear_data_exceptions: Vec<String>,
}

impl Default for BrowserConfig {
    fn default() -> Self {
        Self {
            version: "1.0.0".to_string(),
            homepage: "https://www.bing.com".to_string(),
            default_search_engine: "bing".to_string(),
            search_engines: vec![
                SearchEngine::new("bing", "https://www.bing.com/search?q={query}"),
                SearchEngine::new("google", "https://www.google.com/search?q={query}"),
                SearchEngine::new("duckduckgo", "https://duckduckgo.com/?q={query}"),
                SearchEngine::new("baidu", "https://www.baidu.com/s?wd={query}"),
            ],
            restore_session: true,
            dark_mode: false,
            show_bookmarks_bar: true,
            download_path: None,
            default_zoom: 1.0,
            font_size: 16,
            enable_javascript: true,
            enable_images: true,
            block_popups: true,
            do_not_track: false,
            clear_data_exceptions: vec![],
        }
    }
}

impl BrowserConfig {
    /// 加载配置
    pub async fn load(config_path: &PathBuf) -> Result<Self> {
        let file_path = config_path.join("config.json");
        
        if file_path.exists() {
            let content = tokio::fs::read_to_string(&file_path).await?;
            let config: BrowserConfig = serde_json::from_str(&content)?;
            Ok(config)
        } else {
            // 创建默认配置
            let config = BrowserConfig::default();
            config.save(config_path).await?;
            Ok(config)
        }
    }

    /// 保存配置
    pub async fn save(&self, config_path: &PathBuf) -> Result<()> {
        tokio::fs::create_dir_all(config_path).await?;
        let file_path = config_path.join("config.json");
        let content = serde_json::to_string_pretty(self)?;
        tokio::fs::write(&file_path, content).await?;
        Ok(())
    }

    /// 获取默认搜索引擎
    pub fn get_default_search_engine(&self) -> Option<&SearchEngine> {
        self.search_engines.iter()
            .find(|e| e.name == self.default_search_engine)
    }

    /// 设置默认搜索引擎
    pub fn set_default_search_engine(&mut self, name: impl Into<String>) {
        self.default_search_engine = name.into();
    }

    /// 添加搜索引擎
    pub fn add_search_engine(&mut self, engine: SearchEngine) {
        // 如果已存在同名搜索引擎，先移除
        self.search_engines.retain(|e| e.name != engine.name);
        self.search_engines.push(engine);
    }

    /// 移除搜索引擎
    pub fn remove_search_engine(&mut self, name: &str) -> bool {
        let len = self.search_engines.len();
        self.search_engines.retain(|e| e.name != name);
        self.search_engines.len() < len
    }
}

use once_cell::sync::Lazy;
use std::sync::RwLock;

/// 全局配置实例
pub static GLOBAL_CONFIG: Lazy<RwLock<BrowserConfig>> = 
    Lazy::new(|| RwLock::new(BrowserConfig::default()));
