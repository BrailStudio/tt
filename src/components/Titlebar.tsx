import { getCurrentWindow } from "@tauri-apps/api/window";

export default function Titlebar() {
  const w = getCurrentWindow();
  return (
    <header className="titlebar" data-tauri-drag-region>
      <span className="titlebar-name" data-tauri-drag-region>Frine Launcher</span>
      <div className="titlebar-btns">
        <button aria-label="Minimize" onClick={() => w.minimize()}>
          <svg width="12" height="12" viewBox="0 0 12 12"><path d="M1 6h10" stroke="currentColor" strokeWidth="1.4" /></svg>
        </button>
        <button aria-label="Maximize" onClick={() => w.toggleMaximize()}>
          <svg width="12" height="12" viewBox="0 0 12 12"><rect x="1.5" y="1.5" width="9" height="9" fill="none" stroke="currentColor" strokeWidth="1.4" /></svg>
        </button>
        <button aria-label="Close" className="close" onClick={() => w.close()}>
          <svg width="12" height="12" viewBox="0 0 12 12"><path d="m1.5 1.5 9 9m0-9-9 9" stroke="currentColor" strokeWidth="1.4" /></svg>
        </button>
      </div>
    </header>
  );
}
