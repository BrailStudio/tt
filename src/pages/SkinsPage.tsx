import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { api, errText, type Skin } from "../api";
import type { Ctx } from "../App";
import SkinPreview from "../components/SkinPreview";

export default function SkinsPage({ c }: { c: Ctx }) {
  const [provider, setProvider] = useState<"mojang" | "elyby">("mojang");
  const [name, setName] = useState("");
  const [shown, setShown] = useState<Skin | null>(null);
  const [file, setFile] = useState<string | null>(null);
  const [slim, setSlim] = useState(false);
  const [busy, setBusy] = useState(false);

  const view = shown ?? c.skin;
  const premium = c.active?.kind === "microsoft";

  const lookup = async () => {
    setBusy(true);
    try {
      setShown(await api.lookupSkin(provider, name));
      setFile(null);
    } catch (e) { c.notify(errText(e)); }
    setBusy(false);
  };

  const pick = async () => {
    const path = await open({ multiple: false, filters: [{ name: "Skin image", extensions: ["png"] }] });
    if (typeof path !== "string") return;
    try {
      setShown(await api.skinFromFile(path, slim));
      setFile(path);
    } catch (e) { c.notify(errText(e)); }
  };

  const toggleSlim = async (v: boolean) => {
    setSlim(v);
    if (file) setShown(await api.skinFromFile(file, v).catch(() => shown));
  };

  const apply = async () => {
    if (!c.active || !file) return;
    setBusy(true);
    try {
      await api.uploadSkin(c.active.id, file, slim);
      c.notify("Skin changed. It can take a minute to show up in game.");
      setShown(null);
      setFile(null);
      await c.refresh();
    } catch (e) { c.notify(errText(e)); }
    setBusy(false);
  };

  return (
    <section className="page skins">
      <div className="skins-controls">
        <h1>Skins</h1>

        <div className="field">
          <label>Look up a player</label>
          <div className="seg small">
            <button className={provider === "mojang" ? "on" : ""} onClick={() => setProvider("mojang")}>Minecraft</button>
            <button className={provider === "elyby" ? "on" : ""} onClick={() => setProvider("elyby")}>Ely.by</button>
          </div>
          <div className="row">
            <input value={name} placeholder="Player name" maxLength={16} onChange={(e) => setName(e.target.value)} onKeyDown={(e) => e.key === "Enter" && lookup()} />
            <button className="solid" disabled={busy || !name.trim()} onClick={lookup}>Preview</button>
          </div>
        </div>

        <div className="field">
          <label>Try a PNG from your computer</label>
          <div className="row">
            <button className="ghost" onClick={pick}>Choose file</button>
            <label className="check"><input type="checkbox" checked={slim} onChange={(e) => toggleSlim(e.target.checked)} /> Slim arms</label>
          </div>
          {file && (
            premium ? (
              <button className="solid wide" disabled={busy} onClick={apply}>Set as {c.active?.name}'s skin</button>
            ) : (
              <p className="hint">Preview only. Skins can be changed in game for premium accounts. Ely.by skins are set on ely.by.</p>
            )
          )}
        </div>

        {shown && <button className="link" onClick={() => { setShown(null); setFile(null); }}>Back to my skin</button>}
      </div>

      <div className="skins-view">
        <div className="floor" />
        <SkinPreview src={view?.data_url} slim={view?.slim} scale={11} />
        <p className="drag-hint">{shown ? "Preview" : c.active ? c.active.name : "Default skin"}</p>
      </div>
    </section>
  );
}
