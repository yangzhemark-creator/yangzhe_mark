//! 数据存储模块
//!
//! 使用 SQLite 存储书签、历史记录等数据

use rusqlite::{Connection, Result as SqliteResult, params};
use serde::{Serialize, Deserialize};
use std::path::PathBuf;
use chrono::{DateTime, Utc};
use uuid::Uuid;

/// 书签结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: String,
    pub title: String,
    pub url: String,
    pub favicon: Option<String>,
    pub folder: Option<String>,
    pub created_at: DateTime<Utc>,
    pub modified_at: DateTime<Utc>,
}

/// 历史记录项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryItem {
    pub id: String,
    pub title: String,
    pub url: String,
    pub favicon: Option<String>,
    pub visit_count: u32,
    pub last_visit: DateTime<Utc>,
}

/// 数据库管理器
pub struct StorageManager {
    conn: Connection,
}

impl StorageManager {
    /// 创建新的存储管理器
    pub fn new(db_path: &PathBuf) -> SqliteResult<Self> {
        let conn = Connection::open(db_path)?;
        let manager = Self { conn };
        manager.init_tables()?;
        Ok(manager)
    }

    /// 初始化数据库表
    fn init_tables(&self) -> SqliteResult<()> {
        // 书签表
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS bookmarks (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                url TEXT NOT NULL UNIQUE,
                favicon TEXT,
                folder TEXT,
                created_at TEXT NOT NULL,
                modified_at TEXT NOT NULL
            )",
            [],
        )?;

