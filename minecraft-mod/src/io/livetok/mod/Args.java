package io.livetok.mod;
import java.util.*;
/** Separa los argumentos sueltos de las opciones clave=valor. */
public final class Args {
    public final List<String> pos = new ArrayList<>(); public final Map<String, String> opt = new HashMap<>();
    public Args(String[] a, int from) { for (int i = from; i < a.length; i++) { if (a[i].isEmpty()) continue; int eq = a[i].indexOf('='); if (eq > 0) opt.put(a[i].substring(0, eq).toLowerCase(Locale.ROOT), a[i].substring(eq + 1)); else pos.add(a[i]); } }
    public String s(int i, String d) { return i < pos.size() ? pos.get(i) : d; }
    public int n(int i, int d) { try { return Integer.parseInt(s(i, "")); } catch (NumberFormatException e) { return d; } }
    public String o(String k, String d) { String v = opt.get(k); return v == null || v.isEmpty() ? d : v; }
    public int oi(String k, int d) { try { return Integer.parseInt(o(k, "")); } catch (NumberFormatException e) { return d; } }
    public double od(String k, double d) { try { return Double.parseDouble(o(k, "")); } catch (NumberFormatException e) { return d; } }
    public String rest(int from) { return from >= pos.size() ? "" : String.join(" ", pos.subList(from, pos.size())); }
}
