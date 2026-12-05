package dev.frine.client;

import dev.frine.client.voice.VoiceChat;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.components.EditBox;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;

/** Voice chat settings. Off by default. */
public final class VoiceScreen extends Screen {
    private final Screen parent;
    private EditBox relay;

    public VoiceScreen(Screen parent) {
        super(Component.literal("Voice chat"));
        this.parent = parent;
    }

    @Override
    protected void init() {
        var v = Settings.voice();
        int w = 220, x = (width - w) / 2, y = 44, step = 24;

        addRenderableWidget(Button.builder(onOff("Voice chat", v.enabled), b -> {
            v.enabled = !v.enabled;
            b.setMessage(onOff("Voice chat", v.enabled));
            restart();
        }).bounds(x, y, w, 20).build());
        y += step;
        addRenderableWidget(Button.builder(mode(), b -> {
            v.mode = 1 - v.mode;
            b.setMessage(mode());
        }).bounds(x, y, w, 20).build());
        y += step;
        addRenderableWidget(new ModuleScreen.Slider(x, y, w, 20, v.mic / 2.0,
            d -> Component.literal("Microphone volume: " + Math.round(d * 200) + "%"), d -> v.mic = (float) (d * 2)));
        y += step;
        addRenderableWidget(new ModuleScreen.Slider(x, y, w, 20, v.out / 2.0,
            d -> Component.literal("Voice volume: " + Math.round(d * 200) + "%"), d -> v.out = (float) (d * 2)));
        y += step;
        addRenderableWidget(Button.builder(onOff("Microphone muted", v.muted), b -> {
            v.muted = !v.muted;
            b.setMessage(onOff("Microphone muted", v.muted));
        }).bounds(x, y, w / 2 - 2, 20).build());
        addRenderableWidget(Button.builder(onOff("Deafened", v.deafened), b -> {
            v.deafened = !v.deafened;
            b.setMessage(onOff("Deafened", v.deafened));
        }).bounds(x + w / 2 + 2, y, w / 2 - 2, 20).build());
        y += step + 14;

        boolean locked = System.getProperty("frine.voice.relay") != null;
        relay = new EditBox(font, x, y, w, 20, Component.literal("Relay address"));
        relay.setMaxLength(100);
        relay.setValue(VoiceChat.configuredRelay());
        relay.setEditable(!locked);
        addRenderableWidget(relay);
        y += step + 36;

        addRenderableWidget(Button.builder(Component.literal("Done"), b -> onClose()).bounds(x, y, w, 20).build());
    }

    private Component mode() {
        return Component.literal("Mode: " + (Settings.voice().mode == 0 ? "Push to talk (hold V)" : "Open microphone"));
    }

    private static Component onOff(String name, boolean on) {
        return Component.literal(name + ": " + (on ? "On" : "Off"));
    }

    private void restart() {
        if (Settings.voice().enabled) VoiceChat.get().start(minecraft);
        else VoiceChat.get().stop();
    }

    @Override
    public void render(GuiGraphics g, int mouseX, int mouseY, float delta) {
        super.render(g, mouseX, mouseY, delta);
        g.drawCenteredString(font, title, width / 2, 20, 0xFFFFFFFF);
        g.drawCenteredString(font, VoiceChat.get().statusLine(), width / 2, 32, 0xFFAAAAAA);
        int x = (width - 220) / 2;
        g.drawString(font, "Relay (host:port)", x, 44 + 24 * 5 + 14 - 11, 0xFFAAAAAA, false);
        g.drawCenteredString(font, "Your microphone is sent unencrypted to this relay.", width / 2, 44 + 24 * 6 + 14 + 22, 0xFFFFD166);
        g.drawCenteredString(font, "Only turn this on with people and servers you trust.", width / 2, 44 + 24 * 6 + 14 + 34, 0xFFFFD166);
    }

    @Override
    public void onClose() {
        if (relay != null && System.getProperty("frine.voice.relay") == null) {
            Settings.voice().relay = relay.getValue().trim();
        }
        Settings.save();
        if (Settings.voice().enabled) VoiceChat.get().start(minecraft);
        minecraft.setScreen(parent);
    }
}
