import { useEffect, useRef, useState } from 'react';
import { useParams, useNavigate } from 'react-router-dom';
import { ArrowLeftOutlined, CloudDownloadOutlined, DeleteOutlined, PauseOutlined } from '@ant-design/icons';
import { loadCatalog, peekCatalog } from '@/services/catalog';
import { useBookshelf } from '@/stores/bookshelf';
import { useOffline } from '@/stores/offline';
import type { Book, Chapter } from '@/types';

// 从正文退回来要落在原来的位置，别又滚到顶部
const scrollMemo = new Map<string, number>();

export default function BookDetail() {
  const { id } = useParams<{ id: string }>();
  const nav = useNavigate();
  const { isInShelf, add, remove } = useBookshelf();

  const [book, setBook] = useState<Book | null>(null);
  const [chapters, setChapters] = useState<Chapter[]>([]);
  const [loading, setLoading] = useState(true);
  // 离线下载在后台跑，进度从共享 store 里读，离开页面再回来也接得上
  const offline = useOffline((s) => (id ? s.map[id] : undefined));
  const offlineStore = useOffline();
  const [offlineBusy, setOfflineBusy] = useState(false);
  const [offlineErr, setOfflineErr] = useState('');

  const inShelf = id ? isInShelf(id) : false;
  const contentRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    useOffline.getState().ensure();
  }, []);

  useEffect(() => {
    if (!id) return;
    let alive = true;

    // 缓存命中就直接铺出来，不再进 loading 态（阅读页也会往同一个缓存里写）
    const hit = peekCatalog(id);
    if (hit) {
      setBook(hit.book);
      setChapters(hit.chapters);
      setLoading(false);
    } else {
      setLoading(true);
      loadCatalog(id)
        .then((entry) => {
          if (!alive) return;
          setBook(entry.book);
          setChapters(entry.chapters);
          setLoading(false);
        })
        .catch(() => {
          if (alive) setLoading(false);
        });
    }

    return () => {
      alive = false;
    };
  }, [id]);

  // 页面在布局的 .content 里滚动：内容铺好后恢复上次位置，滚动时记下
  useEffect(() => {
    if (loading || !id) return;
    const el = contentRef.current?.closest('.content') as HTMLElement | null;
    if (!el) return;
    const saved = scrollMemo.get(id);
    if (saved) el.scrollTop = saved;
    const onScroll = () => scrollMemo.set(id, el.scrollTop);
    el.addEventListener('scroll', onScroll, { passive: true });
    return () => el.removeEventListener('scroll', onScroll);
  }, [id, loading]);

  // 站内来过就后退，直接从链接进来的退到发现页
  const goBack = () => {
    const idx = (window.history.state as { idx?: number } | null)?.idx;
    if (typeof idx === 'number' && idx > 0) nav(-1);
    else nav('/');
  };

  const backBar = (
    <button className="detail-back" onClick={goBack}>
      <ArrowLeftOutlined /> 返回
    </button>
  );

  if (loading) {
    return (
      <div>
        {backBar}
        <div className="detail-skeleton">
          <div className="skeleton-cover" />
          <div className="detail-skeleton-info">
            <div className="skeleton-line big" />
            <div className="skeleton-line short" />
            <div className="skeleton-line" />
            <div className="skeleton-line" />
            <div className="skeleton-line short" />
          </div>
        </div>
      </div>
    );
  }
  if (!book) {
    return (
      <div>
        {backBar}
        <div className="empty-state"><p>书籍不存在</p></div>
      </div>
    );
  }

  const runOffline = (action: (bookId: string) => Promise<void>) => {
    setOfflineErr('');
    setOfflineBusy(true);
    action(book.id)
      .catch((e) => setOfflineErr(e instanceof Error ? e.message : String(e)))
      .finally(() => setOfflineBusy(false));
  };

  const deleteOffline = (
    <button
      className="btn-secondary offline-done"
      onClick={() => runOffline(offlineStore.remove)}
      disabled={offlineBusy}
      title="删除已下载的章节"
    >
      <DeleteOutlined />
    </button>
  );

  // 离线按钮的几种形态：没下过 / 下载中（点了暂停）/ 暂停或出错（点了继续）/ 下完（连载有新章时可补下）
  const offlineButton = (() => {
    if (!offline) {
      return (
        <button
          className="btn-secondary"
          onClick={() => runOffline(offlineStore.start)}
          disabled={offlineBusy || chapters.length === 0}
        >
          <CloudDownloadOutlined /> {offlineBusy ? '准备中…' : '下载离线'}
        </button>
      );
    }
    if (offline.state === 'downloading') {
      return (
        <button className="btn-secondary offline-progress" onClick={() => runOffline(offlineStore.pause)} title="点击暂停">
          <PauseOutlined />
          <span className="offline-bar">
            <span className="offline-bar-fill" style={{ width: `${offline.percent}%` }} />
          </span>
          <span className="offline-text">
            {offline.done} / {offline.total} 章
          </span>
        </button>
      );
    }
    if (offline.state === 'done') {
      // 目录比下载时长，说明连载更新了；重新开始会跳过已存的章节，只补新的
      const fresh = chapters.length - offline.total;
      return (
        <>
          <button
            className="btn-secondary offline-done"
            onClick={() => runOffline(offlineStore.start)}
            disabled={offlineBusy || fresh <= 0}
          >
            <CloudDownloadOutlined /> 已离线 {offline.done} 章{fresh > 0 && `，补下新增 ${fresh} 章`}
          </button>
          {deleteOffline}
        </>
      );
    }
    return (
      <>
        <button className="btn-secondary offline-done" onClick={() => runOffline(offlineStore.start)} disabled={offlineBusy}>
          <CloudDownloadOutlined /> {offline.state === 'error' ? '下载出错' : '已暂停'} {offline.done} / {offline.total}，继续
        </button>
        {deleteOffline}
      </>
    );
  })();

  const startReading = () => {
    if (chapters.length > 0) {
      nav(`/reader/${book.id}/${chapters[0].id}`);
    }
  };

  return (
    <div ref={contentRef}>
      {backBar}
      <div className="detail-header">
        <img className="detail-cover" src={book.cover || undefined} alt={book.title} />
        <div className="detail-info">
          <h1 className="detail-title">{book.title}</h1>
          <div className="detail-meta">
            <span>{book.author}</span>
            <span>{book.category}</span>
            <span>{book.status}</span>
            {book.wordCount > 0 && (
              <span>{(book.wordCount / 10000).toFixed(1)}万字</span>
            )}
          </div>
          <p className="detail-desc">{book.description}</p>
          <div className="detail-actions">
            <button className="btn-primary" onClick={startReading}>
              开始阅读
            </button>
            <button
              className="btn-secondary"
              onClick={() => inShelf ? remove(book.id) : add(book)}
            >
              {inShelf ? '移出书架' : '加入书架'}
            </button>
            {offlineButton}
          </div>
          {offline?.state === 'done' && offline.failed > 0 && (
            <p className="offline-hint">{offline.failed} 章没取到正文（多半是付费章节），其余已保存在本地</p>
          )}
          {offline?.state === 'error' && offline.error && <p className="offline-hint error">{offline.error}</p>}
          {offlineErr && <p className="offline-hint error">{offlineErr}</p>}
        </div>
      </div>

      <h2 className="section-title">目录（{chapters.length}章）</h2>
      <ul className="chapter-list">
        {chapters.map((ch) => (
          <li
            key={ch.id}
            className="chapter-item"
            onClick={() => nav(`/reader/${book.id}/${ch.id}`)}
          >
            {ch.title}
            {ch.isVip && <span style={{ color: 'var(--accent)', marginLeft: 6, fontSize: 11 }}>VIP</span>}
          </li>
        ))}
      </ul>
    </div>
  );
}
