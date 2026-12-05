import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { api, errText, on, type Account, type Config, type Progress, type Skin, type Snapshot, type VersionInfo } from "./api";
import Titlebar from "./components/Titlebar";
import { BoxIcon, GearIcon, LogoMark, PlayIcon, ShirtIcon, UserIcon } from "./components/Icons";
import PlayPage from "./pages/PlayPage";
import VersionsPage from "./pages/VersionsPage";
import SkinsPage from "./pages/SkinsPage";
import AccountsPage from "./pages/AccountsPage";
import SettingsPage from "./pages/SettingsPage";
import { explain } from "./crash";

/** The Minecraft version the in-game menu and voice chat are built for. */
export const FEATURED_VERSION = "1.21.11";

export type Page = "play" | "versions" | "skins" | "accounts" | "settings";
export type Phase = "idle" | "preparing" | "running";

export interface Ctx {
  snap: Snapshot;
  refresh: () => Promise<void>;
  active: Account | null;
  skin: Skin | null;
  versions: VersionInfo[];
  selected: string | null;
  select: (id: string) => void;
  saveConfig: (c: Config) => Promise<void>;
  phase: Phase;
  progress: Progress | null;
  log: string[];
  play: () => void;
  notify: (m: string) => void;
  go: (p: Page) => void;
}

const NAV: { id: Page; label: string; icon: JSX.Element }[] = [
  { id: "play", label: "Play", icon: <PlayIcon /> },
  { id: "versions", label: "Versions", icon: <BoxIcon /> },
  { id: "skins", label: "Skins", icon: <ShirtIcon /> },
  { id: "accounts", label: "Accounts", icon: <UserIcon /> },
  { id: "settings", label: "Settings", icon: <GearIcon /> },
];

export default function App() {
  const [snap, setSnap] = useState<Snapshot | null>(null);
  const [page, setPage] = useState<Page>("play");
  const [versions, setVersions] = useState<VersionInfo[]>([]);
  const [selected, setSelected] = useState<string | null>(null);
  const [skin, setSkin] = useState<Skin | null>(null);
  const [phase, setPhase] = useState<Phase>("idle");
  const [progress, setProgress] = useState<Progress | null>(null);
  const [log, setLog] = useState<string[]>([]);
  const [toast, setToast] = useState<string | null>(null);
  const toastTimer = useRef<number>();
  const logRef = useRef<string[]>([]);
  logRef.current = log;

  const notify = useCallback((m: string) => {
    setToast(m);
    window.clearTimeout(toastTimer.current);
    toastTimer.current = window.setTimeout(() => setToast(null), 7000);
  }, []);

  const refresh = useCallback(async () => setSnap(await api.state()), []);

  useEffect(() => {
    refresh().catch((e) => notify(errText(e)));
    api.versions().then(setVersions).catch((e) => notify(errText(e)));
  }, [refresh, notify]);

  useEffect(() => {
    const subs = [
      on<Progress>("install-progress", setProgress),
      on<string>("game-log", (l) => setLog((p) => [...p.slice(-399), l])),
      on<number>("game-exit", (code) => {
        setPhase("idle");
        setProgress(null);
        if (code !== 0) notify(explain(logRef.current) ?? `The game closed with code ${code}. Open the game log on the Play page for details.`);
      }),
    ];
    return () => { subs.forEach((s) => s.then((un) => un())); };
  }, [notify]);

  const active = useMemo(
    () => snap?.accounts.find((a) => a.id === snap.active) ?? snap?.accounts[0] ?? null,
    [snap],
  );

  useEffect(() => {
    setSkin(null);
    if (active) api.accountSkin(active.id).then(setSkin).catch(() => setSkin(null));
  }, [active?.id]); // eslint-disable-line react-hooks/exhaustive-deps

  useEffect(() => {
    if (selected || !snap || versions.length === 0) return;
    const last = snap.config.last_version;
    const latest = versions.find((v) => v.id === FEATURED_VERSION)?.id ?? versions.find((v) => v.type === "release")?.id ?? versions[0].id;
    setSelected(last && versions.some((v) => v.id === last) ? last : latest);
  }, [snap, versions, selected]);

  const saveConfig = useCallback(async (c: Config) => {
    try { await api.setConfig(c); await refresh(); } catch (e) { notify(errText(e)); }
  }, [refresh, notify]);

  const play = useCallback(async () => {
    if (!selected) return;
    if (!active) { notify("Add an account first."); setPage("accounts"); return; }
    setLog([]);
    setPhase("preparing");
    try {
      await api.launch(selected);
      setPhase("running");
      api.versions().then(setVersions).catch(() => {});
    } catch (e) {
      setPhase("idle");
      notify(errText(e));
    }
    setProgress(null);
  }, [selected, active, notify]);

  if (!snap) {
    return <div className="boot"><Titlebar /><p>Starting Frine Launcher…</p></div>;
  }

  const ctx: Ctx = {
    snap, refresh, active, skin, versions, selected, select: setSelected, saveConfig,
    phase, progress, log, play, notify, go: setPage,
  };

  return (
    <div className="shell">
      <Titlebar />
      <nav className="rail" aria-label="Main">
        <div className="rail-logo"><LogoMark /></div>
        {NAV.map((n) => (
          <button key={n.id} className={"rail-btn" + (page === n.id ? " on" : "")} onClick={() => setPage(n.id)} aria-label={n.label} aria-current={page === n.id}>
            {n.icon}
            <span>{n.label}</span>
          </button>
        ))}
        <div className="rail-ver">v{snap.version}</div>
      </nav>
      <main className="stage">
        {page === "play" && <PlayPage c={ctx} />}
        {page === "versions" && <VersionsPage c={ctx} />}
        {page === "skins" && <SkinsPage c={ctx} />}
        {page === "accounts" && <AccountsPage c={ctx} />}
        {page === "settings" && <SettingsPage c={ctx} />}
      </main>
      {toast && (
        <div className="toast" role="alert">
          <span>{toast}</span>
          <button onClick={() => setToast(null)} aria-label="Dismiss">×</button>
        </div>
      )}
    </div>
  );
}
