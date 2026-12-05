package dev.frine.client;

import com.mojang.blaze3d.platform.InputConstants;
import dev.frine.client.voice.VoiceChat;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientLifecycleEvents;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keybinding.v1.KeyBindingHelper;
import net.fabricmc.fabric.api.client.networking.v1.ClientPlayConnectionEvents;
import net.fabricmc.fabric.api.client.rendering.v1.hud.HudElementRegistry;
import net.fabricmc.fabric.api.client.rendering.v1.hud.VanillaHudElements;
import net.fabricmc.fabric.api.event.player.AttackEntityCallback;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.resources.Identifier;
import net.minecraft.world.InteractionResult;
import org.lwjgl.glfw.GLFW;

public final class FrineClient implements ClientModInitializer {
    private static final Hud HUD = new Hud();
    private static final Features FEATURES = new Features();

    private KeyMapping menuKey, zoomKey, pttKey;

    public static Hud hud() { return HUD; }

    @Override
    public void onInitializeClient() {
        Settings.load();

        KeyMapping.Category category = KeyMapping.Category.register(Identifier.fromNamespaceAndPath("frine", "controls"));
        menuKey = KeyBindingHelper.registerKeyBinding(
            new KeyMapping("key.frine.menu", InputConstants.Type.KEYSYM, GLFW.GLFW_KEY_RIGHT_SHIFT, category));
        zoomKey = KeyBindingHelper.registerKeyBinding(
            new KeyMapping("key.frine.zoom", InputConstants.Type.KEYSYM, GLFW.GLFW_KEY_C, category));
        pttKey = KeyBindingHelper.registerKeyBinding(
            new KeyMapping("key.frine.ptt", InputConstants.Type.KEYSYM, GLFW.GLFW_KEY_V, category));

        HudElementRegistry.attachElementBefore(VanillaHudElements.CHAT,
            Identifier.fromNamespaceAndPath("frine", "hud"), (graphics, delta) -> HUD.render(graphics));

        ClientTickEvents.END_CLIENT_TICK.register(this::tick);

        ClientPlayConnectionEvents.JOIN.register((handler, sender, mc) -> {
            HUD.sessionStart = System.currentTimeMillis();
            mc.execute(() -> VoiceChat.get().start(mc));
        });
        ClientPlayConnectionEvents.DISCONNECT.register((handler, mc) -> VoiceChat.get().stop());

        ClientLifecycleEvents.CLIENT_STOPPING.register(mc -> {
            FEATURES.releaseAll();
            VoiceChat.get().stop();
            Settings.save();
        });

        // reach display: distance to the last thing you hit
        AttackEntityCallback.EVENT.register((player, world, hand, entity, hit) -> {
            if (player == Minecraft.getInstance().player) HUD.lastReach = player.distanceTo(entity);
            return InteractionResult.PASS;
        });
    }

    private void tick(Minecraft mc) {
        while (menuKey.consumeClick()) {
            mc.setScreen(new MenuScreen());
        }
        HUD.tick(mc);
        FEATURES.tick(mc, HUD.fps(), zoomKey.isDown());
        VoiceChat.get().update(mc, pttKey.isDown() && mc.screen == null);
    }
}
