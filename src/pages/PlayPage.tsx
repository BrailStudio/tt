import { useState } from "react";
import type { Ctx } from "../App";
import SkinPreview from "../components/SkinPreview";

const KIND: Record<string, string> = { microsoft: "Premium", elyby: "Ely.by", offline: "Offline" };

export default function PlayPage({ c }: { c: Ctx }) {
  const [showLog, setShowLog] = useState(false);
  const pct = c.progress && c.progress.total > 0 ? Math.round((c.progress.done / c.progress.total) * 100) : 0;
  const busy = c.phase !== "idle";
  const ver = c.versions.find((v) => v.id === c.selected);

  return (
    <section className="play">
      <div className="play-deck">
        <button className="who" onClick={() => c.go("accounts")}>
          {c.active ? (
            <>
              <span className="who-name">{c.active.name}</span>
              <span className={"badge " + c.active.kind}>{KIND[c.active.kind]}</span>
            </>
          ) : (
            <span className="who-name dim">No account yet</span>
          )}
        </button>

        <h1 className="play-title">{c.active ? "Ready to play?" : "Add an account to start"}</h1>

        <div className="picker">
          <label htmlFor="ver">Version</label>
          <select id="ver" value={c.selected ?? ""} onChange={(e) => c.select(e.target.value)} disabled={busy}>
            {c.versions
              .filter((v) => v.type === "release" || c.snap.config.show_snapshots || v.id === c.selected)
              .map((v) => (
                <option key={v.id} value={v.id}>{v.id}{v.installed ? "  (installed)" : ""}</option>
              ))}
          </select>
          <span className="picker-note">
            {ver ? (ver.installed ? "Ready on this computer" : "Downloads on first play") : "Loading versions…"}
          </span>
        </div>

        <button
          className="play-btn"
          disabled={busy || !c.selected}
          onClick={c.active ? c.play : () => c.go("accounts")}
        >
          {c.phase === "preparing" ? "Preparing…" : c.phase === "running" ? "Game is running" : c.active ? `Play ${c.selected ?? ""}` : "Add account"}
        </button>

        {c.phase === "preparing" && (
          <div className="bar" role="progressbar" aria-valuenow={pct} aria-valuemin={0} aria-valuemax={100}>
            <div className="bar-fill" style={{ width: `${pct}%` }} />
            <span className="bar-label">{c.progress ? `${c.progress.stage}${c.progress.total > 1 ? `  ${c.progress.done}/${c.progress.total}` : ""}` : "Starting"}</span>
          </div>
        )}

        <button className="link" onClick={() => setShowLog((s) => !s)} disabled={c.log.length === 0}>
          {showLog ? "Hide game log" : "Game log"}
        </button>
        {showLog && <pre className="log">{c.log.join("\n")}</pre>}
      </div>

      <div className="play-stage">
        <div className="floor" />
        <SkinPreview src={c.skin?.data_url} slim={c.skin?.slim} />
        <p className="drag-hint">Drag to turn</p>
      </div>
    </section>
  );
}
