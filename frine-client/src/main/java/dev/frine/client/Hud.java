package dev.frine.client;

import dev.frine.client.voice.VoiceChat;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.multiplayer.ServerData;
import net.minecraft.core.BlockPos;
import net.minecraft.util.Mth;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.LightLayer;
import org.lwjgl.glfw.GLFW;

import java.time.LocalTime;
import java.time.format.DateTimeFormatter;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

/** Draws every HUD module. The same code draws the previews in the HUD editor. */
public final class Hud {
    public static final String[] COLOR_NAMES = {"White", "Glacier", "Aurora", "Gold", "Coral", "Violet", "Rainbow"};
    private static final int[] COLORS = {0xFFFFFFFF, 0xFF72D3FF, 0xFF43E3A8, 0xFFFFD166, 0xFFFF7A8A, 0xFFC792EA, 0};

    // ---- live data ----
    private final float[] frameMs = new float[240];
    private int frameIdx;
    private long lastFrame = System.nanoTime();
    private long statWindow = System.nanoTime();
    private int framesInWindow, fps, minFps, maxFps;
    private float minMsWindow = 1e9f, maxMsWindow = 0;
    private float avgMs;
    private int low1Fps;
    private long lastStats;

    private final ArrayDeque<Long> leftClicks = new ArrayDeque<>();
    private final ArrayDeque<Long> rightClicks = new ArrayDeque<>();
    private boolean leftWas, rightWas;

    private double lastX, lastZ, speed;
    public volatile double lastReach = -1;
    public long sessionStart = System.currentTimeMillis();
    private BlockPos deathPos;
    private boolean wasDead;

    public int fps() { return fps; }

    // ---------- updates ----------
    public void tick(Minecraft mc) {
        if (mc.player == null) return;
        double dx = mc.player.getX() - lastX, dz = mc.player.getZ() - lastZ;
        speed = Math.sqrt(dx * dx + dz * dz) * 20.0;
        lastX = mc.player.getX();
        lastZ = mc.player.getZ();
        boolean dead = mc.player.isDeadOrDying();
        if (dead && !wasDead) deathPos = mc.player.blockPosition();
        wasDead = dead;
    }

    private void sampleFrame() {
        long now = System.nanoTime();
        float ms = (now - lastFrame) / 1_000_000f;
        lastFrame = now;
        frameMs[frameIdx++ % frameMs.length] = ms;
        framesInWindow++;
        minMsWindow = Math.min(minMsWindow, ms);
        maxMsWindow = Math.max(maxMsWindow, ms);
        if (now - statWindow >= 1_000_000_000L) {
            fps = framesInWindow;
            maxFps = (int) (1000f / Math.max(0.1f, minMsWindow));
            minFps = (int) (1000f / Math.max(0.1f, maxMsWindow));
            framesInWindow = 0;
            minMsWindow = 1e9f;
            maxMsWindow = 0;
            statWindow = now;
        }
        if (now - lastStats > 250_000_000L) {
            lastStats = now;
            float[] copy = Arrays.copyOf(frameMs, frameMs.length);
            float sum = 0;
            for (float f : copy) sum += f;
            avgMs = sum / copy.length;
            Arrays.sort(copy);
            float p99 = copy[(int) (copy.length * 0.99) - 1];
            low1Fps = (int) (1000f / Math.max(0.1f, p99));
        }
    }

    // CPS is sampled each frame so quick clicking is not lost between game ticks.
    private void sampleClicks(Minecraft mc) {
        long win = mc.getWindow().handle();
        boolean l = GLFW.glfwGetMouseButton(win, GLFW.GLFW_MOUSE_BUTTON_LEFT) == GLFW.GLFW_PRESS;
        boolean r = GLFW.glfwGetMouseButton(win, GLFW.GLFW_MOUSE_BUTTON_RIGHT) == GLFW.GLFW_PRESS;
        long ms = System.currentTimeMillis();
        if (l && !leftWas) leftClicks.add(ms);
        if (r && !rightWas) rightClicks.add(ms);
        leftWas = l;
        rightWas = r;
    }

    private static int cps(ArrayDeque<Long> q) {
        long cutoff = System.currentTimeMillis() - 1000;
        while (!q.isEmpty() && q.peekFirst() < cutoff) q.pollFirst();
        return q.size();
    }