        // 历史记录表
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS history (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                url TEXT NOT NULL,
                favicon TEXT,
                visit_count INTEGER DEFAULT 1,
                last_visit TEXT NOT NULL
            )",
            [],
        )?;

        // 创建索引
        self.conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_bookmarks_folder ON bookmarks(folder)",
            [],
        )?;
        self.conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_history_url ON history(url)",
            [],
        )?;
        self.conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_history_last_visit ON history(last_visit)",
            [],
        )?;

        Ok(())
    }

    // ========== 书签操作 ==========

    /// 添加书签
    pub fn add_bookmark(&self, title: &str, url: &str, folder: Option<&str>) -> SqliteResult<Bookmark> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        
        self.conn.execute(
            "INSERT INTO bookmarks (id, title, url, folder, created_at, modified_at) 
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(url) DO UPDATE SET 
             title = excluded.title, folder = excluded.folder, modified_at = excluded.modified_at",
            params![&id, title, url, folder, &now, &now],
        )?;

        Ok(Bookmark {
            id,
            title: title.to_string(),
            url: url.to_string(),
            favicon: None,
            folder: folder.map(|s| s.to_string()),
            created_at: Utc::now(),
            modified_at: Utc::now(),
        })
    }

    /// 删除书签
    pub fn remove_bookmark(&self, id: &str) -> SqliteResult<bool> {
        let affected = self.conn.execute(
            "DELETE FROM bookmarks WHERE id = ?1",
            params![id],
        )?;
        Ok(affected > 0)
    }

    /// 获取所有书签
    pub fn get_all_bookmarks(&self) -> SqliteResult<Vec<Bookmark>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, url, favicon, folder, created_at, modified_at 
             FROM bookmarks ORDER BY modified_at DESC"
        )?;
        
        let bookmarks = stmt.query_map([], |row| {
            Ok(Bookmark {
                id: row.get(0)?,
                title: row.get(1)?,
                url: row.get(2)?,
                favicon: row.get(3)?,
                folder: row.get(4)?,
                created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(5)?)
                    .map_err(|_| rusqlite::Error::InvalidColumnType(5, "datetime".to_string()))?
                    .with_timezone(&Utc),
                modified_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(6)?)
                    .map_err(|_| rusqlite::Error::InvalidColumnType(6, "datetime".to_string()))?
                    .with_timezone(&Utc),
            })
        })?.collect::<SqliteResult<Vec<_>>>()?;
        
        Ok(bookmarks)
    }

    /// 搜索书签
    pub fn search_bookmarks(&self, query: &str) -> SqliteResult<Vec<Bookmark>> {
        let search_pattern = format!("%{}%", query);
        let mut stmt = self.conn.prepare(
            "SELECT id, title, url, favicon, folder, created_at, modified_at 
             FROM bookmarks 
             WHERE title LIKE ?1 OR url LIKE ?1
             ORDER BY modified_at DESC"
        )?;
        
        let bookmarks = stmt.query_map(params![&search_pattern], |row| {
            Ok(Bookmark {
                id: row.get(0)?,
                title: row.get(1)?,
                url: row.get(2)?,
                favicon: row.get(3)?,
                folder: row.get(4)?,
                created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(5)?)
                    .map_err(|_| rusqlite::Error::InvalidColumnType(5, "datetime".to_string()))?
                    .with_timezone(&Utc),
                modified_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(6)?)
                    .map_err(|_| rusqlite::Error::InvalidColumnType(6, "datetime".to_string()))?
                    .with_timezone(&Utc),
            })
        })?.collect::<SqliteResult<Vec<_>>>()?;
        
        Ok(bookmarks)
    }

    // ========== 历史记录操作 ==========

    /// 添加历史记录
    pub fn add_history(&self, title: &str, url: &str) -> SqliteResult<()> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        
        self.conn.execute(
            "INSERT INTO history (id, title, url, last_visit) 
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(url) DO UPDATE SET 
             visit_count = visit_count + 1, last_visit = excluded.last_visit, title = excluded.title",
            params![&id, title, url, &now],
        )?;
        
        Ok(())
    }

    /// 获取历史记录
    pub fn get_history(&self, limit: usize) -> SqliteResult<Vec<HistoryItem>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, url, favicon, visit_count, last_visit 
             FROM history ORDER BY last_visit DESC LIMIT ?1"
        )?;
        
        let history = stmt.query_map(params![limit as i64], |row| {
            Ok(HistoryItem {
                id: row.get(0)?,
                title: row.get(1)?,
                url: row.get(2)?,
                favicon: row.get(3)?,
                visit_count: row.get(4)?,
                last_visit: DateTime::parse_from_rfc3339(&row.get::<_, String>(5)?)
                    .map_err(|_| rusqlite::Error::InvalidColumnType(5, "datetime".to_string()))?
                    .with_timezone(&Utc),
            })
        })?.collect::<SqliteResult<Vec<_>>>()?;
        
        Ok(history)
    }

    /// 搜索历史记录
    pub fn search_history(&self, query: &str, limit: usize) -> SqliteResult<Vec<HistoryItem>> {
        let search_pattern = format!("%{}%", query);
        let mut stmt = self.conn.prepare(
            "SELECT id, title, url, favicon, visit_count, last_visit 
             FROM history 
             WHERE title LIKE ?1 OR url LIKE ?1
             ORDER BY last_visit DESC LIMIT ?2"
        )?;
        
        let history = stmt.query_map(params![&search_pattern, limit as i64], |row| {
            Ok(HistoryItem {
                id: row.get(0)?,
                title: row.get(1)?,
                url: row.get(2)?,
                favicon: row.get(3)?,
                visit_count: row.get(4)?,
                last_visit: DateTime::parse_from_rfc3339(&row.get::<_, String>(5)?)
                    .map_err(|_| rusqlite::Error::InvalidColumnType(5, "datetime".to_string()))?
                    .with_timezone(&Utc),
            })
        })?.collect::<SqliteResult<Vec<_>>>()?;
        
        Ok(history)
    }

    /// 清除历史记录
    pub fn clear_history(&self) -> SqliteResult<()> {
        self.conn.execute("DELETE FROM history", [])?;
        Ok(())
    }

    /// 清除指定时间之前的历史记录
    pub fn clear_history_before(&self, before: DateTime<Utc>) -> SqliteResult<()> {
        self.conn.execute(
            "DELETE FROM history WHERE last_visit < ?1",
            params![before.to_rfc3339()],
        )?;
        Ok(())
    }
}

use once_cell::sync::Lazy;
use std::sync::Mutex;

/// 全局存储管理器
pub static GLOBAL_STORAGE: Lazy<Mutex<Option<StorageManager>>> = Lazy::new(|| Mutex::new(None));

/// 初始化存储
pub async fn init_storage() -> anyhow::Result<()> {
    let app_dir = dirs::config_dir()
        .ok_or_else(|| anyhow::anyhow!("无法获取配置目录"))?
        .join("independent-browser");
    
    tokio::fs::create_dir_all(&app_dir).await?;
    
    let db_path = app_dir.join("browser.db");
    let storage = StorageManager::new(&db_path)?;
    
    if let Ok(mut global) = GLOBAL_STORAGE.lock() {
        *global = Some(storage);
    }
    
    Ok(())
}

/// 获取存储管理器
pub fn get_storage() -> Option<std::sync::MutexGuard<'static, Option<StorageManager>>> {
    GLOBAL_STORAGE.lock().ok()
}
