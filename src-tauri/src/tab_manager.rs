//! 标签页管理模块
//!
//! 提供标签页的创建、关闭、切换、状态管理等功能

use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use uuid::Uuid;
use chrono::{DateTime, Utc};

/// 标签页结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tab {
    /// 唯一标识符
    pub id: String,
    /// 标签页标题
    pub title: String,
    /// 当前URL
    pub url: String,
    /// 收藏图标URL
    pub favicon: Option<String>,
    /// 是否处于活动状态
    pub is_active: bool,
    /// 是否正在加载
    pub is_loading: bool,
    /// 是否可以后退
    pub can_go_back: bool,
    /// 是否可以前进
    pub can_go_forward: bool,
    /// 创建时间
    pub created_at: DateTime<Utc>,
    /// 最后访问时间
    pub last_accessed: DateTime<Utc>,
    /// 加载进度 (0-100)
    pub load_progress: u8,
    /// 标签页索引位置
    pub index: usize,
}

impl Tab {
    /// 创建新标签页
    pub fn new(url: impl Into<String>, index: usize) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            title: String::from("新标签页"),
            url: url.into(),
            favicon: None,
            is_active: false,
            is_loading: false,
            can_go_back: false,
            can_go_forward: false,
            created_at: now,
            last_accessed: now,
            load_progress: 0,
            index,
        }
    }

    /// 更新标题
    pub fn set_title(&mut self, title: impl Into<String>) {
        self.title = title.into();
    }

    /// 更新URL
    pub fn set_url(&mut self, url: impl Into<String>) {
        self.url = url.into();
        self.last_accessed = Utc::now();
    }

    /// 设置活动状态
    pub fn set_active(&mut self, active: bool) {
        self.is_active = active;
        if active {
            self.last_accessed = Utc::now();
        }
    }

    /// 设置加载状态
    pub fn set_loading(&mut self, loading: bool) {
        self.is_loading = loading;
        if !loading {
            self.load_progress = 100;
        }
    }

    /// 更新加载进度
    pub fn set_progress(&mut self, progress: u8) {
        self.load_progress = progress.min(100);
    }
}

/// 标签页管理器
pub struct TabManager {
    /// 所有标签页的存储
    tabs: HashMap<String, Tab>,
    /// 标签页顺序列表
    tab_order: Vec<String>,
    /// 当前活动标签页ID
    active_tab_id: Option<String>,
    /// 下一个标签页索引
    next_index: usize,
}

impl TabManager {
    /// 创建新的标签页管理器
    pub fn new() -> Self {
        Self {
            tabs: HashMap::new(),
            tab_order: Vec::new(),
            active_tab_id: None,
            next_index: 0,
        }
    }

    /// 创建新标签页
    pub fn create_tab(&mut self, url: impl Into<String>, activate: bool) -> Tab {
        let mut tab = Tab::new(url, self.next_index);
        self.next_index += 1;
        
        if activate || self.tabs.is_empty() {
            // 取消当前活动标签页
            if let Some(ref active_id) = self.active_tab_id {
                if let Some(active_tab) = self.tabs.get_mut(active_id) {
                    active_tab.set_active(false);
                }
            }
            tab.set_active(true);
            self.active_tab_id = Some(tab.id.clone());
        }
        
        let tab_id = tab.id.clone();
        self.tabs.insert(tab_id.clone(), tab.clone());
        self.tab_order.push(tab_id);
        
        tab
    }

    /// 关闭标签页
    pub fn close_tab(&mut self, tab_id: &str) -> Option<Tab> {
        if let Some(tab) = self.tabs.remove(tab_id) {
            // 从顺序列表中移除
            if let Some(pos) = self.tab_order.iter().position(|id| id == tab_id) {
                self.tab_order.remove(pos);
            }
            
            // 如果关闭的是活动标签页，切换到相邻标签页
            if tab.is_active && !self.tab_order.is_empty() {
                let new_active_pos = pos.min(self.tab_order.len() - 1);
                let new_active_id = self.tab_order.get(new_active_pos).cloned();
                if let Some(ref id) = new_active_id {
                    if let Some(new_tab) = self.tabs.get_mut(id) {
                        new_tab.set_active(true);
                    }
                }
                self.active_tab_id = new_active_id;
            }
            
            // 重新计算索引
            self.recalculate_indices();
            
            Some(tab)
        } else {
            None
        }
    }

