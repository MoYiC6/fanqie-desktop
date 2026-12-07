import { create } from 'zustand';
import type { CustomFont, ReaderFontId } from '@/types';
import * as api from '@/services/api';
import { customFontFace, customFontId } from '@/components/Reader/options';

interface FontsState {
  list: CustomFont[];
  /** 已注册到 document.fonts 的导入字体 id */
  ready: Record<string, true>;
  load: () => Promise<void>;
  /** 弹出选择框导入，取消时返回 null */
  importFont: () => Promise<CustomFont | null>;
  remove: (id: string) => Promise<void>;
  /** 设置里选的是导入字体时，把它读进来注册好；内置字体直接返回 */
  ensure: (font: ReaderFontId) => Promise<void>;
}

// 同一个字体只读一次，几个地方同时要时共用一个请求
const pending = new Map<string, Promise<void>>();

export const useFonts = create<FontsState>((set, get) => ({
  list: [],
  ready: {},

  load: async () => set({ list: await api.fontList() }),

  importFont: async () => {
    const font = await api.fontImport();
    if (font) set({ list: [...get().list, font] });
    return font;
  },

  remove: async (id) => set({ list: await api.fontRemove(id) }),

  ensure: (font) => {
    const id = customFontId(font);
    if (!id || get().ready[id]) return Promise.resolve();
    let p = pending.get(id);
    if (!p) {
      p = api
        .fontData(id)
        .then(async (buf) => {
          const face = new FontFace(customFontFace(id), buf);
          await face.load();
          document.fonts.add(face);
          set((s) => ({ ready: { ...s.ready, [id]: true } }));
        })
        .catch((err) => {
          // 文件坏了或被删了：正文继续用宋体，下次还能重试
          console.warn('字体加载失败', err);
          pending.delete(id);
        });
      pending.set(id, p);
    }
    return p;
  },
}));
