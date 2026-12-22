package io.livetok.mc.text;
import java.util.*; import net.minecraft.network.chat.*;
/** Lector de etiquetas de texto: <bold>, <#rrggbb>, <red>, <gradient:#a:#b[:fase]>, <font:id>, <rainbow>. */
public final class MiniMessage {
    private static final MiniMessage UNO = new MiniMessage(); public static MiniMessage miniMessage() { return UNO; }
    private static final class T { String n; Style e; int[] g; double fase; int ini; }
    private static final class L { int cp; Style e; int[] g; double fase; int[] grupo; int pos; }
    private static int hex(String s) { return Integer.parseInt(s.substring(1), 16); }
    private static Integer color(String s) { if (s.matches("#[0-9a-fA-F]{6}")) return hex(s); return io.livetok.mc.ChatColor.rgb(s); }
    public Component deserialize(String s) { s = s.replace("<br>", "\n");
        List<L> ls = new ArrayList<>(); Deque<T> p = new ArrayDeque<>(); T b = new T(); b.n = ""; b.e = Style.EMPTY; p.push(b); Map<Object, int[]> cuenta = new IdentityHashMap<>();
        for (int i = 0; i < s.length(); ) {
            char c = s.charAt(i); int f = c == '<' ? s.indexOf('>', i) : -1;
            if (f > 0) { String q = s.substring(i + 1, f); if (etiqueta(q, p)) { i = f + 1; continue; } }
            int cp = s.codePointAt(i); L l = new L(); l.cp = cp; l.e = p.peek().e; for (T t : p) { if (t.g != null) { l.g = t.g; l.fase = t.fase; l.grupo = cuenta.computeIfAbsent(t, k -> new int[1]); l.pos = l.grupo[0]++; break; } if (t.n.startsWith("#") || color(t.n) != null) break; } ls.add(l); i += Character.charCount(cp);
        }
        MutableComponent o = net.minecraft.network.chat.Component.empty(); StringBuilder a = new StringBuilder(); Style e = null;
        for (L l : ls) { Style x = l.e; if (l.g != null) x = x.withColor(mezcla(l.g, l.grupo[0] <= 1 ? 0 : (double) l.pos / l.grupo[0], l.fase)); if (e != null && !x.equals(e)) { o.append(net.minecraft.network.chat.Component.literal(a.toString()).setStyle(e)); a.setLength(0); } e = x; a.appendCodePoint(l.cp); }
        if (a.length() > 0) o.append(net.minecraft.network.chat.Component.literal(a.toString()).setStyle(e)); return new Component(o);
    }
    static int mezcla(int[] g, double f, double fase) { if (g.length == 1) return g[0]; double v = f + fase; v = v - Math.floor(v / 2) * 2; if (v > 1) v = 2 - v; v *= g.length - 1; int i = Math.min(g.length - 2, (int) v); double t = v - i; int r = 0; for (int k = 16; k >= 0; k -= 8) r |= (int) Math.round((g[i] >> k & 255) * (1 - t) + (g[i + 1] >> k & 255) * t) << k; return r; }
    private boolean etiqueta(String q, Deque<T> p) {
        if (q.startsWith("/")) { String n = q.substring(1).toLowerCase(Locale.ROOT); if (n.equals("b")) n = "bold"; boolean hay = false; for (T t : p) if (t.n.equals(n)) hay = true; if (!hay) return color(n) != null || n.matches("bold|italic|i|gradient|font|rainbow|obf"); while (p.size() > 1) { T t = p.pop(); if (t.n.equals(n)) break; } return true; }
        T a = p.peek(), t = new T(); t.e = a.e; String[] k = q.split(":(?=[#\\-0-9a-zA-Z])"); String n = k[0].toLowerCase(Locale.ROOT); t.n = n; Integer c = color(n);
        if (c != null) t.e = a.e.withColor(c);
        else switch (n) {
            case "bold": case "b": t.n = "bold"; t.e = a.e.withBold(true); break; case "!b": t.e = a.e.withBold(false); break; case "italic": case "i": t.e = a.e.withItalic(true); break; case "!i": t.e = a.e.withItalic(false); break; case "obf": t.e = a.e.withObfuscated(true); break;
            case "reset": while (p.size() > 1) p.pop(); return true;
            case "font": t.e = a.e.withFont(new FontDescription.Resource(net.minecraft.resources.Identifier.parse(q.substring(5)))); break;
            case "gradient": case "rainbow": { List<Integer> g = new ArrayList<>(); if (n.equals("rainbow")) for (int x : new int[] { 0xff5555, 0xffb84d, 0xffff66, 0x66ff77, 0x55ddff, 0x9b7bff, 0xff6bd6 }) g.add(x); for (int i = 1; i < k.length; i++) { Integer x = color(k[i]); if (x != null) g.add(x); else try { t.fase = Double.parseDouble(k[i]); } catch (NumberFormatException e) { return false; } } if (g.isEmpty()) return false; t.g = g.stream().mapToInt(Integer::intValue).toArray(); break; }
            case "shadow": return true;
            default: return false;
        }
        p.push(t); return true;
    }
}
