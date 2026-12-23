package io.livetok.mod.client;
import java.util.*;
import com.google.gson.*;
import io.livetok.mc.text.MiniMessage;
import io.livetok.mod.*;
import net.minecraft.ChatFormatting;
import net.minecraft.client.*;
import net.minecraft.client.gui.*;
import net.minecraft.client.renderer.RenderPipelines;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.network.chat.*;
import net.minecraft.resources.Identifier;
import net.minecraft.world.item.*;
/** La pantalla de LiveTok: barra del modo, panel de datos, avisos de regalos, títulos con letras 3D, ruleta y carga. */
final class Pantalla {
    private Pantalla() {}
    private static final Identifier HALO = Mundos.id("textures/fx/halo.png"), CHISPA = Mundos.id("textures/fx/chispa.png");
    private static final Map<String, String> ICONO = Map.ofEntries(Map.entry("caja", "diamond_block"), Map.entry("arenero", "sand"), Map.entry("supervivencia", "iron_sword"), Map.entry("caos", "wind_charge"), Map.entry("tntbox", "tnt"), Map.entry("infinito", "crying_obsidian"), Map.entry("barberia", "shears"), Map.entry("escudo", "shield"), Map.entry("cielo", "feather"), Map.entry("torre", "bell"), Map.entry("muro", "bricks"), Map.entry("oneblock", "grass_block"), Map.entry("granja", "wheat"), Map.entry("casa", "oak_door"), Map.entry("ovejas", "white_wool"), Map.entry("parkour", "slime_block"), Map.entry("pintura", "brush"), Map.entry("rey", "golden_helmet"), Map.entry("acuatica", "water_bucket"), Map.entry("cuadros", "painting"), Map.entry("caida", "elytra"), Map.entry("colores", "lime_concrete"), Map.entry("plataformas", "ladder"), Map.entry("diamantes", "diamond"), Map.entry("extremo", "rabbit_foot"), Map.entry("rieles", "minecart"), Map.entry("estatua", "chiseled_sandstone"), Map.entry("hielo", "packed_ice"), Map.entry("borde", "emerald"), Map.entry("escalera", "ladder"), Map.entry("tiro", "target"), Map.entry("batalla", "diamond_sword"), Map.entry("vasijas", "decorated_pot"), Map.entry("pvp", "netherite_sword"), Map.entry("carrera", "diamond_pickaxe"));
    // ---------- estado ----------
    private static JsonObject hud; private static int c1 = 0xff5edb, c2 = 0x7df9ff; private static double lleno, llenoVa, obra = -1, obraVa, desde, golpe = -99; private static ItemStack icono = ItemStack.EMPTY; private static String modo = ""; private static Component nombre = Component.empty(), estado = Component.empty(); private static final List<Component> filas = new ArrayList<>(); private static int ancho, vic, meta, der, vid, vidAntes;
    private static final class Tit { Component t, s; double t0; int in, q, out; List<Component> letras; int[] an; int ancho; }
    private static Tit tit; private static final class Av { Component by, q; int c1, c2; double t0; } private static final LinkedList<Av> avisos = new LinkedList<>();
    private static List<Component> rul; private static int rulI, rulN, rulT, rc1, rc2; private static double rul0; private static int fc; private static double ff, f0, ft;
    static void limpia() { hud = null; tit = null; avisos.clear(); rul = null; ft = 0; obra = -1; modo = ""; filas.clear(); lleno = llenoVa = 0; vidAntes = -1; }
    /** El nombre del ataque ya sale en las franjas: sobra el aviso que lo repite. */
    static void yaDicho(String n) { avisos.removeIf(a -> a.q.getString().startsWith(n)); }
    static boolean jugando() { return hud != null; }
    static void tick() { if (Minecraft.getInstance().gui.screen() instanceof net.minecraft.client.gui.screens.LevelLoadingScreen) { if (tit != null) tit.t0++; if (rul != null) rul0++; } lleno += (llenoVa - lleno) * .25; obraVa += (Math.max(0, obra) - obraVa) * .3; }
    private static Component mm(String s) { return MiniMessage.miniMessage().deserialize(s).h; }
    static void recibe(String t, JsonObject o) {
        double h = Cliente.ahora();
        switch (t) {
            case "hud" -> { boolean nuevo = hud == null || !Cliente.s(o, "id").equals(modo); hud = o; c1 = Cliente.color(Cliente.s(o, "c1")); c2 = Cliente.color(Cliente.s(o, "c2")); if (nuevo) { modo = Cliente.s(o, "id"); desde = h; lleno = 0; vidAntes = -1; icono = new ItemStack(BuiltInRegistries.ITEM.getValue(Identifier.withDefaultNamespace(ICONO.getOrDefault(modo, "nether_star")))); }
                nombre = mm("<gradient:" + Cliente.s(o, "c1") + ":" + Cliente.s(o, "c2") + "><bold>" + Cliente.s(o, "n") + "</bold></gradient>"); int c = (int) Cliente.n(o, "c", -1); estado = mm(c >= 0 ? "<bold>¡AGUANTA!</bold> <white>" + c : "<white>" + Cliente.s(o, "e")); llenoVa = c >= 0 ? c / Math.max(1, Cliente.n(o, "ct", 10)) : Cliente.n(o, "p", 0); obra = Cliente.n(o, "obra", -1); vic = (int) Cliente.n(o, "v", 0); meta = (int) Cliente.n(o, "m", 0); der = (int) Cliente.n(o, "d", 0); vid = (int) Cliente.n(o, "vi", -1); if (vidAntes > vid && vid >= 0) golpe = h; vidAntes = vid; filas.clear(); for (JsonElement e : o.getAsJsonArray("f")) filas.add(mm(e.getAsString())); }
            case "titulo" -> { Tit x = new Tit(); x.t = mm(Cliente.s(o, "t")); x.s = mm(Cliente.s(o, "s")); x.t0 = h; x.in = (int) Cliente.n(o, "in", 5); x.q = (int) Cliente.n(o, "q", 40); x.out = (int) Cliente.n(o, "out", 10); tit = x; }
            case "vivo" -> { Tit x = new Tit(); String s = Cliente.s(o, "t"), fu = Cliente.s(o, "fu"), fam = "livetok:" + (fu.isEmpty() ? "neon" : fu) + "_" + (s.length() <= 8 ? "g" : s.length() <= 15 ? "m" : "p"); x.letras = new ArrayList<>(); x.an = new int[s.length()]; Font f = Minecraft.getInstance().font; for (int i = 0; i < s.length(); i++) { Component l = Component.literal(s.substring(i, i + 1)).withStyle(e -> e.withFont(new FontDescription.Resource(Identifier.parse(fam)))); x.letras.add(l); x.an[i] = f.width(l); x.ancho += x.an[i]; } x.s = mm(Cliente.s(o, "s")); x.t0 = h; x.in = 0; x.q = (int) Cliente.n(o, "q", 60); x.out = 12; tit = x; }
            case "aviso" -> { Av a = new Av(); String k = "<gradient:" + Cliente.s(o, "c1") + ":" + Cliente.s(o, "c2") + "><bold>"; a.by = mm(k + Cliente.s(o, "by") + "</bold></gradient>"); a.q = mm("<white>" + Cliente.s(o, "q")); a.c1 = Cliente.color(Cliente.s(o, "c1")); a.c2 = Cliente.color(Cliente.s(o, "c2")); a.t0 = h; avisos.addFirst(a); while (avisos.size() > 4) avisos.removeLast(); }
            case "ruleta" -> { rul = new ArrayList<>(); for (JsonElement e : o.getAsJsonArray("l")) rul.add(Component.literal(e.getAsString()).withStyle(ChatFormatting.BOLD)); rulI = (int) Cliente.n(o, "i", 20); rulN = (int) Cliente.n(o, "n", 1); rulT = (int) Cliente.n(o, "t", 45); rc1 = Cliente.color(Cliente.s(o, "c1")); rc2 = Cliente.color(Cliente.s(o, "c2")); rul0 = h; }
            case "destello" -> { double f = Math.min(.42, Cliente.n(o, "f", .6)); if (h - f0 < 12 && f <= ff) return; fc = Cliente.color(Cliente.s(o, "c")); ff = f; ft = Cliente.n(o, "t", 10); f0 = h; }
            default -> { }
        }
    }
    // ---------- dibujo ----------
    static int mezcla(int a, int b, float f) { f = Math.max(0, Math.min(1, f)); int r = 0; for (int k = 16; k >= 0; k -= 8) r |= (int) ((a >> k & 255) * (1 - f) + (b >> k & 255) * f) << k; return r; }
    private static int al(int c, double a) { return (int) (Math.max(0, Math.min(1, a)) * 255) << 24 | c & 0xffffff; }
    private static void degradado(GuiGraphicsExtractor g, int x, int y, int x2, int y2, int a, int b, double op) { int n = Math.max(1, (x2 - x) / 3); for (int i = 0; i < n; i++) { int p = x + (x2 - x) * i / n, q = x + (x2 - x) * (i + 1) / n; g.fill(p, y, q, y2, al(mezcla(a, b, (float) i / Math.max(1, n - 1)), op)); } }
    /** Tarjeta oscura con las esquinas recortadas y un filo de color. */
    private static void tarjeta(GuiGraphicsExtractor g, int x, int y, int x2, int y2, int a, int b, double op) { g.fill(x + 1, y, x2 - 1, y2, al(0x0e1020, op * .78)); g.fill(x, y + 1, x + 1, y2 - 1, al(0x0e1020, op * .78)); g.fill(x2 - 1, y + 1, x2, y2 - 1, al(0x0e1020, op * .78)); g.fillGradient(x + 1, y + 1, x2 - 1, (y + y2) / 2, al(0xffffff, op * .09), al(0xffffff, 0)); degradado(g, x + 1, y, x2 - 1, y + 1, a, b, op * .95); degradado(g, x + 1, y2 - 1, x2 - 1, y2, a, b, op * .55); g.fill(x, y + 1, x + 1, y2 - 1, al(a, op * .75)); g.fill(x2 - 1, y + 1, x2, y2 - 1, al(b, op * .75)); }
    private static double rebote(double k) { k = Math.max(0, Math.min(1, k)); double c = 1.70158; return 1 + (c + 1) * Math.pow(k - 1, 3) + c * Math.pow(k - 1, 2); }
    private static double sale(double k) { k = Math.max(0, Math.min(1, k)); return 1 - Math.pow(1 - k, 3); }
    private static void imagen(GuiGraphicsExtractor g, Identifier t, double x, double y, double w, double h, int c) { g.blit(RenderPipelines.GUI_TEXTURED, t, (int) (x - w / 2), (int) (y - h / 2), 0, 0, (int) w, (int) h, 128, 128, 128, 128, c); }
    static void pinta(GuiGraphicsExtractor g, DeltaTracker d) {
        Minecraft mc = Minecraft.getInstance(); if (mc.level == null) return; Font f = mc.font; int w = g.guiWidth(), h = g.guiHeight(); double t = Cliente.tick + d.getGameTimeDeltaPartialTick(false);
        if (ft > 0 && t - f0 < ft) { double k = 1 - (t - f0) / ft, fz = Boolean.TRUE.equals(mc.options.hideLightningFlash().get()) ? .25 : 1; g.fill(0, 0, w, h, al(fc, ff * k * k * fz)); }
        if (hud != null && obra >= 0) { carga(g, f, w, h, t); return; }
        if (Cine.fuerza() > .02) { Cine.franjas(g, f, w, h); if (Cine.fuerza() > .3) { avisos(g, f, w, t); return; } }
        if (hud != null) { barra(g, f, w, t); panel(g, f, w, h, t); if (t - golpe < 14) { double k = 1 - (t - golpe) / 14; g.fillGradient(0, 0, w, h / 3, al(0xff2030, k * .5), al(0xff2030, 0)); g.fillGradient(0, h * 2 / 3, w, h, al(0xff2030, 0), al(0xff2030, k * .5)); } }
        avisos(g, f, w, t); if (rul != null) ruleta(g, f, w, h, t); if (tit != null) titulo(g, f, w, h, t);
    }
    private static void barra(GuiGraphicsExtractor g, Font f, int w, double t) {
        int an = Math.max(178, Math.max(f.width(nombre), f.width(estado)) + 54), x = (w - an) / 2, y = (int) (6 - 44 * (1 - rebote((t - desde) / 14)));
        tarjeta(g, x, y, x + an, y + 33, c1, c2, 1); g.fill(x + 6, y + 5, x + 26, y + 25, al(0xffffff, .09)); g.item(icono, x + 8, y + 7); g.text(f, nombre, x + 32, y + 6, -1, true); g.text(f, estado, x + 32, y + 16, -1, true);
        int b = x + 6, e = x + an - 6, q = b + (int) Math.round((e - b) * Math.max(0, Math.min(1, lleno))); g.fill(b, y + 27, e, y + 30, al(0xffffff, .14)); if (q > b) { degradado(g, b, y + 27, q, y + 30, c1, c2, 1); g.fill(b, y + 27, q, y + 28, al(0xffffff, .35)); int s = b + (int) ((t * 2.4) % Math.max(60, an)); if (s < q) g.fill(s, y + 27, Math.min(q, s + 10), y + 30, al(0xffffff, .45)); g.fill(Math.max(b, q - 1), y + 26, q + 1, y + 31, -1); }
    }
    private static void panel(GuiGraphicsExtractor g, Font f, int w, int h, double t) {
        List<Component> l = new ArrayList<>(filas); l.add(mm("<#ffd23f>★</#ffd23f> <gray>Victorias <white>" + vic + (meta > 0 ? "<gray>/" + meta : ""))); if (der > 0) l.add(mm("<#ff6b6b>✖</#ff6b6b> <gray>Derrotas <white>" + der));
        int an = 88; for (Component c : l) an = Math.max(an, f.width(c)); an += 14; int al = l.size() * 11 + 9 + (vid >= 0 ? 13 : 0), x = w - an - 5 + (int) ((an + 12) * (1 - sale((t - desde - 6) / 14))), y = Math.max(46, h / 2 - al / 2); ancho = an; tarjeta(g, x, y, x + an, y + al, c1, c2, .9); int p = y + 6; for (Component c : l) { g.text(f, c, x + 7, p, -1, true); p += 11; }
        if (vid >= 0) { double k = t - golpe < 14 ? Math.sin(t * 2) * 1.5 : 0; if (vid <= 8) for (int i = 0; i < vid; i++) g.text(f, Component.literal("❤"), x + 7 + i * 10 + (int) k, p + 1, 0xffff4d5e, true); else g.text(f, mm("<#ff4d5e>❤</#ff4d5e> <white>" + vid), x + 7 + (int) k, p + 1, -1, true); }
    }
    private static void avisos(GuiGraphicsExtractor g, Font f, int w, double t) {
        avisos.removeIf(a -> t - a.t0 > 66); int y = hud == null ? 10 : 44, i = 0;
        for (Av a : avisos) { double e = t - a.t0, k = rebote(e / 9), s = e > 56 ? 1 - (e - 56) / 10 : 1; int by = f.width(a.by), q = f.width(a.q), an = by + q + 42, x = (w - an) / 2; g.pose().pushMatrix(); g.pose().translate(w / 2f, y + 9 - (float) (12 * (1 - s))); float z = (float) (i == 0 ? .6 + .4 * k : .86); g.pose().scale(z, z); g.pose().translate(-w / 2f, -9); double op = (i == 0 ? Math.min(1, e / 3) : .8 - i * .16) * s; tarjeta(g, x, 0, x + an, 18, a.c1, a.c2, op); if (e < 12 && i == 0) g.fill(x + 1, 1, x + an - 1, 17, al(0xffffff, .5 * (1 - e / 12))); if (op > .1) { g.text(f, Component.literal("♦"), x + 7, 5, al(a.c1, op), true); g.text(f, a.by, x + 17, 5, al(0xffffff, op), true); g.text(f, Component.literal("➜"), x + 21 + by, 5, al(0xaab0c0, op), true); g.text(f, a.q, x + 33 + by, 5, al(0xffffff, op), true); } g.pose().popMatrix(); y += i == 0 ? 20 : 16; i++; }
    }
    private static void titulo(GuiGraphicsExtractor g, Font f, int w, int h, double t) {
        double e = t - tit.t0; if (e > tit.in + tit.q + tit.out) { tit = null; return; } double op = e < tit.in ? e / Math.max(1, tit.in) : e > tit.in + tit.q ? 1 - (e - tit.in - tit.q) / Math.max(1, tit.out) : 1; if (op < .05) return; int cy = h / 2 - 34;
        if (tit.letras != null) {
            float s = Math.min(4, (w - 40f) / Math.max(1, tit.ancho)); double an = tit.ancho * s; imagen(g, HALO, w / 2.0, cy, an * 1.5 + 60, 130, al(0x000000, op * .5)); double x = w / 2.0 - an / 2;
            for (int i = 0; i < tit.letras.size(); i++) { double k = (e - i * 1.1) / 11; if (k > 0) { double q = rebote(k), dy = -46 * (1 - q) + Math.sin(t * .16 + i * .55) * 2.2, z = s * (1 + .9 * Math.max(0, 1 - k * 1.6)); g.pose().pushMatrix(); g.pose().translate((float) (x + tit.an[i] * s / 2), (float) (cy + dy)); g.pose().rotate((float) (Math.sin(t * .13 + i) * .035 + (1 - Math.min(1, k)) * .5)); g.pose().scale((float) z, (float) z); g.text(f, tit.letras.get(i), -tit.an[i] / 2, -8, al(0xffffff, op * Math.min(1, k * 3)), false); g.pose().popMatrix(); } x += tit.an[i] * s; }
            for (int i = 0; i < 12; i++) { double k = ((t * .045 + i * .37) % 1), r = Math.sin(k * Math.PI); imagen(g, CHISPA, w / 2.0 + Math.sin(i * 2.4 + Math.floor(t * .045 + i * .37) * 1.7) * an * .56, cy + Math.cos(i * 3.1 + Math.floor(t * .045 + i * .37) * 2.3) * 36, 20 * r, 20 * r, al(i % 2 == 0 ? c1 : 0xffffff, op * r)); }
        } else { int an = f.width(tit.t); if (an > 0) { float s = Math.min(4, (w - 30f) / an) * (float) (1 + .7 * Math.max(0, 1 - e / 5) + (e < 9 ? Math.sin(e * .9) * .03 : 0)); imagen(g, HALO, w / 2.0, cy, an * s * 1.6 + 40, 110, al(0x000000, op * .42)); g.pose().pushMatrix(); g.pose().translate(w / 2f, cy); g.pose().scale(s, s); g.text(f, tit.t, -an / 2, -6, al(0xffffff, op), true); g.pose().popMatrix(); } }
        int sn = f.width(tit.s); if (sn > 0) { double k = tit.letras == null ? 1 : sale((e - tit.letras.size() * 1.1 - 4) / 10); float s = Math.max(1, Math.min(2, (w - 30f - (hud != null && obra < 0 ? 2 * ancho + 14 : 0)) / sn)); if (k > .05) { g.pose().pushMatrix(); g.pose().translate(w / 2f, cy + 44 + (float) (10 * (1 - k))); g.pose().scale(s, s); g.fill(-sn / 2 - 5, -3, sn / 2 + 5, 11, al(0x0a0c18, op * k * .5)); g.text(f, tit.s, -sn / 2, 0, al(0xffffff, op * k), true); g.pose().popMatrix(); } }
    }
    private static void ruleta(GuiGraphicsExtractor g, Font f, int w, int h, double t) {
        double e = t - rul0; if (e > rulT + 26) { rul = null; return; } double op = Math.min(1, e / 4) * (e > rulT + 16 ? 1 - (e - rulT - 16) / 10 : 1), k = sale(Math.min(1, e / rulT)), pos = rulI * k; int an = 172, al = 78, x = (w - an) / 2, y = hud == null ? 34 : 48; boolean ya = e >= rulT;
        tarjeta(g, x, y, x + an, y + al, rc1, rc2, op); g.enableScissor(x + 2, y + 2, x + an - 2, y + al - 2); int cy = y + al / 2;
        for (int i = Math.max(0, (int) pos - 3); i < Math.min(rul.size(), (int) pos + 4); i++) { double dy = (i - pos) * 22, a = 1 - Math.min(1, Math.abs(dy) / 40); if (ya && i != rulI) a *= Math.max(0, 1 - (e - rulT) / 5); if (a <= .05) continue; Component c = rul.get(i); boolean es = ya && i == rulI; float s = (float) (1 + .45 * a + (es ? .22 * Math.abs(Math.sin((e - rulT) * .35)) : 0)); int n = f.width(c); s = Math.min(s, (an - 16f) / n); g.pose().pushMatrix(); g.pose().translate(w / 2f, (float) (cy + dy) - (es && rulN > 1 ? 7 : 0)); g.pose().scale(s, s); g.text(f, c, -n / 2, -4, al(es ? 0xffffff : mezcla(rc1, rc2, (i % 5) / 4f), op * a), true); g.pose().popMatrix(); }
        g.disableScissor(); if (ya) { if (rulN > 1) { String s = "×" + rulN; g.text(f, Component.literal(s).withStyle(ChatFormatting.BOLD), w / 2 - f.width(s) / 2 - 1, cy + 10, al(0xffe45e, op), true); } if (e - rulT < 7) g.fill(x + 1, y + 1, x + an - 1, y + al - 1, al(0xffffff, .7 * (1 - (e - rulT) / 7))); } else { g.fill(x + 3, cy - 13, x + an - 3, cy - 12, al(rc1, op)); g.fill(x + 3, cy + 12, x + an - 3, cy + 13, al(rc2, op)); g.text(f, "▶", x + 5, cy - 4, al(0xffffff, op), true); g.text(f, "◀", x + an - 11, cy - 4, al(0xffffff, op), true); }
    }
    private static void carga(GuiGraphicsExtractor g, Font f, int w, int h, double t) {
        double e = t - desde, k = sale(e / 12); int b = (int) (h * .17 * k); g.fill(0, 0, w, b, al(0x06070f, .94)); g.fill(0, h - b, w, h, al(0x06070f, .94)); degradado(g, 0, b, w, b + 1, c1, c2, .9); degradado(g, 0, h - b - 1, w, h - b, c1, c2, .9); g.fillGradient(0, b + 1, w, h / 2, al(0x06070f, .55), al(0x06070f, .1)); g.fillGradient(0, h / 2, w, h - b - 1, al(0x06070f, .1), al(0x06070f, .7)); if (tit != null) titulo(g, f, w, h, t);
        int an = Math.min(260, w - 40), x = (w - an) / 2, y = h - b - 26, q = x + (int) (an * Math.max(.01, Math.min(1, obraVa))); for (int i = 0; i < 8; i++) { double a = t * .32 - i * .55; g.fill((int) (w / 2.0 + Math.cos(a) * 11) - 1, (int) (y - 26 + Math.sin(a) * 11) - 1, (int) (w / 2.0 + Math.cos(a) * 11) + 2, (int) (y - 26 + Math.sin(a) * 11) + 2, al(mezcla(c1, c2, i / 7f), 1 - i / 8.0)); }
        String s = Cliente.s(hud, "ob"); Component c = Component.literal((s.isEmpty() ? "CARGANDO" : s.toUpperCase(Locale.ROOT)) + ".".repeat(1 + (int) (t / 6) % 3)).withStyle(ChatFormatting.BOLD); g.text(f, c, x, y - 11, -1, true); String z = Math.round(obraVa * 100) + " %"; g.text(f, z, x + an - f.width(z), y - 11, al(c2, 1), true); g.fill(x, y, x + an, y + 5, al(0xffffff, .15)); degradado(g, x, y, q, y + 5, c1, c2, 1); g.fill(x, y, q, y + 1, al(0xffffff, .4)); g.item(icono, w / 2 - 8, b / 2 - 8);
    }
}
