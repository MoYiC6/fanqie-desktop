import { useEffect } from 'react';
import { useNavigate } from 'react-router-dom';
import { useOffline } from '@/stores/offline';
import type { Book } from '@/types';

export default function BookCard({ book }: { book: Book }) {
  const nav = useNavigate();
  // 整本下完的书挂个「离线」角标；列表只在第一次用到时读一遍本地文件
  const offline = useOffline((s) => s.map[book.id]?.state === 'done');
  useEffect(() => {
    useOffline.getState().ensure();
  }, []);

  return (
    <div className="book-card" onClick={() => nav(`/book/${book.id}`)}>
      {offline && <span className="offline-badge">离线</span>}
      <img
        className="book-cover"
        src={book.cover || undefined}
        alt={book.title}
        onError={(e) => {
          (e.target as HTMLImageElement).style.display = 'none';
        }}
      />
      <div className="book-title" title={book.title}>{book.title}</div>
      <div className="book-author">{book.author}</div>
    </div>
  );
}
