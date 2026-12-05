import { useEffect, useState } from "react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { api, errText, on, type DeviceCode, type Kind } from "../api";
import type { Ctx } from "../App";

const LABEL: Record<Kind, string> = { microsoft: "Premium", elyby: "Ely.by", offline: "Offline" };

export default function AccountsPage({ c }: { c: Ctx }) {
  const [tab, setTab] = useState<Kind>("microsoft");
  const [code, setCode] = useState<DeviceCode | null>(null);
  const [busy, setBusy] = useState(false);
  const [user, setUser] = useState("");
  const [pass, setPass] = useState("");
  const [nick, setNick] = useState("");

  useEffect(() => {
    const sub = on<DeviceCode>("ms-device-code", setCode);
    return () => { sub.then((u) => u()); };
  }, []);

  const run = async (job: () => Promise<unknown>) => {
    setBusy(true);
    try { await job(); await c.refresh(); } catch (e) { c.notify(errText(e)); }
    setBusy(false);
    setCode(null);
  };

  return (
    <section className="page">
      <h1>Accounts</h1>

      <ul className="alist">
        {c.snap.accounts.length === 0 && <li className="empty">No accounts yet. Add one below.</li>}
        {c.snap.accounts.map((a) => (
          <li key={a.id} className={a.id === c.active?.id ? "on" : ""}>
            <div>
              <strong>{a.name}</strong>
              <span className={"badge " + a.kind}>{LABEL[a.kind]}</span>
            </div>
            <div className="row">
              {a.id !== c.active?.id && <button className="ghost" onClick={() => run(() => api.selectAccount(a.id))}>Use</button>}
              <button className="ghost danger" onClick={() => run(() => api.removeAccount(a.id))}>Remove</button>
            </div>
          </li>
        ))}
      </ul>

      <div className="add">
        <div className="seg" role="tablist">
          {(["microsoft", "elyby", "offline"] as Kind[]).map((k) => (
            <button key={k} role="tab" aria-selected={tab === k} className={tab === k ? "on" : ""} onClick={() => setTab(k)}>{LABEL[k]}</button>
          ))}
        </div>

        {tab === "microsoft" && (
          <div className="addbody">
            <p>Sign in with the Microsoft account that owns Minecraft: Java Edition. You finish in your browser.</p>
            {code ? (
              <div className="codebox">
                <span>Enter this code at {code.verification_uri.replace("https://", "")}</span>
                <strong className="code">{code.user_code}</strong>
                <button className="solid" onClick={() => openUrl(code.verification_uri)}>Open sign-in page</button>
                <span className="muted">Waiting for you to finish…</span>
              </div>
            ) : (
              <button className="solid" disabled={busy} onClick={() => run(() => api.microsoftLogin())}>Sign in with Microsoft</button>
            )}
          </div>
        )}

        {tab === "elyby" && (
          <div className="addbody">
            <p>Use your Ely.by username or email. With two-factor sign-in, type your password, a colon, then the code.</p>
            <input placeholder="Username or email" value={user} onChange={(e) => setUser(e.target.value)} autoComplete="username" />
            <input placeholder="Password" type="password" value={pass} onChange={(e) => setPass(e.target.value)} autoComplete="current-password" />
            <button className="solid" disabled={busy || !user || !pass} onClick={() => run(async () => { await api.elybyLogin(user, pass); setPass(""); })}>Sign in to Ely.by</button>
          </div>
        )}

        {tab === "offline" && (
          <div className="addbody">
            <p>Play without signing in. Online servers that check accounts will not let you join.</p>
            <input placeholder="Nickname" maxLength={16} value={nick} onChange={(e) => setNick(e.target.value)} onKeyDown={(e) => e.key === "Enter" && nick && run(async () => { await api.addOffline(nick); setNick(""); })} />
            <button className="solid" disabled={busy || nick.trim().length < 3} onClick={() => run(async () => { await api.addOffline(nick); setNick(""); })}>Add offline account</button>
          </div>
        )}
      </div>
    </section>
  );
}
