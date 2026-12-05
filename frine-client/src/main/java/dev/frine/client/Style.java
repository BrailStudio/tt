package dev.frine.client;

/** How one module looks. Saved to config/frine-client.json. */
public final class Style {
    public boolean on;
    public int x, y;
    public float scale = 1f;
    public int color = 0;       // index into Hud.COLOR_NAMES
    public boolean bg = true;
    public boolean shadow = true;
    public int opt = 0;         // index into Module.options
}
