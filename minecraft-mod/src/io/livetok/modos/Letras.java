package io.livetok.modos;
import java.util.Set;
import java.util.regex.*;
/** Letras 3D de los títulos: van dentro del mod y cada modo usa su familia. */
final class Letras {
    private Letras() {}
    static final Set<String> FA = Set.of("fuego", "hielo", "madera", "oro", "neon", "piedra", "dulce", "oceano", "selva", "end", "blanco");
    private static final Pattern VALE = Pattern.compile("[A-Za-zÑñÁÉÍÓÚÜáéíóúü0-9 !¡?¿.,:'\\-+/%&ᴀʙᴄᴅᴇꜰɢʜɪᴊᴋʟᴍɴᴏᴘǫʀѕᴛᴜᴠᴡхʏᴢ]+"), DEG = Pattern.compile("<gradient:[^>]*><bold>([^<]+)</bold></gradient>"), COL = Pattern.compile("(<#[0-9a-fA-F]{6}>)<bold>([^<]+)</bold>");
    static String viste(String s, String fam, boolean grande) {
        Matcher a = DEG.matcher(s); StringBuilder o = new StringBuilder(); while (a.find()) a.appendReplacement(o, Matcher.quoteReplacement(VALE.matcher(a.group(1)).matches() ? letra(a.group(1), "<white>", fam, grande) : a.group())); a.appendTail(o);
        Matcher b = COL.matcher(o.toString()); o = new StringBuilder(); while (b.find()) b.appendReplacement(o, Matcher.quoteReplacement(VALE.matcher(b.group(2)).matches() ? letra(b.group(2), b.group(1), "blanco", grande) : b.group())); return b.appendTail(o).toString();
    }
    private static String letra(String t, String color, String fam, boolean grande) { int n = t.length(); return color + "<font:livetok:" + fam + "_" + (!grande ? "m" : n <= 8 ? "g" : n <= 15 ? "m" : "p") + ">" + t + "</font>" + (color.equals("<white>") ? "</white>" : ""); }
}
