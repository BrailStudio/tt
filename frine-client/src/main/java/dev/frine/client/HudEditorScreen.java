package dev.frine.client;

import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.input.MouseButtonEvent;
import net.minecraft.network.chat.Component;

import java.util.EnumMap;
import java.util.Map;

/** Drag any enabled HUD module to where you want it. */
public final class HudEditorScreen extends Screen {
    private final Screen parent;
    private final Hud hud = FrineClient.hud();
    private final Map<Module, int[]> rects = new EnumMap<>(Module.class);
    private Module dragging;
    private double offX, offY;

    public HudEditorScreen(Screen parent) {
        super(Component.literal("Edit HUD layout"));
        this.parent = parent;
    }

    @Override
    public void render(GuiGraphics g, int mouseX, int mouseY, float delta) {
        g.fill(0, 0, width, height, 0x66000000);
        rects.clear();
        for (Module m : Module.values()) {
            if (!m.hud || !Settings.on(m)) continue;
            int[] size = hud.draw(m, g, minecraft, true);
            Style s = Settings.of(m);
            if (size[0] > 0) {
                rects.put(m, new int[]{s.x, s.y, size[0], size[1]});
                g.renderOutline(s.x - 1, s.y - 1, size[0] + 2, size[1] + 2, m == dragging ? 0xFF43E3A8 : 0x99FFFFFF);
            }
        }
        g.drawCenteredString(font, "Drag a module to move it. Esc to finish.", width / 2, height - 20, 0xFFFFFFFF);
        if (rects.isEmpty()) {
            g.drawCenteredString(font, "No HUD modules are on yet. Turn some on in the menu first.", width / 2, height / 2, 0xFFFFD166);
        }
    }

    @Override
    public boolean mouseClicked(MouseButtonEvent event, boolean doubleClick) {
        if (event.button() == 0) {
            for (var e : rects.entrySet()) {
                int[] r = e.getValue();
                if (event.x() >= r[0] && event.x() <= r[0] + r[2] && event.y() >= r[1] && event.y() <= r[1] + r[3]) {
                    dragging = e.getKey();
                    offX = event.x() - r[0];
                    offY = event.y() - r[1];
                    return true;
                }
            }
        }
        return super.mouseClicked(event, doubleClick);
    }

    @Override
    public boolean mouseDragged(MouseButtonEvent event, double dx, double dy) {
        if (dragging != null) {
            Style s = Settings.of(dragging);
            int[] r = rects.get(dragging);
            int w = r == null ? 0 : r[2], h = r == null ? 0 : r[3];
            s.x = (int) Math.max(0, Math.min(width - w, event.x() - offX));
            s.y = (int) Math.max(0, Math.min(height - h, event.y() - offY));
            return true;
        }
        return super.mouseDragged(event, dx, dy);
    }

    @Override
    public boolean mouseReleased(MouseButtonEvent event) {
        if (dragging != null) {
            dragging = null;
            Settings.save();
            return true;
        }
        return super.mouseReleased(event);
    }

    @Override
    public void onClose() {
        Settings.save();
        minecraft.setScreen(parent);
    }

    @Override
    public boolean isPauseScreen() {
        return false;
    }
}
