import { useMemo, useState } from "react";
import type { PlaylistSummary, UserProfile } from "../../ipc/dto";

interface Props {
  user: UserProfile | null;
  playlists: PlaylistSummary[];
  selectedId: string | null;
  onSelect: (id: string) => void;
  onLogout: () => void;
  onImport: () => void;
  demo: boolean;
}

export function LibraryScreen({
  user,
  playlists,
  selectedId,
  onSelect,
  onLogout,
  onImport,
  demo,
}: Props) {
  const [query, setQuery] = useState("");
  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) {
      return playlists;
    }
    return playlists.filter((item) => item.name.toLowerCase().includes(q));
  }, [playlists, query]);
  const created = filtered.filter((item) => item.ownership === "created");
  const subscribed = filtered.filter((item) => item.ownership === "subscribed");

  return (
    <section className="library">
      <header className="topbar">
        <div>
          <div className="brand-mark" style={{ fontSize: "3.2rem" }}>
            辑墙
          </div>
          <div>
            {user ? `${demo ? "演示 · " : ""}${user.nickname}` : "未登录"}
          </div>
        </div>
        <button className="linkish" onClick={onLogout}>
          退出登录
        </button>
      </header>
      <input
        className="search"
        value={query}
        onChange={(e) => setQuery(e.target.value)}
        placeholder="按名称寻找歌单"
      />
      <Group
        title="我创建的"
        items={created}
        selectedId={selectedId}
        onSelect={onSelect}
        start={1}
      />
      <Group
        title="我收藏的"
        items={subscribed}
        selectedId={selectedId}
        onSelect={onSelect}
        start={created.length + 1}
      />
      <div className="actions" style={{ justifyContent: "flex-start", marginTop: "2rem" }}>
        <button className="primary" disabled={!selectedId} onClick={onImport}>
          生成壁纸
        </button>
      </div>
    </section>
  );
}

function Group({
  title,
  items,
  selectedId,
  onSelect,
  start,
}: {
  title: string;
  items: PlaylistSummary[];
  selectedId: string | null;
  onSelect: (id: string) => void;
  start: number;
}) {
  if (items.length === 0) {
    return null;
  }
  return (
    <>
      <h2 className="group-title">{title}</h2>
      <ol className="tracklist">
        {items.map((item, index) => (
          <li
            key={item.id}
            className={item.id === selectedId ? "active" : undefined}
            onClick={() => onSelect(item.id)}
          >
            <span className="index">{String(start + index).padStart(2, "0")}</span>
            <span>
              {item.name}
              {item.privacy === "private" ? " · 私密" : ""}
            </span>
            <span>{item.trackCount} 首</span>
            <span className="badge">{item.ownership === "created" ? "创建" : "收藏"}</span>
          </li>
        ))}
      </ol>
    </>
  );
}