    // ---------- drawing ----------
    /** Called once per frame from the HUD element. */
    public void render(GuiGraphics g) {
        Minecraft mc = Minecraft.getInstance();
        sampleFrame();
        sampleClicks(mc);
        if (mc.player == null || mc.options.hideGui || mc.screen != null) return;
        for (Module m : Module.values()) {
            if (m.hud && Settings.on(m)) draw(m, g, mc, false);
        }
    }

    /** Draws one module and returns its on-screen {width, height}. */
    public int[] draw(Module m, GuiGraphics g, Minecraft mc, boolean preview) {
        Style s = Settings.of(m);
        switch (m) {
            case KEYSTROKES: return drawKeys(g, mc, s);
            case ARMOR: return drawArmor(g, mc, s, preview);
            case HELD_ITEM: return drawHeld(g, mc, s, preview);
            case FPS_GRAPH: return drawGraph(g, s);
            default: break;
        }
        List<String> lines = lines(m, mc, s, preview);
        if (lines.isEmpty()) return new int[]{0, 0};
        int w = 0;
        for (String l : lines) w = Math.max(w, mc.font.width(l));
        w += 8;
        int h = lines.size() * 10 + 4;
        begin(g, s);
        if (s.bg) g.fill(0, 0, w, h, 0x80000000);
        int color = color(s);
        for (int i = 0; i < lines.size(); i++) g.drawString(mc.font, lines.get(i), 4, 3 + i * 10, color, s.shadow);
        end(g);
        return new int[]{Math.round(w * s.scale), Math.round(h * s.scale)};
    }

    private static void begin(GuiGraphics g, Style s) {
        g.pose().pushMatrix();
        g.pose().translate((float) s.x, (float) s.y);
        g.pose().scale(s.scale, s.scale);
    }

    private static void end(GuiGraphics g) {
        g.pose().popMatrix();
    }

    private static int color(Style s) {
        int i = Mth.clamp(s.color, 0, COLORS.length - 1);
        if (COLORS[i] != 0) return COLORS[i];
        return 0xFF000000 | Mth.hsvToRgb((System.currentTimeMillis() % 4000) / 4000f, 0.55f, 1f);
    }

