package dev.frine.client;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import net.fabricmc.loader.api.FabricLoader;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.LinkedHashMap;
import java.util.Map;

public final class Settings {
    public static final class Voice {
        public boolean enabled = false;      // off until the player turns it on
        public int mode = 0;                 // 0 push to talk, 1 open microphone
        public float mic = 1f;               // 0..2
        public float out = 1f;               // 0..2
        public String relay = "";            // host:port, overridden by -Dfrine.voice.relay
        public boolean muted = false;
        public boolean deafened = false;
    }

    private static final class Data {
        Map<String, Style> modules = new LinkedHashMap<>();
        Voice voice = new Voice();
    }

    private static final Gson GSON = new GsonBuilder().setPrettyPrinting().create();
    private static final Path FILE = FabricLoader.getInstance().getConfigDir().resolve("frine-client.json");
    private static Data data = new Data();

    private Settings() {}

    public static Voice voice() { return data.voice; }

    public static Style of(Module m) {
        return data.modules.computeIfAbsent(m.name(), k -> defaults(m));
    }

    public static boolean on(Module m) { return of(m).on; }

    public static void toggle(Module m) {
        Style s = of(m);
        s.on = !s.on;
        save();
    }

    public static void resetPosition(Module m) {
        Style d = defaults(m);
        Style s = of(m);
        s.x = d.x;
        s.y = d.y;
        s.scale = 1f;
        save();
    }

    /** Neat starting grid for HUD modules: columns of 12. */
    private static Style defaults(Module m) {
        Style s = new Style();
        s.on = m.defaultOn;
        int idx = 0;
        for (Module o : Module.values()) {
            if (o == m) break;
            if (o.hud) idx++;
        }
        s.x = 6 + (idx / 12) * 130;
        s.y = 6 + (idx % 12) * 30;
        return s;
    }

    public static void load() {
        try {
            if (Files.exists(FILE)) {
                Data d = GSON.fromJson(Files.readString(FILE), Data.class);
                if (d != null) {
                    if (d.modules == null) d.modules = new LinkedHashMap<>();
                    if (d.voice == null) d.voice = new Voice();
                    data = d;
                }
            }
        } catch (IOException | RuntimeException ignored) {
            // damaged file: start from defaults
        }
    }

    public static void save() {
        try {
            Files.writeString(FILE, GSON.toJson(data));
        } catch (IOException ignored) {
            // not worth crashing the game over
        }
    }
}