    /// 切换到指定标签页
    pub fn switch_to_tab(&mut self, tab_id: &str) -> Option<&Tab> {
        // 取消当前活动标签页
        if let Some(ref active_id) = self.active_tab_id {
            if let Some(active_tab) = self.tabs.get_mut(active_id) {
                active_tab.set_active(false);
            }
        }
        
        // 激活新标签页
        if let Some(tab) = self.tabs.get_mut(tab_id) {
            tab.set_active(true);
            self.active_tab_id = Some(tab_id.to_string());
            Some(tab)
        } else {
            None
        }
    }

    /// 获取所有标签页
    pub fn get_all_tabs(&self) -> Vec<&Tab> {
        self.tab_order
            .iter()
            .filter_map(|id| self.tabs.get(id))
            .collect()
    }

    /// 获取当前活动标签页
    pub fn get_active_tab(&self) -> Option<&Tab> {
        self.active_tab_id.as_ref()
            .and_then(|id| self.tabs.get(id))
    }

    /// 获取当前活动标签页（可变引用）
    pub fn get_active_tab_mut(&mut self) -> Option<&mut Tab> {
        self.active_tab_id.as_ref()
            .and_then(|id| self.tabs.get_mut(id))
    }

    /// 更新标签页标题
    pub fn update_tab_title(&mut self, tab_id: &str, title: impl Into<String>) -> bool {
        if let Some(tab) = self.tabs.get_mut(tab_id) {
            tab.set_title(title);
            true
        } else {
            false
        }
    }

    /// 更新标签页URL
    pub fn update_tab_url(&mut self, tab_id: &str, url: impl Into<String>) -> bool {
        if let Some(tab) = self.tabs.get_mut(tab_id) {
            tab.set_url(url);
            true
        } else {
            false
        }
    }

    /// 更新标签页加载状态
    pub fn update_tab_loading(&mut self, tab_id: &str, loading: bool) -> bool {
        if let Some(tab) = self.tabs.get_mut(tab_id) {
            tab.set_loading(loading);
            true
        } else {
            false
        }
    }

    /// 更新标签页进度
    pub fn update_tab_progress(&mut self, tab_id: &str, progress: u8) -> bool {
        if let Some(tab) = self.tabs.get_mut(tab_id) {
            tab.set_progress(progress);
            true
        } else {
            false
        }
    }

    /// 移动标签页
    pub fn move_tab(&mut self, tab_id: &str, new_index: usize) -> bool {
        if let Some(current_pos) = self.tab_order.iter().position(|id| id == tab_id) {
            let tab_id = self.tab_order.remove(current_pos);
            let new_index = new_index.min(self.tab_order.len());
            self.tab_order.insert(new_index, tab_id);
            self.recalculate_indices();
            true
        } else {
            false
        }
    }

    /// 获取标签页数量
    pub fn tab_count(&self) -> usize {
        self.tabs.len()
    }

    /// 重新计算所有标签页的索引
    fn recalculate_indices(&mut self) {
        for (idx, tab_id) in self.tab_order.iter().enumerate() {
            if let Some(tab) = self.tabs.get_mut(tab_id) {
                tab.index = idx;
            }
        }
    }
}

impl Default for TabManager {
    fn default() -> Self {
        Self::new()
    }
}

/// 全局标签页管理器实例
use once_cell::sync::Lazy;
pub static GLOBAL_TAB_MANAGER: Lazy<Arc<Mutex<TabManager>>> = 
    Lazy::new(|| Arc::new(Mutex::new(TabManager::new())));
