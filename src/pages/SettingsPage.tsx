import { useEffect, useState } from "react";
import { api, type Config } from "../api";
import type { Ctx } from "../App";

export default function SettingsPage({ c }: { c: Ctx }) {
  const [cfg, setCfg] = useState<Config>(c.snap.config);
  const [pack, setPack] = useState<string[]>([]);
  useEffect(() => { api.perfPack().then(setPack).catch(() => {}); }, [c.snap.config.renderer]);
  useEffect(() => setCfg(c.snap.config), [c.snap.config]);

  const update = (patch: Partial<Config>) => {
    const next = { ...cfg, ...patch };
    setCfg(next);
    c.saveConfig(next);
  };
  const gb = (cfg.max_ram_mb / 1024).toFixed(cfg.max_ram_mb % 1024 ? 1 : 0);

  return (
    <section className="page narrow">
      <h1>Settings</h1>

      <div className="field">
        <label htmlFor="ram">Memory for the game: {gb} GB</label>
        <input id="ram" type="range" min={1024} max={16384} step={512} value={cfg.max_ram_mb} onChange={(e) => setCfg({ ...cfg, max_ram_mb: +e.target.value })} onMouseUp={() => c.saveConfig(cfg)} onKeyUp={() => c.saveConfig(cfg)} onTouchEnd={() => c.saveConfig(cfg)} />
        <p className="hint">2 to 4 GB suits most versions. More is not always faster.</p>
      </div>

      <div className="field">
        <label htmlFor="java">Java program</label>
        <input id="java" placeholder="Leave empty to find Java automatically" value={cfg.java_path ?? ""} onChange={(e) => setCfg({ ...cfg, java_path: e.target.value || null })} onBlur={() => c.saveConfig(cfg)} />
        <p className="hint">Modern versions need Java 17 or newer (1.20.5 and up need 21).</p>
      </div>

      <div className="field">
        <label className="check big">
          <input type="checkbox" checked={cfg.perf_boost} onChange={(e) => update({ perf_boost: e.target.checked })} />
          Performance boost and in-game menu (Right Shift)
        </label>
        <p className="hint">
          Frine adds these to supported Minecraft versions and manages them itself: {pack.join(", ")}.
          They are downloaded from Modrinth, checked, and kept outside your game folder.
        </p>
      </div>

      <div className="field">
        <label htmlFor="renderer">Graphics engine</label>
        <select id="renderer" value={cfg.renderer} onChange={(e) => update({ renderer: e.target.value })}>
          <option value="sodium">Sodium (recommended)</option>
          <option value="vulkan-terrain">Sodium + Vulkan terrain (experimental)</option>
          <option value="vulkanmod">VulkanMod (replaces Sodium, experimental)</option>
        </select>
        <p className="hint">
          The Vulkan options need a Vulkan-capable graphics card and are only used when a release exists for the
          Minecraft version. If not, Frine falls back to Sodium and writes a note in the game log.
        </p>
      </div>

      <label className="check big"><input type="checkbox" checked={cfg.optimized_jvm} onChange={(e) => update({ optimized_jvm: e.target.checked })} /> Smoother game: tuned Java settings</label>

      <div className="field">
        <label htmlFor="relay">Voice chat relay</label>
        <input id="relay" placeholder="host:port (for example voice.example.com:24470)" value={cfg.voice_relay ?? ""} onChange={(e) => setCfg({ ...cfg, voice_relay: e.target.value || null })} onBlur={() => c.saveConfig(cfg)} />
        <p className="hint">Voice chat is off in game until a player turns it on. It needs a relay you run (frine-voice-relay).</p>
      </div>

      <label className="check big"><input type="checkbox" checked={cfg.show_snapshots} onChange={(e) => update({ show_snapshots: e.target.checked })} /> Show snapshots on the Play page</label>
      <label className="check big"><input type="checkbox" checked={cfg.close_on_launch} onChange={(e) => update({ close_on_launch: e.target.checked })} /> Hide the launcher while the game runs</label>

      <div className="about">
        <strong>Frine Launcher v{c.snap.version}</strong>
        <span className="muted">Game files live in {c.snap.data_dir}</span>
        <span className="muted">Proprietary software. All rights reserved. Not affiliated with Mojang or Microsoft.</span>
      </div>
    </section>
  );
}
