import { useState, useCallback } from 'react';
import BookCard from '@/components/BookCard';
import * as api from '@/services/api';
import type { Book } from '@/types';

// 从搜索结果点进书再退回来时，关键词和结果都还在（页面切走会卸载组件）
const SEARCH_CACHE_KEY = 'fanqie.search.v1';

type SearchCache = { query: string; books: Book[] };

function readCache(): SearchCache {
  try {
    const raw = JSON.parse(sessionStorage.getItem(SEARCH_CACHE_KEY) || 'null');
    if (!raw || !Array.isArray(raw.books)) return { query: '', books: [] };
    return { query: String(raw.query || ''), books: raw.books as Book[] };
  } catch {
    return { query: '', books: [] };
  }
}

function writeCache(query: string, books: Book[]) {
  try {
    sessionStorage.setItem(SEARCH_CACHE_KEY, JSON.stringify({ query, books }));
  } catch {
    /* 存不下就算了 */
  }
}

export default function Search() {
  // 回到这一页先把上次的结果摆回来；初始化时就读，免得先闪一下空状态
  const [cached] = useState(readCache);
  const [query, setQuery] = useState(cached.query);
  const [books, setBooks] = useState<Book[]>(cached.books);
  const [loading, setLoading] = useState(false);
  const [searched, setSearched] = useState(!!cached.query);

  const doSearch = useCallback(async () => {
    const q = query.trim();
    if (!q) return;
    setLoading(true);
    setSearched(true);
    const res = await api.search(q, 0);
    setBooks(res.books);
    setLoading(false);
    writeCache(q, res.books);
  }, [query]);

  return (
    <div>
      <h1 className="page-title">搜索</h1>

      <div className="search-bar">
        <input
          placeholder="输入书名或作者..."
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          onKeyDown={(e) => e.key === 'Enter' && doSearch()}
        />
        <button onClick={doSearch}>搜索</button>
      </div>

      {loading ? (
        <div className="loading">搜索中...</div>
      ) : books.length > 0 ? (
        <div className="book-grid">
          {books.map((book) => (
            <BookCard key={book.id} book={book} />
          ))}
        </div>
      ) : searched ? (
        <div className="empty-state">
          <p>未找到相关书籍</p>
        </div>
      ) : (
        <div className="empty-state">
          <p>搜索你想看的小说</p>
        </div>
      )}
    </div>
  );
}
