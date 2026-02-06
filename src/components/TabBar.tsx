import React from 'react';
import { Plus, X } from 'lucide-react';
import { useBrowserStore } from '../stores/browserStore';

export const TabBar: React.FC = () => {
  const { tabs, activeTabId, createTab, closeTab, switchTab } = useBrowserStore();

  const handleNewTab = () => {
    createTab('https://www.bing.com');
  };

  const handleCloseTab = (e: React.MouseEvent, tabId: string) => {
    e.stopPropagation();
    closeTab(tabId);
  };

  const handleTabClick = (tabId: string) => {
    if (tabId !== activeTabId) {
      switchTab(tabId);
    }
  };

  // 获取网站图标
  const getFavicon = (url: string) => {
    try {
      const urlObj = new URL(url);
      return `https://www.google.com/s2/favicons?domain=${urlObj.hostname}&sz=16`;
    } catch {
      return null;
    }
  };

  return (
    <div className="tab-bar">
      <div className="tabs-container">
        {tabs.map((tab) => (
          <div
            key={tab.id}
            className={`tab ${tab.id === activeTabId ? 'active' : ''} ${tab.is_loading ? 'loading' : ''}`}
            onClick={() => handleTabClick(tab.id)}
            title={tab.title}
          >
            <div className="tab-content">
              {/* 网站图标 */}
              <div className="tab-favicon">
                {tab.is_loading ? (
                  <div className="spinner" />
                ) : (
                  <img
                    src={getFavicon(tab.url) || '/default-favicon.png'}
                    alt=""
                    onError={(e) => {
                      (e.target as HTMLImageElement).style.display = 'none';
                    }}
                  />
                )}
              </div>

              {/* 标签页标题 */}
              <span className="tab-title">{tab.title || '新标签页'}</span>

              {/* 关闭按钮 */}
              <button
                className="tab-close"
                onClick={(e) => handleCloseTab(e, tab.id)}
                title="关闭标签页"
              >
                <X size={14} />
              </button>
            </div>
          </div>
        ))}
      </div>

      {/* 新建标签页按钮 */}
      <button className="new-tab-btn" onClick={handleNewTab} title="新建标签页">
        <Plus size={16} />
      </button>
    </div>
  );
};
