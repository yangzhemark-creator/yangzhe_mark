# 独立浏览器 - 软件架构文档

## 1. 概述

### 1.1 项目简介
>.git docs index.html package.json src src-tauri tsconfig.json tsconfig.node.json vite.config.ts  **Rust + Tauri** 架构的现代化跨平台浏览器应用程序。它结合了 Rust 的高性能和安全性，以及 Web 技术的灵活性和开发效率。

### 1.2 设计目标
- **高性能**: 利用 Rust 的零成本抽象和内存安全特性
- **跨平台**: 支持 Windows、macOS 和 Linux
- **现代UI**: 使用 React 构建响应式和美观的用户界面
- **可扩展**: 模块化的架构设计，便于功能扩展
- **安全可靠**: 内置安全机制，保护用户隐私

## 2. 系统架构

### 2.1 整体架构图

```

                        用户界面层 (Frontend)                     │
  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────────────┐   │
  │ TabBar   │ │AddressBar│ │Bookmarks │ │   Settings       │   │
  │ 标签栏    │ │ 地址栏   │ │ 书签管理 │ │   设置页面        │   │
  └──────────┘ └──────────┘ └──────────┘ └──────────────────┘   │
                         React + TypeScript                       │

                        桥接层 (Bridge)                          │
                    Tauri API + WebView2/WebKit                   │

                        后端核心 (Backend)                        │
  ┌──────────────┐ ┌──────────────┐ ┌──────────────────────┐    │
  │ tab_manager  │ │   storage    │ │       config         │    │
  │ 标签页管理    │ │  数据存储     │ │      配置管理         │    │
  └──────────────┘ └──────────────┘ └──────────────────────┘    │
  ┌──────────────┐ ┌──────────────┐ ┌──────────────────────┐    │
  │   commands   │ │   network    │ │      security        │    │
  │  命令接口    │ │   网络处理    │ │      安全模块         │    │
  └──────────────┘ └──────────────┘ └──────────────────────┘    │
                          Rust + SQLite                           │

                      渲染引擎 (Rendering)                        │
              WebView2 (Windows) / WebKit (macOS/Linux)          │

```

### 2.2 技术栈

| 层级 | 技术 | 版本 | 用途 |
|------|------|------|------|
| 前端框架 | React | ^18.2.0 | UI 构建 |
| 状态管理 | Zustand | ^4.4.0 | 全局状态 |
| 构建工具 | Vite | ^5.0.0 | 开发服务器和构建 |
| 应用框架 | Tauri | ^1.5.0 | 跨平台应用框架 |
| 后端语言 | Rust | ^1.70 | 后端逻辑 |
| 数据库 | SQLite | - | 数据持久化 |
| 渲染引擎 | WebView2/WebKit | - | 网页渲染 |

## 3. 模块设计

### 3.1 前端模块

#### 3.1.1 组件结构
```
src/
 App.tsx                 # 主应用组件
 components/
   ├── TabBar.tsx         # 标签栏组件
   ├── AddressBar.tsx     # 地址栏组件
   ├── Bookmarks.tsx      # 书签管理器
   └── Settings.tsx       # 设置页面
 stores/
   └── browserStore.ts    # 浏览器状态管理
 styles/
    └── main.css           # 全局样式
```

#### 3.1.2 状态管理
 Zustand 进行状态管理，主要状态包括：
- `tabs`: 标签页列表
- `activeTabId`: 当前活动标签页ID
- `bookmarks`: 书签列表
- `history`: 历史记录

### 3.2 后端模块

#### 3.2.1 标签页管理 (tab_manager.rs)
```rust
pub struct TabManager {
    tabs: HashMap<String, Tab>,
    tab_order: Vec<String>,
    active_tab_id: Option<String>,
}
```

**核心功能**:
- 创建/关闭标签页
- 标签页切换
- 标签页排序
- 状态管理

#### 3.2.2 数据存储 (storage.rs)
 SQLite 进行数据持久化：

```sql
-- 书签表
CREATE TABLE bookmarks (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    url TEXT NOT NULL UNIQUE,
    favicon TEXT,
    folder TEXT,
    created_at TEXT NOT NULL,
    modified_at TEXT NOT NULL
);

-- 历史记录表
CREATE TABLE history (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    url TEXT NOT NULL,
    favicon TEXT,
    visit_count INTEGER DEFAULT 1,
    last_visit TEXT NOT NULL
);
```

#### 3.2.3 配置管理 (config.rs)
```rust
pub struct BrowserConfig {
    pub homepage: String,
    pub default_search_engine: String,
    pub search_engines: Vec<SearchEngine>,
    pub restore_session: bool,
    pub dark_mode: bool,
    // ...
}
```

#### 3.2.4 命令接口 (commands.rs)
Tauri 命令定义，提供前后端通信接口：
- 标签页操作命令
- 导航控制命令
- 书签管理命令
- 历史记录命令
- 配置管理命令

## 4. 数据流

### 4.1 标签页操作流程
```
 → 前端Store → Tauri Command → Rust后端 → 状态更新 → UI刷新
```

### 4.2 页面加载流程
```
1. 用户输入URL
2. 地址栏验证URL格式
3. 更新标签页URL状态
4. iframe加载网页
5. 监听加载事件
6. 更新加载进度
7. 完成加载，更新标题和图标
```

## 5. 安全设计

### 5.1 内容安全策略 (CSP)
```
default-src 'self';
connect-src 'self' https:;
img-src 'self' https: data:;
script-src 'self';
style-src 'self' 'unsafe-inline';
```

### 5.2 沙箱策略
- iframe 使用 `sandbox` 属性限制权限
- 跨域请求需要显式允许
- 本地文件访问受限

### 5.3 数据安全
- 敏感数据存储在应用配置目录
- 使用参数化查询防止 SQL 注入
- 输入验证和清理

## 6. 性能优化

### 6.1 前端优化
- 组件懒加载
- 虚拟滚动（大量书签/历史记录时）
- CSS 动画使用 GPU 加速

### 6.2 后端优化
- SQLite 连接池
- 索引优化查询性能
- 异步 I/O 操作

### 6.3 内存管理
- 标签页休眠机制（未激活标签页释放资源）
- 历史记录定期清理
- 图片懒加载

## 7. 扩展性设计

### 7.1 插件系统架构
```
#
 → 插件管理器 → 沙箱执行环境 → API桥接 → 核心功能
```

### 7.2 主题系统
- CSS 变量定义主题
- 动态主题切换
- 支持自定义主题

## 8. 部署架构

### 8.1 构建流程
```
1. npm run build      # 构建前端
2. cargo build        # 构建 Rust 后端
3. tauri build        # 打包应用
```

### 8.2 分发方式
- Windows: .msi 安装包
- macOS: .dmg 安装包
- Linux: .deb/.rpm 包

## 9. 开发规范

### 9.1 代码规范
- Rust: 遵循官方编码规范
- TypeScript: 严格类型检查
- CSS: BEM 命名规范

### 9.2 文档规范
- 公共 API 必须有文档注释
- 复杂逻辑需要详细注释
- README 保持更新

## 10. 未来规划

### 10.1 短期目标
- [ ] 扩展插件系统
- [ ] 密码管理器集成
- [ ] 开发者工具
- [ ] 多语言支持

### 10.2 长期目标
- [ ] 自研渲染引擎
- [ ] AI 助手集成
- [ ] 云同步功能
- [ ] 移动端适配
