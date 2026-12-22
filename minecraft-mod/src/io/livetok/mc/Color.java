package io.livetok.mc;
public final class Color {
    public final int argb; private Color(int v) { argb = v; }
    public static Color fromRGB(int v) { return new Color(0xff000000 | v); } public static Color fromRGB(int r, int g, int b) { return new Color(0xff000000 | r << 16 | g << 8 | b); } public static Color fromARGB(int a, int r, int g, int b) { return new Color(a << 24 | r << 16 | g << 8 | b); }
    public int getRed() { return argb >> 16 & 255; } public int getGreen() { return argb >> 8 & 255; } public int getBlue() { return argb & 255; } public int asRGB() { return argb & 0xffffff; }
    public static final Color WHITE = fromRGB(0xffffff), BLACK = fromRGB(0), RED = fromRGB(0xff0000), LIME = fromRGB(0x00ff00), AQUA = fromRGB(0x00ffff), YELLOW = fromRGB(0xffff00), PURPLE = fromRGB(0x800080), FUCHSIA = fromRGB(0xff00ff), ORANGE = fromRGB(0xffa500), BLUE = fromRGB(0x0000ff), SILVER = fromRGB(0xc0c0c0), GRAY = fromRGB(0x808080), GREEN = fromRGB(0x008000);
}
