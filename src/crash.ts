/** Turns the end of a game log into advice a player can act on. Returns null if nothing is recognised. */
export function explain(log: string[]): string | null {
  const t = log.slice(-300).join("\n");
  if (/OutOfMemoryError|Java heap space/i.test(t))
    return "The game ran out of memory. Open Settings and give it more memory.";
  if (/Could not reserve enough space|Invalid maximum heap size|Could not create the Java Virtual Machine/i.test(t))
    return "Java could not start with that much memory. Lower the memory in Settings.";
  if (/UnsupportedClassVersionError|class file version|requires Java|Java \d+ or newer/i.test(t))
    return "This version needs a newer Java. Install Java 21, or set its path in Settings.";
  if (/GLFW error|WGL|OpenGL|GLX|pixel format|Failed to create window/i.test(t))
    return "Your graphics driver rejected the game window. Update your graphics driver and try again.";
  if (/Mixin apply failed|InvalidInjectionException|Incompatible mod set|Mod resolution failed/i.test(t))
    return "A performance mod failed to load. Switch off Performance boost in Settings to check, then report it.";
  if (/Address already in use|Failed to bind/i.test(t))
    return "Another copy of the game may still be running. Close it and try again.";
  return null;
}
