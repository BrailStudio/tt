# Frine Client (in-game mod), v0.1.0

Fabric client mod for **Minecraft 1.21.11**, shipped inside Frine Launcher. Original code.
Press **Right Shift** in game to open the menu.

## 41 modules
- **Info (21):** FPS counter, frame time and 1% lows, frame time graph, clicks per second, ping, coordinates, chunk position,
  nether/overworld coordinates, direction, speed, real-time clock, session timer, world day and time, memory use,
  system info, light level, server address, players online, health, hunger and saturation, experience level
- **Items (7):** keystrokes, armor status, held item, item counter, potion effects, reach display, last death point
- **Gameplay (3):** toggle sprint, zoom (hold C), steady field of view
- **Performance (8):** save power in background, auto render distance, fewer particles, shorter entity distance, cheaper biome blending, hide clouds, hide entity shadows, flat lighting (these work next to Sodium)
- **Voice (2):** voice chat status, who is speaking
- **Voice chat:** proximity voice (Opus), push-to-talk (hold V) or open mic, volume sliders, mute and deafen. Off until turned on.

## Customization
Every HUD module has its own size, colour (incl. rainbow), background, text shadow and module-specific style.
"Edit HUD layout" lets you drag modules anywhere. Everything is saved to `config/frine-client.json`.
Option-based modules put the player's original settings back when switched off and when the game closes.

Left out on purpose: fullbright, X-ray, auto-clickers and other things servers ban.

## Build (JDK 21)
1. Get exact tool versions from https://fabricmc.net/develop/template for 1.21.11. If my `build.gradle`
   complains, generate that template and copy `src/` into it. Keep the Concentus dependency.
2. `gradle wrapper` once, then `./gradlew build`
3. `cp build/libs/frine-client-0.1.0.jar ../src-tauri/mods/frine-client-1.21.11.jar`

## Not compiled yet
Written against Mojang's official names for 1.21.11 (`Identifier`, `HudElementRegistry`, `KeyMapping.Category`,
`KeyEvent` / `MouseButtonEvent` screens). It has never been compiled here. Likeliest first-build fixes:
`Window.handle()`, `GuiGraphics.pose()` matrix calls, `Concentus` Maven coordinates, and package names under
`net.minecraft.client.input`.
