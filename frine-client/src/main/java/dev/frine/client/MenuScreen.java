package dev.frine.client;

import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.input.KeyEvent;
import net.minecraft.network.chat.Component;
import org.lwjgl.glfw.GLFW;

import java.util.ArrayList;
import java.util.List;

/** The Right Shift menu: tabs by category, one toggle and one settings button per module. */
public final class MenuScreen extends Screen {
    private static final int COLS = 2, ROWS = 6, TOGGLE_W = 128, GEAR_W = 36, BTN_H = 20, GAP = 4;
    private static Module.Category lastCategory = Module.Category.INFO;
    private static int lastPage = 0;

    private Module.Category category = lastCategory;
    private int page = lastPage;

    public MenuScreen() {
        super(Component.literal("Frine Client"));
    }

    @Override
    protected void init() {
        lastCategory = category;
        lastPage = page;

        // category tabs
        Module.Category[] cats = Module.Category.values();
        int tabW = 80, tabsW = cats.length * tabW + (cats.length - 1) * GAP;
        int tx = (width - tabsW) / 2;
        for (int i = 0; i < cats.length; i++) {
            Module.Category c = cats[i];
            Button b = Button.builder(Component.literal(c.label), btn -> {
                category = c;
                page = 0;
                rebuildWidgets();
            }).bounds(tx + i * (tabW + GAP), 38, tabW, BTN_H).build();
            b.active = c != category;
            addRenderableWidget(b);
        }

        // modules of this category, paged
        List<Module> mods = new ArrayList<>();
        for (Module m : Module.values()) if (m.category == category) mods.add(m);
        int perPage = COLS * ROWS;
        int pages = Math.max(1, (mods.size() + perPage - 1) / perPage);
        page = Math.min(page, pages - 1);

        int colW = TOGGLE_W + GEAR_W + GAP;
        int gridW = COLS * colW + (COLS - 1) * 10;
        int left = (width - gridW) / 2;
        int top = 68;
        for (int i = 0; i < perPage; i++) {
            int idx = page * perPage + i;
            if (idx >= mods.size()) break;
            Module m = mods.get(idx);
            int x = left + (i % COLS) * (colW + 10);
            int y = top + (i / COLS) * (BTN_H + GAP);
            addRenderableWidget(Button.builder(label(m), btn -> {
                Settings.toggle(m);
                btn.setMessage(label(m));
            }).bounds(x, y, TOGGLE_W, BTN_H).build());
            addRenderableWidget(Button.builder(Component.literal("Edit"), btn -> minecraft.setScreen(new ModuleScreen(this, m)))
                .bounds(x + TOGGLE_W + GAP, y, GEAR_W, BTN_H).build());
        }

        int footerY = top + ROWS * (BTN_H + GAP) + 6;
        if (pages > 1) {
            Button prev = Button.builder(Component.literal("<"), b -> { page--; rebuildWidgets(); })
                .bounds(left, footerY, 24, BTN_H).build();
            prev.active = page > 0;
            Button next = Button.builder(Component.literal(">"), b -> { page++; rebuildWidgets(); })
                .bounds(left + gridW - 24, footerY, 24, BTN_H).build();
            next.active = page < pages - 1;
            addRenderableWidget(prev);
            addRenderableWidget(next);
        }
        int fx = (width - 3 * 110 - 2 * GAP) / 2;
        addRenderableWidget(Button.builder(Component.literal("Edit HUD layout"), b -> minecraft.setScreen(new HudEditorScreen(this)))
            .bounds(fx, footerY + 26, 110, BTN_H).build());
        addRenderableWidget(Button.builder(Component.literal("Voice chat"), b -> minecraft.setScreen(new VoiceScreen(this)))
            .bounds(fx + 110 + GAP, footerY + 26, 110, BTN_H).build());
        addRenderableWidget(Button.builder(Component.literal("Done"), b -> onClose())
            .bounds(fx + 2 * (110 + GAP), footerY + 26, 110, BTN_H).build());
    }

    private static Component label(Module m) {
        return Component.literal(m.label + (Settings.on(m) ? ": On" : ": Off"));
    }

    @Override
    public void render(GuiGraphics g, int mouseX, int mouseY, float delta) {
        super.render(g, mouseX, mouseY, delta);
        g.drawCenteredString(font, title, width / 2, 12, 0xFFFFFFFF);
        g.drawCenteredString(font, boostLine(), width / 2, 24, 0xFFAAAAAA);
    }

    /** Shows what is really loaded, so the player can see the FPS pack is working. */
    private Component boostLine() {
        String[][] pack = {{"sodium", "Sodium"}, {"lithium", "Lithium"}, {"ferritecore", "FerriteCore"},
            {"entityculling", "Entity Culling"}, {"moreculling", "More Culling"}, {"immediatelyfast", "ImmediatelyFast"}, {"modernfix", "ModernFix"},
            {"vulkanmod", "VulkanMod"}};
        StringBuilder sb = new StringBuilder("FPS pack: ");
        int on = 0;
        for (String[] p : pack) {
            if (FabricLoader.getInstance().isModLoaded(p[0])) { on++; sb.append(p[1]).append(" ok  "); }
        }
        if (on == 0) sb.append("not loaded (turn on Performance boost in the launcher)");
        return Component.literal(sb.toString().trim());
    }

    @Override
    public boolean keyPressed(KeyEvent event) {
        if (event.key() == GLFW.GLFW_KEY_RIGHT_SHIFT) {
            onClose();
            return true;
        }
        return super.keyPressed(event);
    }

    @Override
    public void onClose() {
        Settings.save();
        super.onClose();
    }

    @Override
    public boolean isPauseScreen() {
        return false;
    }
}
