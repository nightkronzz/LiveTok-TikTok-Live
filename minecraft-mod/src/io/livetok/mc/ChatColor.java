package io.livetok.mc;
import net.minecraft.network.chat.*;
public final class ChatColor {
    private final char c; private ChatColor(char c) { this.c = c; } @Override public String toString() { return "§" + c; }
    public static final ChatColor AQUA = new ChatColor('b'), BOLD = new ChatColor('l'), DARK_GRAY = new ChatColor('8'), GOLD = new ChatColor('6'), GRAY = new ChatColor('7'), LIGHT_PURPLE = new ChatColor('d'), RED = new ChatColor('c'), RESET = new ChatColor('r'), WHITE = new ChatColor('f'), YELLOW = new ChatColor('e'), GREEN = new ChatColor('a'), DARK_PURPLE = new ChatColor('5');
    private static final int[] RGB = { 0, 0xAA, 0xAA00, 0xAAAA, 0xAA0000, 0xAA00AA, 0xFFAA00, 0xAAAAAA, 0x555555, 0x5555FF, 0x55FF55, 0x55FFFF, 0xFF5555, 0xFF55FF, 0xFFFF55, 0xFFFFFF }; private static final java.util.List<String> NOM = java.util.List.of("black", "dark_blue", "dark_green", "dark_aqua", "dark_red", "dark_purple", "gold", "gray", "dark_gray", "blue", "green", "aqua", "red", "light_purple", "yellow", "white");
    /** Color por su nombre en inglés, como en las etiquetas de texto. */
    public static Integer rgb(String n) { int i = NOM.indexOf(n); return i < 0 ? null : RGB[i]; }
    public static String stripColor(String s) { return s == null ? "" : s.replaceAll("§.", ""); }
    public static String translateAlternateColorCodes(char a, String s) { return s.replaceAll(java.util.regex.Pattern.quote("" + a) + "([0-9a-fk-orA-FK-OR])", "§$1"); }
    public static MutableComponent texto(String s) {
        MutableComponent o = Component.empty(); Style e = Style.EMPTY; StringBuilder b = new StringBuilder();
        for (int i = 0; i < s.length(); i++) { char q = s.charAt(i); if (q == '§' && i + 1 < s.length()) { if (b.length() > 0) { o.append(Component.literal(b.toString()).setStyle(e)); b.setLength(0); } char k = Character.toLowerCase(s.charAt(++i)); int n = "0123456789abcdef".indexOf(k); e = n >= 0 ? Style.EMPTY.withColor(RGB[n]) : k == 'l' ? e.withBold(true) : k == 'o' ? e.withItalic(true) : k == 'n' ? e.withUnderlined(true) : k == 'm' ? e.withStrikethrough(true) : k == 'k' ? e.withObfuscated(true) : k == 'r' ? Style.EMPTY : e; } else b.append(q); }
        if (b.length() > 0) o.append(Component.literal(b.toString()).setStyle(e)); return o;
    }
}
