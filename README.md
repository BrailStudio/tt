# Frine Launcher v0.1.0

A Minecraft launcher built with **Rust + Tauri 2** and a React interface.
Original code and design. No code, art, or UI was carried over from any other launcher.
Proprietary and private: see `LICENSE`.

## What v0.1.0 does
- Accounts: **Premium (Microsoft)**, **Ely.by**, **Offline**
- **3D skin preview** (drag to turn) for your account, any Minecraft or Ely.by player, or a PNG from your computer. Premium accounts can set a new skin.
- Installs and launches **vanilla** Minecraft Java releases and snapshots (client, libraries, assets, natives).
- **Performance boost:** on supported versions the launcher runs the game on Fabric and loads a managed pack
  (Sodium, Lithium, FerriteCore, Entity Culling, More Culling, ImmediatelyFast, ModernFix, Fabric API). They are fetched
  from Modrinth, SHA-512 checked on every launch, stored in `<data>/managed/<version>/` (not in the game's
  mods folder), loaded with `-Dfabric.addMods`, and anything not on the list is deleted. Players get no
  per-mod controls, only one on/off switch in Settings and a read-only list of what is included.
- **In-game menu:** press **Right Shift** in game (mod source in `frine-client/`): 41 modules with per-module
  size, colour, background and style, plus a drag-to-place HUD editor. Built for **Minecraft 1.21.11**
  (the version the launcher selects by default). The menu header shows which FPS-pack mods really loaded.
- **Voice chat:** proximity voice with push-to-talk, in the same mod. Needs a relay you run: `frine-voice-relay/`
  (UDP, about 100 lines of Rust). Set its address in Settings. Unencrypted and unverified in v0.1.0, off by default.
- **Graphics engine (Settings):** Sodium (default), Sodium + a terrain-only Vulkan add-on (AerogelVK), or VulkanMod.
  Vulkan options are experimental, need a Vulkan 1.3 card, and are used only if a release exists for that Minecraft
  version; otherwise Frine falls back to Sodium. There is no custom renderer of our own: writing one is a
  multi-year project, and Sodium (OpenGL) cannot share a renderer with VulkanMod, only with terrain-only add-ons.
  Check each mod's license (VulkanMod, AerogelVK) and that the slugs in `mods.rs` still exist on Modrinth.
- **Smoother game:** tuned Java (G1) flags, on by default, switchable in Settings.
- **Crash helper:** when the game closes badly, the launcher reads the log and says what to fix in plain words.
- Settings: memory, Java path, hide while playing.
- No ads, no cosmetics store, no AI assistant, no telemetry. The only network calls go to Mojang, Microsoft/Xbox, and Ely.by.

## What v0.1.0 does NOT do yet
- No Forge, no user-installed mods, no modpacks. Fabric is used only for the managed pack.
- No automatic Java download. Install Java 17+ (Java 21 for 1.20.5 and newer) or set its path in Settings.
- Very old versions that use "legacy" asset folders are untested.
- Tokens are stored in plain JSON in the data folder. Move them to the OS keychain before you ship.
- No auto-updater and no code signing.

> **Status:** this source was written without being compiled or run. Expect a few compiler
> errors on the first build. Work through them top to bottom.

## Build
Needs Node 18+, Rust (stable), and the [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/).

```bash
npm install
npm run tauri dev        # run
npm run tauri build      # installers in src-tauri/target/release/bundle
```

### Microsoft sign-in (required for Premium accounts)
1. Azure portal -> App registrations -> New registration. Account type: *any organizational directory and personal Microsoft accounts*.
2. Authentication -> **Allow public client flows: Yes**.
3. Copy the *Application (client) ID*.
4. Microsoft must approve your app for the Minecraft API: request it at https://aka.ms/AppRegInfo. Until then you get "Invalid app registration".
5. Build with the ID: `FRINE_MS_CLIENT_ID=<id> npm run tauri build` (PowerShell: `$env:FRINE_MS_CLIENT_ID="<id>"`).

### Ely.by
Works without registration. The launcher downloads the authlib-injector agent on first Ely.by launch and starts the
game with `-javaagent:...=ely.by`. Test this path early; it is the least certain part of this build.

### Performance pack notes
- It is only hidden from the interface. Anyone with file access to their own PC can find the managed folder, and
  the hash check only restores files, it cannot stop a determined user. Treat it as "not exposed", not "secured".
- Sodium is PolyForm Shield 1.0.0. The launcher downloads it unmodified from Modrinth instead of shipping it in
  your installer. Check the license of every project in `src-tauri/src/mods.rs` (`PACK`) before release, credit
  them in your app or site, and send Modrinth a descriptive `User-Agent` with a contact (see `AppState::load`).
- Versions with no Fabric build, or where a mod has no release, just start normally. The reason is written to the game log.
- Build the menu jar first (`frine-client/README.md`) and drop it in `src-tauri/mods/` as `frine-client-1.21.11.jar`, then `npm run tauri build`.
- Whether it really raises FPS depends on the machine. The mods in the pack are the well-known ones for this, but nothing has been measured here: compare FPS with Performance boost on and off.

## Layout
```
src/            React interface (pages/, components/SkinPreview.tsx is the CSS-3D skin viewer)
src-tauri/src/  accounts, microsoft, elyby, skins, versions, install, fabric, mods, launch, commands
frine-client/   Fabric mod: Right Shift menu, 41 modules, voice chat
frine-voice-relay/   UDP relay for voice chat
```

## Licensing notes
Dependencies keep their own licenses (Tauri, React, reqwest, etc. are MIT/Apache-2.0). Run `cargo about` or
`cargo license` and `npx license-checker` before release and list them in `THIRD-PARTY.md`.
"Minecraft" is a trademark of Mojang Synergies AB / Microsoft. This project is not affiliated with them.
