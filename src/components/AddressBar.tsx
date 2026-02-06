import React, { useState, useEffect, useCallback } from 'react';
import {
  ArrowLeft,
  ArrowRight,
  RefreshCw,
  Home,
  Star,
  Menu,
  Search,
  MoreVertical,
} from 'lucide-react';
import { useBrowserStore } from '../stores/browserStore';
import { invoke } from '@tauri-apps/api/tauri';

export const AddressBar: React.FC = () => {
  const { tabs, activeTabId, createTab, updateTabUrl, addBookmark } = useBrowserStore();
  const activeTab = tabs.find((t) => t.id === activeTabId);
  
  const [url, setUrl] = useState('');
  const [isSecure, setIsSecure] = useState(false);
  const [showBookmarkDialog, setShowBookmarkDialog] = useState(false);
  const [bookmarkTitle, setBookmarkTitle] = useState('');

  useEffect(() => {
    if (activeTab) {
      setUrl(activeTab.url);
      setBookmarkTitle(activeTab.title);
      setIsSecure(activeTab.url.startsWith('https://'));
    }
  }, [activeTab?.url, activeTab?.title]);

  const handleUrlSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (!url.trim() || !activeTabId) return;

    let targetUrl = url.trim();
    
    // 处理URL格式
    if (!targetUrl.startsWith('http://') && !targetUrl.startsWith('https://')) {
      // 如果是搜索查询
      if (targetUrl.includes(' ') || !targetUrl.includes('.')) {
        targetUrl = `https://www.bing.com/search?q=${encodeURIComponent(targetUrl)}`;
      } else {
        targetUrl = `https://${targetUrl}`;
      }
    }

    updateTabUrl(activeTabId, targetUrl);
  };

  const handleGoBack = () => {
    // 通过iframe的 history API 控制
    const iframe = document.querySelector('.webview-wrapper.active iframe') as HTMLIFrameElement;
    if (iframe?.contentWindow) {
      iframe.contentWindow.history.back();
    }
  };

  const handleGoForward = () => {
    const iframe = document.querySelector('.webview-wrapper.active iframe') as HTMLIFrameElement;
    if (iframe?.contentWindow) {
      iframe.contentWindow.history.forward();
    }
  };

  const handleRefresh = () => {
    const iframe = document.querySelector('.webview-wrapper.active iframe') as HTMLIFrameElement;
    if (iframe) {
      iframe.src = iframe.src;
    }
  };

  const handleGoHome = () => {
    if (activeTabId) {
      updateTabUrl(activeTabId, 'https://www.bing.com');
    }
  };

  const handleAddBookmark = () => {
    if (activeTab) {
      addBookmark(bookmarkTitle || activeTab.title, activeTab.url);
      setShowBookmarkDialog(false);
    }
  };

  // 格式化URL显示
  const formatUrlForDisplay = (url: string) => {
    try {
      const urlObj = new URL(url);
      return urlObj.hostname;
    } catch {
      return url;
    }
  };

  return (
    <div className="address-bar">
      {/* 导航按钮 */}
      <div className="nav-buttons">
        <button
          className="nav-btn"
          onClick={handleGoBack}
          disabled={!activeTab?.can_go_back}
          title="后退"
        >
          <ArrowLeft size={18} />
        </button>
        <button
          className="nav-btn"
          onClick={handleGoForward}
          disabled={!activeTab?.can_go_forward}
          title="前进"
        >
          <ArrowRight size={18} />
        </button>
        <button
          className="nav-btn"
          onClick={handleRefresh}
          title={activeTab?.is_loading ? '停止' : '刷新'}
        >
          <RefreshCw size={18} className={activeTab?.is_loading ? 'spinning' : ''} />
        </button>
        <button className="nav-btn" onClick={handleGoHome} title="主页">
          <Home size={18} />
        </button>
      </div>

      {/* 地址输入框 */}
      <form className="url-input-container" onSubmit={handleUrlSubmit}>
        <div className="url-input-wrapper">
          {/* 安全指示器 */}
          <div className={`security-indicator ${isSecure ? 'secure' : 'insecure'}`}>
            {isSecure ? '🔒' : '⚠️'}
          </div>

          <input
            type="text"
            className="url-input"
            value={url}
            onChange={(e) => setUrl(e.target.value)}
            placeholder="输入网址或搜索内容"
          />

          <Search className="search-icon" size={16} />
        </div>
      </form>

      {/* 操作按钮 */}
      <div className="action-buttons">
        <button
          className="action-btn"
          onClick={() => setShowBookmarkDialog(true)}
          title="添加书签"
        >
          <Star size={18} />
        </button>
        <button className="action-btn" title="菜单">
          <Menu size={18} />
        </button>
        <button className="action-btn" title="更多">
          <MoreVertical size={18} />
        </button>
      </div>

      {/* 添加书签对话框 */}
      {showBookmarkDialog && (
        <div className="bookmark-dialog-overlay" onClick={() => setShowBookmarkDialog(false)}>
          <div className="bookmark-dialog" onClick={(e) => e.stopPropagation()}>
            <h3>添加书签</h3>
            <input
              type="text"
              placeholder="标题"
              value={bookmarkTitle}
              onChange={(e) => setBookmarkTitle(e.target.value)}
            />
            <input type="text" value={activeTab?.url || ''} readOnly />
            <div className="dialog-buttons">
              <button onClick={() => setShowBookmarkDialog(false)}>取消</button>
              <button onClick={handleAddBookmark} className="primary">
                保存
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
};
