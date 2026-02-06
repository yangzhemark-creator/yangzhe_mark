import React, { useEffect } from 'react';
import { TabBar } from './components/TabBar';
import { AddressBar } from './components/AddressBar';
import { useBrowserStore } from './stores/browserStore';
import { invoke } from '@tauri-apps/api/tauri';

// 类型定义
export interface Tab {
  id: string;
  title: string;
  url: string;
  favicon?: string;
  is_active: boolean;
  is_loading: boolean;
  can_go_back: boolean;
  can_go_forward: boolean;
  load_progress: number;
  index: number;
}

function App() {
  const { tabs, activeTabId, initTabs, createTab } = useBrowserStore();

  useEffect(() => {
    // 初始化标签页
    const loadTabs = async () => {
      try {
        const response = await invoke<{ tabs: Tab[]; active_tab_id: string | null }>('get_tabs');
        if (response.tabs.length === 0) {
          // 如果没有标签页，创建一个默认标签页
          await createTab('https://www.bing.com');
        } else {
          initTabs(response.tabs, response.active_tab_id);
        }
      } catch (error) {
        console.error('加载标签页失败:', error);
        // 创建默认标签页
        await createTab('https://www.bing.com');
      }
    };

    loadTabs();
  }, []);

  const activeTab = tabs.find((tab) => tab.id === activeTabId);

  return (
    <div className="browser-app">
      {/* 标题栏 */}
      <div className="title-bar" data-tauri-drag-region>
        <div className="window-controls">
          <button className="window-btn minimize" onClick={() => invoke('minimize_window')}>
            <svg width="12" height="12" viewBox="0 0 12 12">
              <rect x="1" y="5" width="10" height="2" fill="currentColor" />
            </svg>
          </button>
          <button className="window-btn maximize" onClick={() => invoke('maximize_window')}>
            <svg width="12" height="12" viewBox="0 0 12 12">
              <rect x="1" y="1" width="10" height="10" stroke="currentColor" fill="none" strokeWidth="1.5" />
            </svg>
          </button>
          <button className="window-btn close" onClick={() => invoke('close_window')}>
            <svg width="12" height="12" viewBox="0 0 12 12">
              <path d="M1 1L11 11M1 11L11 1" stroke="currentColor" strokeWidth="1.5" />
            </svg>
          </button>
        </div>
      </div>

      {/* 地址栏区域 */}
      <AddressBar />

      {/* 标签栏 */}
      <TabBar />

      {/* 网页内容区域 */}
      <div className="webview-container">
        {tabs.map((tab) => (
          <div
            key={tab.id}
            className={`webview-wrapper ${tab.id === activeTabId ? 'active' : ''}`}
            style={{ display: tab.id === activeTabId ? 'block' : 'none' }}
          >
            {tab.is_loading && (
              <div className="loading-bar">
                <div 
                  className="loading-progress" 
                  style={{ width: `${tab.load_progress}%` }}
                />
              </div>
            )}
            <iframe
              src={tab.url}
              title={tab.title}
              className="webview"
              sandbox="allow-same-origin allow-scripts allow-popups allow-forms allow-downloads"
            />
          </div>
        ))}
        
        {tabs.length === 0 && (
          <div className="empty-state">
            <div className="empty-content">
              <h1>🌐 独立浏览器</h1>
              <p>一个自主开发的现代化浏览器</p>
              <button onClick={() => createTab('https://www.bing.com')}>
                打开新标签页
              </button>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}

export default App;
