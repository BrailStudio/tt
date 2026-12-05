import { useMemo, useState } from "react";
import { FEATURED_VERSION, type Ctx } from "../App";

type Filter = "release" | "snapshot" | "installed";

export default function VersionsPage({ c }: { c: Ctx }) {
  const [filter, setFilter] = useState<Filter>("release");
  const [q, setQ] = useState("");

  const rows = useMemo(
    () =>
      c.versions
        .filter((v) => (filter === "installed" ? v.installed : filter === "release" ? v.type === "release" : v.type !== "release"))
        .filter((v) => v.id.toLowerCase().includes(q.trim().toLowerCase()))
        .slice(0, 300),
    [c.versions, filter, q],
  );

  return (
    <section className="page">
      <h1>Versions</h1>
      <div className="toolbar">
        <div className="seg" role="tablist">
          {(["release", "snapshot", "installed"] as Filter[]).map((f) => (
            <button key={f} role="tab" aria-selected={filter === f} className={filter === f ? "on" : ""} onClick={() => setFilter(f)}>
              {f === "release" ? "Releases" : f === "snapshot" ? "Snapshots" : "Installed"}
            </button>
          ))}
        </div>
        <input className="search" placeholder="Search versions" value={q} onChange={(e) => setQ(e.target.value)} />
      </div>
      <ul className="vlist">
        {rows.length === 0 && <li className="empty">No versions match. {c.versions.length === 0 && "Check your connection and reopen the launcher."}</li>}
        {rows.map((v) => (
          <li key={v.id} className={c.selected === v.id ? "on" : ""}>
            <div>
              <strong>{v.id}</strong>
              <span className="muted">{v.releaseTime ? new Date(v.releaseTime).toLocaleDateString() : v.type}</span>
            </div>
            {v.id === FEATURED_VERSION && <span className="badge microsoft">Menu and voice chat</span>}
            {v.installed && <span className="badge ok">Installed</span>}
            <button className="ghost" onClick={() => { c.select(v.id); c.go("play"); }}>
              {c.selected === v.id ? "Selected" : "Use this"}
            </button>
          </li>
        ))}
      </ul>
    </section>
  );
}
