# 🌐 独立浏览器 (Independent Browser)

.git docs index.html package.json src src-tauri tsconfig.json tsconfig.node.json vite.config.ts  **Rust + Tauri** 构建的现代化跨平台浏览器，追求高性能、安全可靠和优秀的用户体验。

![Version](https://img.shields.io/badge/version-1.0.0-blue)
![License](https://img.shields.io/badge/license-MIT-green)
![Rust](https://img.shields.io/badge/rust-1.70%2B-orange)
![Tauri](https://img.shields.io/badge/tauri-1.5%2B-purple)

## ✨ 特性

- 🚀 **高性能** - Rust 后端提供极致性能
- 🛡️ **安全可靠** - 内存安全和数据加密
- 💻 **跨平台** - 支持 Windows、macOS、Linux
- 🎨 **现代化UI** - 简洁美观的界面设计
- 🔖 **书签管理** - 完整的书签系统
- 📜 **历史记录** - 智能历史记录管理
- 🔍 **多搜索引擎** - 支持多种搜索引擎切换
- 🌙 **深色模式** - 自动适配系统主题
- ⌨️ **快捷键支持** - 高效的键盘操作

## 🚀 快速开始

### 环境要求

- **Node.js** >= 18.0.0
- **Rust** >= 1.70.0
- **npm** 或 **yarn**

### 安装依赖

```bash
# 克隆项目
git clone <repository-url>
cd independent-browser

# 安装前端依赖
npm install

# 安装 Rust 依赖（会自动执行）
cargo fetch
```

### 开发运行

```bash
# 启动开发服务器
npm run tauri:dev
```

### 构建应用

```bash
# 构建生产版本
npm run tauri:build
```

#cd /home/engine/project/yangzhe_mark && mkdir -p src-tauri/src src/components src/stores src/styles docs
 `src-tauri/target/release/bundle/` 目录。

## 📁 项目结构

```
independent-browser/
 docs/                   # 文档
   └── ARCHITECTURE.md    # 架构设计文档
 src/                    # 前端源代码
   ├── components/        # React 组件
   │   ├── TabBar.tsx    # 标签栏
   │   ├── AddressBar.tsx # 地址栏
   │   └── ...
   ├── stores/            # 状态管理
   │   └── browserStore.ts
   ├── styles/            # 样式文件
   │   └── main.css
   ├── App.tsx           # 主应用组件
   └── main.tsx          # 入口文件
 src-tauri/             # Rust 后端
   ├── src/              # Rust 源代码
   │   ├── main.rs       # 入口
   │   ├── lib.rs        # 库入口
   │   ├── tab_manager.rs # 标签页管理
   │   ├── storage.rs    # 数据存储
   │   ├── config.rs     # 配置管理
   │   └── commands.rs   # 命令接口
   ├── Cargo.toml        # Rust 配置
   └── tauri.conf.json   # Tauri 配置
 package.json          # Node.js 配置
 tsconfig.json         # TypeScript 配置
 vite.config.ts        # Vite 配置
 README.md            # 项目说明
```

## 🛠️ 技术栈

### 前端
- **React** 18 - UI 框架
- **TypeScript** - 类型安全
- **Zustand** - 状态管理
- **Vite** - 构建工具
- **Lucide React** - 图标库

### 后端
- **Rust** - 系统编程语言
- **Tauri** - 跨平台应用框架
- **SQLite** - 嵌入式数据库
- **Tokio** - 异步运行时

### 渲染
- **WebView2** (Windows)
- **WebKit** (macOS/Linux)

## 📖 使用说明

### 基本操作

| 操作 | 快捷键 |
|------|--------|
| 新建标签页 | `Ctrl/Cmd + T` |
| 关闭标签页 | `Ctrl/Cmd + W` |
| 切换标签页 | `Ctrl/Cmd + Tab` |
| 刷新页面 | `F5` 或 `Ctrl/Cmd + R` |
| 地址栏聚焦 | `Ctrl/Cmd + L` |
| 查找页面 | `Ctrl/Cmd + F` |

### 功能说明

#### 🏷️ 标签页管理
- 支持多标签页浏览
- 标签页拖拽排序
- 右键菜单操作
- 恢复关闭的标签页

#### 🔖 书签管理
- 添加/编辑/删除书签
- 文件夹分类管理
- 导入/导出书签 (HTML格式)
- 快速访问书签栏

#### 📜 历史记录
- 自动记录浏览历史
- 按日期查看历史
- 搜索历史记录
- 清除浏览数据

#### ⚙️ 设置
- 自定义主页
- 选择默认搜索引擎
- 隐私设置
- 外观主题

## 🔧 配置说明

cd /home/engine/project/yangzhe_mark && mkdir -p src-tauri/src src/components src/stores src/styles docs
- **Windows**: `%APPDATA%\independent-browser\`
- **macOS**: `~/Library/Application Support/independent-browser/`
- **Linux**: `~/.config/independent-browser/`

### 默认搜索引擎

cd /home/engine/project/yangzhe_mark && mkdir -p src-tauri/src src/components src/stores src/styles docs
- Bing (默认)
- Google
- DuckDuckGo
- Baidu

## 📝 开发计划

### 已完成 ✅
- [x] 基础浏览器框架
- [x] 标签页管理
- [x] 地址栏导航
- [x] 书签系统
- [x] 历史记录
- [x] 多搜索引擎

### 进行中 🚧
- [ ] 扩展插件系统
- [ ] 开发者工具
- [ ] 下载管理器
- [ ] 密码管理

### 计划中 📋
- [ ] 云同步
- [ ] AI 助手
- [ ] 移动端适配
- [ ] 自研渲染引擎

## 🤝 贡献指南

 Issue 和 Pull Request！

### 开发流程

1. Fork 项目
2. 创建功能分支 (`git checkout -b feature/AmazingFeature`)
3. 提交更改 (`git commit -m 'Add some AmazingFeature'`)
4. 推送到分支 (`git push origin feature/AmazingFeature`)
5. 打开 Pull Request

### 代码规范

- Rust 代码遵循 `rustfmt` 和 `clippy` 规范
- TypeScript 启用严格模式
- 提交信息使用中文或英文

## 📄 许可证

 [MIT](LICENSE) 许可证。

## 🙏 致谢

cd /home/engine/project/yangzhe_mark && mkdir -p src-tauri/src src/components src/stores src/styles docs/ARCHITECTURE.md 
- [Tauri](https://tauri.app/) - 跨平台应用框架
- [React](https://react.dev/) - UI 库
- [Rust](https://www.rust-lang.org/) - 编程语言

---

<p align="center">
  Made with ❤️ using Rust + Tauri
</p>