    private List<String> lines(Module m, Minecraft mc, Style s, boolean preview) {
        List<String> out = new ArrayList<>();
        var p = mc.player;
        var lv = mc.level;
        if (p == null || lv == null) return out;
        BlockPos pos = p.blockPosition();
        switch (m) {
            case FPS -> out.add(s.opt == 1 ? fps + " FPS  (" + minFps + " - " + maxFps + ")" : fps + " FPS");
            case FRAMETIME -> out.add(String.format("%.1f ms   1%% low %d FPS", avgMs, low1Fps));
            case CPS -> out.add(cps(leftClicks) + " | " + cps(rightClicks) + " CPS");
            case PING -> {
                var conn = mc.getConnection();
                var info = conn == null ? null : conn.getPlayerInfo(p.getUUID());
                out.add(info == null ? "Ping -" : info.getLatency() + " ms");
            }
            case COORDS -> out.add(s.opt == 1
                ? String.format("XYZ %.1f / %.1f / %.1f", p.getX(), p.getY(), p.getZ())
                : String.format("XYZ %.0f / %.0f / %.0f", p.getX(), p.getY(), p.getZ()));
            case CHUNK -> out.add("Chunk " + (pos.getX() >> 4) + ", " + (pos.getZ() >> 4));
            case NETHER_COORDS -> {
                if (lv.dimension() == Level.NETHER) out.add("Overworld " + pos.getX() * 8 + ", " + pos.getZ() * 8);
                else if (lv.dimension() == Level.OVERWORLD) out.add("Nether " + Math.floorDiv(pos.getX(), 8) + ", " + Math.floorDiv(pos.getZ(), 8));
                else out.add("No nether conversion here");
            }
            case DIRECTION -> out.add(p.getDirection().getName() + "  " + Math.round(Mth.wrapDegrees(p.getYRot())) + "\u00b0");
            case SPEED -> out.add(s.opt == 1 ? String.format("%.1f km/h", speed * 3.6) : String.format("%.1f blocks/s", speed));
            case CLOCK -> out.add(LocalTime.now().format(DateTimeFormatter.ofPattern(s.opt == 1 ? "hh:mm a" : "HH:mm")));
            case SESSION -> {
                long sec = (System.currentTimeMillis() - sessionStart) / 1000;
                out.add(String.format("Playing %d:%02d:%02d", sec / 3600, (sec / 60) % 60, sec % 60));
            }
            case DAY -> {
                long t = lv.getDayTime();
                long tod = t % 24000;
                out.add(String.format("Day %d, %02d:%02d", t / 24000 + 1, (tod / 1000 + 6) % 24, (tod % 1000) * 60 / 1000));
            }
            case MEMORY -> {
                Runtime rt = Runtime.getRuntime();
                out.add((rt.totalMemory() - rt.freeMemory()) / 1_048_576 + " / " + rt.maxMemory() / 1_048_576 + " MB");
            }
            case SYSTEM -> out.add("Java " + Runtime.version().feature() + ", " + Runtime.getRuntime().availableProcessors() + " cores");
            case LIGHT -> out.add("Light block " + lv.getBrightness(LightLayer.BLOCK, pos) + "  sky " + lv.getBrightness(LightLayer.SKY, pos));
            case SERVER -> {
                ServerData sd = mc.getCurrentServer();
                out.add(sd == null ? "Singleplayer" : sd.ip);
            }
            case PLAYERS -> {
                var conn = mc.getConnection();
                out.add((conn == null ? 1 : conn.getOnlinePlayers().size()) + " players online");
            }
            case HEALTH -> {
                float abs = p.getAbsorptionAmount();
                out.add(String.format("%.1f HP", p.getHealth()) + (abs > 0 ? String.format(" +%.1f", abs) : ""));
            }
            case HUNGER -> out.add("Food " + p.getFoodData().getFoodLevel() + "  saturation " + String.format("%.1f", p.getFoodData().getSaturationLevel()));
            case XP -> out.add("Level " + p.experienceLevel + String.format("  (%.0f%%)", p.experienceProgress * 100));
            case REACH -> out.add(lastReach < 0 ? "Reach -" : String.format("Reach %.2f", lastReach));
            case DEATH_POINT -> {
                if (deathPos != null) out.add("Died at " + deathPos.getX() + " " + deathPos.getY() + " " + deathPos.getZ());
                else if (preview) out.add("Died at 0 64 0");
            }
            case ITEM_COUNTER -> {
                int totems = 0, arrows = 0, apples = 0, pearls = 0;
                for (int i = 0; i < p.getInventory().getContainerSize(); i++) {
                    ItemStack st = p.getInventory().getItem(i);
                    if (st.is(Items.TOTEM_OF_UNDYING)) totems += st.getCount();
                    else if (st.is(Items.ARROW)) arrows += st.getCount();
                    else if (st.is(Items.GOLDEN_APPLE)) apples += st.getCount();
                    else if (st.is(Items.ENDER_PEARL)) pearls += st.getCount();
                }
                if (totems > 0 || preview) out.add("Totems " + totems);
                if (arrows > 0 || preview) out.add("Arrows " + arrows);
                if (apples > 0 || preview) out.add("Golden apples " + apples);
                if (pearls > 0 || preview) out.add("Ender pearls " + pearls);
            }
            case POTIONS -> {
                for (MobEffectInstance e : p.getActiveEffects()) {
                    int sec = e.getDuration() / 20;
                    String time = e.getDuration() < 0 ? "inf" : sec / 60 + ":" + String.format("%02d", sec % 60);
                    out.add(e.getEffect().value().getDisplayName().getString() + " " + (e.getAmplifier() + 1) + "  " + time);
                }
                if (out.isEmpty() && preview) out.add("Speed 2  0:30");
            }
            case VOICE_STATUS -> out.add(VoiceChat.get().statusLine());
            case VOICE_SPEAKERS -> {
                out.addAll(VoiceChat.get().speakingNames(mc));
                if (out.isEmpty() && preview) out.add("Someone is speaking");
            }
            default -> { }
        }
        return out;
    }

