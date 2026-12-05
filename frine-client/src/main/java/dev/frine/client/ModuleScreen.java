package dev.frine.client;

import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.AbstractSliderButton;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;

import java.util.function.Consumer;
import java.util.function.DoubleFunction;

/** Per-module customization: size, colour, background, shadow, and any module-specific choice. */
public final class ModuleScreen extends Screen {
    private final Screen parent;
    private final Module module;

    public ModuleScreen(Screen parent, Module module) {
        super(Component.literal(module.label));
        this.parent = parent;
        this.module = module;
    }

    @Override
    protected void init() {
        Style s = Settings.of(module);
        int w = 200, x = (width - w) / 2, y = 50, step = 24;

        addRenderableWidget(Button.builder(onOff("Enabled", s.on), b -> {
            s.on = !s.on;
            b.setMessage(onOff("Enabled", s.on));
        }).bounds(x, y, w, 20).build());
        y += step;

        if (module.hud) {
            addRenderableWidget(new Slider(x, y, w, 20, (s.scale - 0.5) / 1.5,
                v -> Component.literal("Size: " + Math.round((0.5 + v * 1.5) * 100) + "%"),
                v -> s.scale = (float) (0.5 + v * 1.5)));
            y += step;
            addRenderableWidget(Button.builder(Component.literal("Colour: " + Hud.COLOR_NAMES[s.color]), b -> {
                s.color = (s.color + 1) % Hud.COLOR_NAMES.length;
                b.setMessage(Component.literal("Colour: " + Hud.COLOR_NAMES[s.color]));
            }).bounds(x, y, w, 20).build());
            y += step;
            addRenderableWidget(Button.builder(onOff("Background", s.bg), b -> {
                s.bg = !s.bg;
                b.setMessage(onOff("Background", s.bg));
            }).bounds(x, y, w, 20).build());
            y += step;
            addRenderableWidget(Button.builder(onOff("Text shadow", s.shadow), b -> {
                s.shadow = !s.shadow;
                b.setMessage(onOff("Text shadow", s.shadow));
            }).bounds(x, y, w, 20).build());
            y += step;
        }

        if (module.options.length > 0) {
            addRenderableWidget(Button.builder(opt(s), b -> {
                s.opt = (s.opt + 1) % module.options.length;
                b.setMessage(opt(s));
            }).bounds(x, y, w, 20).build());
            y += step;
        }

        if (module.hud) {
            addRenderableWidget(Button.builder(Component.literal("Reset position and size"), b -> {
                Settings.resetPosition(module);
                rebuildWidgets();
            }).bounds(x, y, w, 20).build());
            y += step;
        }
        addRenderableWidget(Button.builder(Component.literal("Done"), b -> onClose()).bounds(x, y + 8, w, 20).build());
    }

    private Component opt(Style s) {
        return Component.literal("Style: " + module.options[Math.min(s.opt, module.options.length - 1)]);
    }

    private static Component onOff(String name, boolean on) {
        return Component.literal(name + ": " + (on ? "On" : "Off"));
    }

    @Override
    public void render(GuiGraphics g, int mouseX, int mouseY, float delta) {
        super.render(g, mouseX, mouseY, delta);
        g.drawCenteredString(font, title, width / 2, 24, 0xFFFFFFFF);
    }

    @Override
    public void onClose() {
        Settings.save();
        minecraft.setScreen(parent);
    }

    /** A slider whose label and effect are supplied as lambdas. */
    static final class Slider extends AbstractSliderButton {
        private final DoubleFunction<Component> label;
        private final Consumer<Double> onChange;

        Slider(int x, int y, int w, int h, double value, DoubleFunction<Component> label, Consumer<Double> onChange) {
            super(x, y, w, h, label.apply(Math.max(0, Math.min(1, value))), Math.max(0, Math.min(1, value)));
            this.label = label;
            this.onChange = onChange;
        }

        @Override
        protected void updateMessage() {
            setMessage(label.apply(value));
        }

        @Override
        protected void applyValue() {
            onChange.accept(value);
        }
    }
}
