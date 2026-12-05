import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type Kind = "microsoft" | "elyby" | "offline";

export interface Account { id: string; kind: Kind; name: string; uuid: string }
export interface Config {
  max_ram_mb: number;
  java_path: string | null;
  close_on_launch: boolean;
  show_snapshots: boolean;
  perf_boost: boolean;
  optimized_jvm: boolean;
  renderer: string;
  voice_relay: string | null;
  last_version: string | null;
}
export interface Snapshot {
  config: Config;
  accounts: Account[];
  active: string | null;
  data_dir: string;
  version: string;
}
export interface VersionInfo { id: string; type: string; releaseTime: string; installed: boolean }
export interface Skin { data_url: string; slim: boolean }
export interface DeviceCode { user_code: string; verification_uri: string; expires_in: number }
export interface Progress { stage: string; done: number; total: number }

export const api = {
  state: () => invoke<Snapshot>("get_state"),
  setConfig: (config: Config) => invoke<Config>("set_config", { config }),
  addOffline: (name: string) => invoke<Account>("add_offline", { name }),
  elybyLogin: (username: string, password: string) => invoke<Account>("elyby_login", { username, password }),
  microsoftLogin: () => invoke<Account>("microsoft_login"),
  selectAccount: (id: string) => invoke<void>("select_account", { id }),
  removeAccount: (id: string) => invoke<void>("remove_account", { id }),
  accountSkin: (id: string) => invoke<Skin | null>("account_skin", { id }),
  lookupSkin: (provider: "mojang" | "elyby", name: string) => invoke<Skin>("lookup_skin", { provider, name }),
  skinFromFile: (path: string, slim: boolean) => invoke<Skin>("skin_from_file", { path, slim }),
  uploadSkin: (id: string, path: string, slim: boolean) => invoke<void>("upload_skin", { id, path, slim }),
  versions: () => invoke<VersionInfo[]>("list_versions"),
  perfPack: () => invoke<string[]>("perf_pack_info"),
  launch: (versionId: string) => invoke<void>("launch_game", { versionId }),
};

export function on<T>(event: string, cb: (payload: T) => void): Promise<UnlistenFn> {
  return listen<T>(event, (e) => cb(e.payload));
}

export const errText = (e: unknown) => (typeof e === "string" ? e : e instanceof Error ? e.message : "Something went wrong.");
