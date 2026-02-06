import { create } from 'zustand';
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

export interface Bookmark {
  id: string;
  title: string;
  url: string;
  favicon?: string;
  folder?: string;
  created_at: string;
  modified_at: string;
}

export interface HistoryItem {
  id: string;
  title: string;
  url: string;
  favicon?: string;
  visit_count: number;
  last_visit: string;
}

// Store 状态接口
interface BrowserState {
  tabs: Tab[];
  activeTabId: string | null;
  bookmarks: Bookmark[];
  history: HistoryItem[];
  isLoading: boolean;

  // 标签页操作
  initTabs: (tabs: Tab[], activeTabId: string | null) => void;
  createTab: (url: string) => Promise<void>;
  closeTab: (tabId: string) => Promise<void>;
  switchTab: (tabId: string) => Promise<void>;
  updateTabTitle: (tabId: string, title: string) => void;
  updateTabUrl: (tabId: string, url: string) => void;

  // 书签操作
  loadBookmarks: () => Promise<void>;
  addBookmark: (title: string, url: string, folder?: string) => Promise<void>;
  removeBookmark: (id: string) => Promise<void>;

  // 历史记录操作
  loadHistory: () => Promise<void>;
  addHistoryItem: (title: string, url: string) => Promise<void>;
  clearHistory: () => Promise<void>;
}

export const useBrowserStore = create<BrowserState>((set, get) => ({
  tabs: [],
  activeTabId: null,
  bookmarks: [],
  history: [],
  isLoading: false,

  // 初始化标签页
  initTabs: (tabs, activeTabId) => {
    set({ tabs, activeTabId });
  },

  // 创建新标签页
  createTab: async (url) => {
    try {
      const response = await invoke<{ success: boolean; tab?: Tab }>('create_tab', {
        request: { url, activate: true },
      });
      
      if (response.success && response.tab) {
        const newTab = response.tab;
        set((state) => ({
          tabs: [...state.tabs.map((t) => ({ ...t, is_active: false })), newTab],
          activeTabId: newTab.id,
        }));
      }
    } catch (error) {
      console.error('创建标签页失败:', error);
    }
  },

  // 关闭标签页
  closeTab: async (tabId) => {
    try {
      const response = await invoke<{ success: boolean; tab?: Tab }>('close_tab', {
        tabId,
      });

      if (response.success) {
        set((state) => {
          const newTabs = state.tabs.filter((t) => t.id !== tabId);
          const closedTabIndex = state.tabs.findIndex((t) => t.id === tabId);
          
          let newActiveId = state.activeTabId;
          if (state.activeTabId === tabId && newTabs.length > 0) {
            const newIndex = Math.min(closedTabIndex, newTabs.length - 1);
            newActiveId = newTabs[newIndex].id;
            newTabs[newIndex] = { ...newTabs[newIndex], is_active: true };
          } else if (newTabs.length === 0) {
            newActiveId = null;
          }

          return { tabs: newTabs, activeTabId: newActiveId };
        });
      }
    } catch (error) {
      console.error('关闭标签页失败:', error);
    }
  },

  // 切换标签页
  switchTab: async (tabId) => {
    try {
      await invoke('switch_tab', { tabId });
      
      set((state) => ({
        tabs: state.tabs.map((t) => ({
          ...t,
          is_active: t.id === tabId,
        })),
        activeTabId: tabId,
      }));
    } catch (error) {
      console.error('切换标签页失败:', error);
    }
  },

  // 更新标签页标题
  updateTabTitle: (tabId, title) => {
    set((state) => ({
      tabs: state.tabs.map((t) =>
        t.id === tabId ? { ...t, title } : t
      ),
    }));
  },

  // 更新标签页URL
  updateTabUrl: (tabId, url) => {
    set((state) => ({
      tabs: state.tabs.map((t) =>
        t.id === tabId ? { ...t, url } : t
      ),
    }));
  },

  // 加载书签
  loadBookmarks: async () => {
    try {
      const response = await invoke<{ success: boolean; bookmarks: Bookmark[] }>('get_bookmarks');
      if (response.success) {
        set({ bookmarks: response.bookmarks });
      }
    } catch (error) {
      console.error('加载书签失败:', error);
    }
  },

  // 添加书签
  addBookmark: async (title, url, folder) => {
    try {
      await invoke('add_bookmark', { title, url, folder });
      await get().loadBookmarks();
    } catch (error) {
      console.error('添加书签失败:', error);
    }
  },

  // 移除书签
  removeBookmark: async (id) => {
    try {
      await invoke('remove_bookmark', { id });
      await get().loadBookmarks();
    } catch (error) {
      console.error('移除书签失败:', error);
    }
  },

  // 加载历史记录
  loadHistory: async () => {
    try {
      const response = await invoke<{ success: boolean; history: HistoryItem[] }>('get_history', {
        limit: 100,
      });
      if (response.success) {
        set({ history: response.history });
      }
    } catch (error) {
      console.error('加载历史记录失败:', error);
    }
  },

  // 添加历史记录
  addHistoryItem: async (title, url) => {
    try {
      await invoke('add_history_item', { title, url });
    } catch (error) {
      console.error('添加历史记录失败:', error);
    }
  },

  // 清除历史记录
  clearHistory: async () => {
    try {
      await invoke('clear_history');
      set({ history: [] });
    } catch (error) {
      console.error('清除历史记录失败:', error);
    }
  },
}));
