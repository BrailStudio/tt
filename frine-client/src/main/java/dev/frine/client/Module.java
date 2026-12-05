package dev.frine.client;

/** Every tool in the Right Shift menu. */
public enum Module {
    // ---- Info (HUD) ----
    FPS("FPS counter", Category.INFO, true, true, "FPS only", "FPS with low and high"),
    FRAMETIME("Frame time and 1% lows", Category.INFO, true, false),
    FPS_GRAPH("Frame time graph", Category.INFO, true, false),
    CPS("Clicks per second", Category.INFO, true, false),
    PING("Ping", Category.INFO, true, false),
    COORDS("Coordinates", Category.INFO, true, false, "Whole numbers", "One decimal"),
    CHUNK("Chunk position", Category.INFO, true, false),
    NETHER_COORDS("Nether / Overworld coordinates", Category.INFO, true, false),
    DIRECTION("Direction", Category.INFO, true, false),
    SPEED("Speed", Category.INFO, true, false, "Blocks per second", "Kilometres per hour"),
    CLOCK("Real-time clock", Category.INFO, true, false, "24-hour", "12-hour"),
    SESSION("Session timer", Category.INFO, true, false),
    DAY("World day and time", Category.INFO, true, false),
    MEMORY("Memory use", Category.INFO, true, false),
    SYSTEM("System info", Category.INFO, true, false),
    LIGHT("Light level", Category.INFO, true, false),
    SERVER("Server address", Category.INFO, true, false),
    PLAYERS("Players online", Category.INFO, true, false),
    HEALTH("Health", Category.INFO, true, false),
    HUNGER("Hunger and saturation", Category.INFO, true, false),
    XP("Experience level", Category.INFO, true, false),
    // ---- Items (HUD) ----
    KEYSTROKES("Keystrokes", Category.ITEMS, true, false, "Keys and mouse", "Keys, mouse and jump"),
    ARMOR("Armor status", Category.ITEMS, true, false),
    HELD_ITEM("Held item", Category.ITEMS, true, false),
    ITEM_COUNTER("Item counter", Category.ITEMS, true, false),
    POTIONS("Potion effects", Category.ITEMS, true, false),
    REACH("Reach display", Category.ITEMS, true, false),
    DEATH_POINT("Last death point", Category.ITEMS, true, false),
    // ---- Gameplay ----
    TOGGLE_SPRINT("Toggle sprint", Category.GAMEPLAY, false, false),
    ZOOM("Zoom (hold C)", Category.GAMEPLAY, false, true, "Strong (FOV 30)", "Medium (FOV 45)", "Light (FOV 60)"),
    NO_FOV_EFFECTS("Steady field of view", Category.GAMEPLAY, false, false),
    // ---- Performance ----
    DYNAMIC_FPS("Save power in background", Category.PERFORMANCE, false, false, "15 FPS", "30 FPS", "60 FPS"),
    AUTO_RENDER("Auto render distance", Category.PERFORMANCE, false, false, "Aim for 30 FPS", "Aim for 60 FPS", "Aim for 90 FPS"),
    REDUCED_PARTICLES("Fewer particles", Category.PERFORMANCE, false, false, "Minimal", "Decreased"),
    ENTITY_DISTANCE("Shorter entity distance", Category.PERFORMANCE, false, false, "50%", "75%"),
    LOW_BLEND("Cheaper biome blending", Category.PERFORMANCE, false, false),
    NO_CLOUDS("Hide clouds", Category.PERFORMANCE, false, false),
    NO_ENTITY_SHADOWS("Hide entity shadows", Category.PERFORMANCE, false, false),
    FLAT_LIGHTING("Flat lighting (no smooth shading)", Category.PERFORMANCE, false, false),
    // ---- Voice (HUD) ----
    VOICE_STATUS("Voice chat status", Category.VOICE, true, false),
    VOICE_SPEAKERS("Who is speaking", Category.VOICE, true, false);

    public enum Category {
        INFO("Info"), ITEMS("Items"), GAMEPLAY("Gameplay"), PERFORMANCE("Performance"), VOICE("Voice");
        public final String label;
        Category(String l) { label = l; }
    }

    public final String label;
    public final Category category;
    /** true if it draws something on screen (and so can be moved in the HUD editor). */
    public final boolean hud;
    public final boolean defaultOn;
    /** Module-specific choices, cycled in the module's settings screen. Empty if none. */
    public final String[] options;

    Module(String label, Category category, boolean hud, boolean defaultOn, String... options) {
        this.label = label;
        this.category = category;
        this.hud = hud;
        this.defaultOn = defaultOn;
        this.options = options;
    }
}
