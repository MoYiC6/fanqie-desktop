import { create } from 'zustand';
import type { OfflineItem } from '@/types';
import * as api from '@/services/api';

/**
 * 离线下载的书：详情页按钮、书架离线选项卡和卡片角标共用一份。
 * 下载在 Rust 后台跑，页面关掉也不停；这里有书在下载时每 1.2 秒拉一次进度，都停了就不再轮询。
 */
interface OfflineState {
  items: OfflineItem[];
  map: Record<string, OfflineItem>;
  loaded: boolean;
  refresh: () => Promise<void>;
  /** 第一次用到时拉一遍，后面不重复拉 */
  ensure: () => void;
  start: (bookId: string) => Promise<void>;
  pause: (bookId: string) => Promise<void>;
  remove: (bookId: string) => Promise<void>;
}

const POLL_MS = 1200;
let timer = 0;
let ensured = false;

export const useOffline = create<OfflineState>((set, get) => ({
  items: [],
  map: {},
  loaded: false,

  refresh: async () => {
    window.clearTimeout(timer);
    const items = await api.offlineList().catch(() => get().items);
    set({ items, map: Object.fromEntries(items.map((it) => [it.bookId, it])), loaded: true });
    if (items.some((it) => it.state === 'downloading')) {
      timer = window.setTimeout(() => get().refresh(), POLL_MS);
    }
  },

  ensure: () => {
    if (ensured) return;
    ensured = true;
    get().refresh();
  },

  start: async (bookId) => {
    await api.offlineStart(bookId);
    await get().refresh();
  },

  pause: async (bookId) => {
    await api.offlinePause(bookId);
    await get().refresh();
  },

  remove: async (bookId) => {
    await api.offlineDelete(bookId);
    await get().refresh();
  },
}));