    private int[] drawKeys(GuiGraphics g, Minecraft mc, Style s) {
        int k = 20, gap = 2;
        boolean jump = s.opt == 1;
        int w = 3 * k + 2 * gap;
        int h = 2 * k + gap + k + gap + (jump ? 12 : 0);
        begin(g, s);
        key(g, mc, s, "W", mc.options.keyUp.isDown(), k + gap, 0, k, k);
        key(g, mc, s, "A", mc.options.keyLeft.isDown(), 0, k + gap, k, k);
        key(g, mc, s, "S", mc.options.keyDown.isDown(), k + gap, k + gap, k, k);
        key(g, mc, s, "D", mc.options.keyRight.isDown(), 2 * (k + gap), k + gap, k, k);
        int half = (w - gap) / 2;
        key(g, mc, s, "LMB", mc.options.keyAttack.isDown(), 0, 2 * (k + gap), half, k);
        key(g, mc, s, "RMB", mc.options.keyUse.isDown(), half + gap, 2 * (k + gap), w - half - gap, k);
        if (jump) key(g, mc, s, "", mc.options.keyJump.isDown(), 0, 3 * (k + gap), w, 10);
        end(g);
        return new int[]{Math.round(w * s.scale), Math.round(h * s.scale)};
    }

    private void key(GuiGraphics g, Minecraft mc, Style s, String label, boolean down, int x, int y, int w, int h) {
        if (s.bg || down) g.fill(x, y, x + w, y + h, down ? 0xB0FFFFFF : 0x80000000);
        if (label.isEmpty()) return;
        g.drawString(mc.font, label, x + (w - mc.font.width(label)) / 2, y + (h - 8) / 2, down ? 0xFF000000 : color(s), s.shadow && !down);
    }

    private int[] drawArmor(GuiGraphics g, Minecraft mc, Style s, boolean preview) {
        EquipmentSlot[] slots = {EquipmentSlot.HEAD, EquipmentSlot.CHEST, EquipmentSlot.LEGS, EquipmentSlot.FEET};
        begin(g, s);
        int y = 0, w = 40;
        for (EquipmentSlot sl : slots) {
            ItemStack st = mc.player == null ? ItemStack.EMPTY : mc.player.getItemBySlot(sl);
            if (st.isEmpty() && !preview) continue;
            if (s.bg) g.fill(0, y, 64, y + 18, 0x80000000);
            if (!st.isEmpty()) {
                g.renderItem(st, 1, y + 1);
                if (st.isDamageableItem()) {
                    String d = String.valueOf(st.getMaxDamage() - st.getDamageValue());
                    g.drawString(mc.font, d, 22, y + 5, color(s), s.shadow);
                    w = 64;
                }
            }
            y += 18;
        }
        end(g);
        return new int[]{Math.round(64 * s.scale), Math.round(y * s.scale)};
    }

    private int[] drawHeld(GuiGraphics g, Minecraft mc, Style s, boolean preview) {
        ItemStack st = mc.player == null ? ItemStack.EMPTY : mc.player.getMainHandItem();
        if (st.isEmpty() && !preview) return new int[]{0, 0};
        String text = st.isEmpty() ? "-" : st.isDamageableItem()
            ? (st.getMaxDamage() - st.getDamageValue()) + " / " + st.getMaxDamage()
            : "x" + st.getCount();
        int w = 24 + mc.font.width(text) + 6;
        begin(g, s);
        if (s.bg) g.fill(0, 0, w, 18, 0x80000000);
        if (!st.isEmpty()) g.renderItem(st, 1, 1);
        g.drawString(mc.font, text, 22, 5, color(s), s.shadow);
        end(g);
        return new int[]{Math.round(w * s.scale), Math.round(18 * s.scale)};
    }

    private int[] drawGraph(GuiGraphics g, Style s) {
        int w = 120, h = 40;
        begin(g, s);
        if (s.bg) g.fill(0, 0, w, h, 0x80000000);
        for (int i = 0; i < w; i++) {
            float ms = frameMs[(frameIdx + frameMs.length - w + i) % frameMs.length];
            int bar = Mth.clamp((int) (ms / 40f * h), 1, h);
            int col = ms < 8.4f ? 0xFF43E3A8 : ms < 16.7f ? 0xFFFFD166 : 0xFFFF7A8A;
            g.fill(i, h - bar, i + 1, h, col);
        }
        end(g);
        return new int[]{Math.round(w * s.scale), Math.round(h * s.scale)};
    }
}
