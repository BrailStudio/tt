package dev.frine.client;

import net.minecraft.client.Minecraft;
import net.minecraft.client.CloudStatus;
import net.minecraft.client.OptionInstance;
import net.minecraft.client.ParticleStatus;

import java.util.EnumMap;
import java.util.Map;

/**
 * Modules that change game options rather than draw something. Each one remembers the player's
 * original value and puts it back when the module is switched off or the game closes, so the
 * player's own options.txt is never left changed.
 */
public final class Features {
    private final Map<Module, Runnable> undo = new EnumMap<>(Module.class);
    private int autoTick;
    private int autoBase = -1;

    private <T> void force(Module m, OptionInstance<T> opt, T value) {
        if (!undo.containsKey(m)) {
            T old = opt.get();
            undo.put(m, () -> opt.set(old));
        }
        if (!opt.get().equals(value)) opt.set(value);
    }

    private void release(Module m) {
        Runnable r = undo.remove(m);
        if (r != null) r.run();
    }

    public void releaseAll() {
        for (Module m : Module.values()) release(m);
        autoBase = -1;
    }

    public void tick(Minecraft mc, int fps, boolean zoomHeld) {
        var o = mc.options;
        if (o == null || mc.player == null) return;

        // simple option-forcing modules
        if (Settings.on(Module.TOGGLE_SPRINT)) force(Module.TOGGLE_SPRINT, o.toggleSprint(), true);
        else release(Module.TOGGLE_SPRINT);

        if (Settings.on(Module.NO_FOV_EFFECTS)) force(Module.NO_FOV_EFFECTS, o.fovEffectScale(), 0.0);
        else release(Module.NO_FOV_EFFECTS);

        if (Settings.on(Module.REDUCED_PARTICLES)) {
            force(Module.REDUCED_PARTICLES, o.particles(), Settings.of(Module.REDUCED_PARTICLES).opt == 1 ? ParticleStatus.DECREASED : ParticleStatus.MINIMAL);
        } else release(Module.REDUCED_PARTICLES);

        if (Settings.on(Module.ENTITY_DISTANCE)) {
            force(Module.ENTITY_DISTANCE, o.entityDistanceScaling(), Settings.of(Module.ENTITY_DISTANCE).opt == 1 ? 0.75 : 0.5);
        } else release(Module.ENTITY_DISTANCE);

        if (Settings.on(Module.LOW_BLEND)) force(Module.LOW_BLEND, o.biomeBlendRadius(), 1);
        else release(Module.LOW_BLEND);

        // render options. Sodium reads these same options, so they work with or without it.
        if (Settings.on(Module.NO_CLOUDS)) force(Module.NO_CLOUDS, o.cloudStatus(), CloudStatus.OFF);
        else release(Module.NO_CLOUDS);

        if (Settings.on(Module.NO_ENTITY_SHADOWS)) force(Module.NO_ENTITY_SHADOWS, o.entityShadows(), false);
        else release(Module.NO_ENTITY_SHADOWS);

        if (Settings.on(Module.FLAT_LIGHTING)) force(Module.FLAT_LIGHTING, o.ambientOcclusion(), false);
        else release(Module.FLAT_LIGHTING);

        // zoom: only while the key is held and no screen is open
        if (Settings.on(Module.ZOOM) && zoomHeld && mc.screen == null) {
            int[] fov = {30, 45, 60};
            force(Module.ZOOM, o.fov(), fov[Math.min(2, Settings.of(Module.ZOOM).opt)]);
        } else release(Module.ZOOM);

        // lower the frame cap while the window is in the background
        if (Settings.on(Module.DYNAMIC_FPS) && !mc.isWindowActive()) {
            int[] cap = {15, 30, 60};
            force(Module.DYNAMIC_FPS, o.framerateLimit(), cap[Math.min(2, Settings.of(Module.DYNAMIC_FPS).opt)]);
        } else release(Module.DYNAMIC_FPS);

        autoRenderDistance(mc, fps);
    }

    /** Every ~5 seconds: step render distance down if FPS is under target, back up if there is plenty of room. */
    private void autoRenderDistance(Minecraft mc, int fps) {
        var rd = mc.options.renderDistance();
        if (!Settings.on(Module.AUTO_RENDER)) {
            release(Module.AUTO_RENDER);
            autoBase = -1;
            return;
        }
        if (!undo.containsKey(Module.AUTO_RENDER)) {
            int old = rd.get();
            undo.put(Module.AUTO_RENDER, () -> rd.set(old));
            autoBase = old;
        }
        if (++autoTick < 100 || fps == 0 || !mc.isWindowActive()) return;
        autoTick = 0;
        int[] targets = {30, 60, 90};
        int target = targets[Math.min(2, Settings.of(Module.AUTO_RENDER).opt)];
        int cur = rd.get();
        if (fps < target && cur > 6) rd.set(cur - 1);
        else if (fps > target * 1.6 && cur < autoBase) rd.set(cur + 1);
    }
}
