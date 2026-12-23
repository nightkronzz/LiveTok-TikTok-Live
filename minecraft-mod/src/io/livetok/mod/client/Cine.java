package io.livetok.mod.client;
import java.util.*;
import com.google.gson.*;
import com.mojang.blaze3d.vertex.PoseStack;
import io.livetok.mc.text.MiniMessage;
import io.livetok.mod.*;
import net.fabricmc.fabric.api.client.rendering.v1.hud.*;
import net.minecraft.client.*;
import net.minecraft.client.gui.*;
import net.minecraft.client.renderer.*;
import net.minecraft.client.renderer.rendertype.*;
import net.minecraft.client.renderer.state.level.CameraRenderState;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.Identifier;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.level.ClipContext;
import net.minecraft.world.phys.*;
/** Cinemática de los ataques estelares: la cámara rodea el lugar, el cielo se vuelve espacio y salen las franjas con el nombre. */
public final class Cine {
    private Cine() {}
    private static final Identifier ESTRELLAS = Mundos.id("textures/fx/estrellas.png"), HALO = Mundos.id("textures/fx/halo.png"), CHISPA = Mundos.id("textures/fx/chispa.png");
    private static final int DATOS = 6, ENTRA = 14, SALE = 12;
    private static double[] k; private static double x, y, z, base, t0, cerca = 1, cercaAntes = 1; private static int dura, color; private static Component tit = Component.empty(), by = Component.empty();

    static void recibe(JsonObject o) {
        int t = (int) Cliente.n(o, "t", 0); JsonArray a = o.getAsJsonArray("k"); if (t <= 0 || a == null || a.size() < DATOS) { fin(); return; }
        k = new double[a.size() - a.size() % DATOS]; for (int i = 0; i < k.length; i++) k[i] = a.get(i).getAsDouble(); x = Cliente.n(o, "x", 0); y = Cliente.n(o, "y", 0); z = Cliente.n(o, "z", 0); base = Cliente.n(o, "a", 0); dura = t; t0 = Cliente.ahora(); color = Cliente.color(Cliente.s(o, "c")); cerca = cercaAntes = 1;
        Pantalla.yaDicho(Cliente.s(o, "n")); tit = MiniMessage.miniMessage().deserialize("<bold>" + Cliente.s(o, "n") + "</bold>").h; String q = Cliente.s(o, "by"); by = MiniMessage.miniMessage().deserialize(q.isEmpty() ? "" : "<white>de <bold>" + q + "</bold>").h;
    }
    static void fin() { k = null; }
    static boolean activa() { return k != null; }
    static int color() { return color; }
    private static double suave(double v) { v = Math.max(0, Math.min(1, v)); return v * v * (3 - 2 * v); }
    /** Cuánto manda la cinemática ahora mismo: 0 es la vista normal, 1 es solo la cinemática. */
    public static double fuerza() { if (k == null) return 0; double t = Cliente.ahora() - t0; return t < 0 || t > dura ? 0 : Math.min(suave(t / ENTRA), suave((dura - t) / SALE)); }
    /** El personaje espera quieto mientras no ve por dónde anda. */
    public static boolean quieto() { return fuerza() > .25; }
    /** La cámara ya está fuera del cuerpo: se ve al personaje y se esconden la mano y la mira. */
    public static boolean fuera() { return fuerza() > .1; }

    // ---------- cámara ----------
    /** Recorrido suave por los puntos: {ángulo, distancia, altura, altura a la que mira, acercamiento}. */
    private static double[] punto(double t) {
        int n = k.length / DATOS, i = 0; while (i < n - 2 && k[(i + 1) * DATOS] <= t) i++; double[] r = new double[DATOS - 1]; if (n == 1) { System.arraycopy(k, 1, r, 0, r.length); return r; }
        double a = k[i * DATOS], b = k[(i + 1) * DATOS], d = Math.max(1, b - a), f = Math.max(0, Math.min(1, (t - a) / d)), f2 = f * f, f3 = f2 * f;
        for (int e = 0; e < r.length; e++) { double p1 = k[i * DATOS + e + 1], p2 = k[(i + 1) * DATOS + e + 1], m1 = pend(i, e, n) * d, m2 = pend(i + 1, e, n) * d; r[e] = (2 * f3 - 3 * f2 + 1) * p1 + (f3 - 2 * f2 + f) * m1 + (3 * f2 - 2 * f3) * p2 + (f3 - f2) * m2; } return r;
    }
    private static double pend(int i, int e, int n) { if (i == 0 || i == n - 1) return 0; double a = (k[i * DATOS + e + 1] - k[(i - 1) * DATOS + e + 1]) / Math.max(1, k[i * DATOS] - k[(i - 1) * DATOS]), b = (k[(i + 1) * DATOS + e + 1] - k[i * DATOS + e + 1]) / Math.max(1, k[(i + 1) * DATOS] - k[i * DATOS]); return a * b <= 0 ? 0 : 2 * a * b / (a + b); }
    private static Vec3 lugar(double[] p, double f) { double a = Math.toRadians(base + p[0]); return new Vec3(x + Math.cos(a) * p[1] * f, y + p[3] + (p[2] - p[3]) * f, z + Math.sin(a) * p[1] * f); }
    /** Qué parte del camino entre lo que mira y la cámara está libre de bloques. */
    private static double libre(Minecraft mc, double[] p) { Vec3 a = new Vec3(x, y + p[3], z), b = lugar(p, 1); var h = mc.level.clip(new ClipContext(a, b, ClipContext.Block.VISUAL, ClipContext.Fluid.NONE, mc.player)); return h.getType() == HitResult.Type.MISS ? 1 : Math.max(.2, (h.getLocation().distanceTo(a) - 1.2) / Math.max(1, b.distanceTo(a))); }
    static void tick(Minecraft mc) {
        if (k == null) return; if (mc.level == null || Cliente.ahora() - t0 > dura) { fin(); return; } cercaAntes = cerca; double f = 1; if (mc.player != null) for (int i = 0; i <= 9; i += 3) f = Math.min(f, libre(mc, punto(Math.min(dura, Cliente.tick - t0 + i)))); cerca += (f - cerca) * (f < cerca ? .6 : .08);
    }
    /** {x, y, z, giro, inclinación} de la cámara en este instante, o nada si no hay cinemática. */
    public static double[] camara(Entity e, float parcial) {
        double q = Cliente.tick + parcial - t0; if (k == null || e == null || q < 0 || q > dura) return null; double f = Math.min(suave(q / ENTRA), suave((dura - q) / SALE)); double[] p = punto(q); Vec3 c = lugar(p, cercaAntes + (cerca - cercaAntes) * parcial), o = e.getEyePosition(parcial), v = new Vec3(x - c.x, y + p[3] - c.y, z - c.z);
        double yaw = Math.toDegrees(Math.atan2(-v.x, v.z)), pit = -Math.toDegrees(Math.atan2(v.y, Math.hypot(v.x, v.z))), y0 = e.getViewYRot(parcial), x0 = e.getViewXRot(parcial), d = yaw - y0; d -= 360 * Math.round(d / 360);
        return new double[] { o.x + (c.x - o.x) * f, o.y + (c.y - o.y) * f, o.z + (c.z - o.z) * f, y0 + d * f, x0 + (pit - x0) * f };
    }
    /** Por cuánto se multiplica el campo de visión. */
    public static float vision() { if (k == null) return 1; double f = fuerza(); return f <= 0 ? 1 : (float) (1 + (punto(Cliente.ahora() - t0)[4] - 1) * f); }

    // ---------- espacio ----------
    private static final int NU = 32, NV = 16; private static float[] ruido;
    private static double az(int a, int b, int c) { int h = a * 374761393 + b * 668265263 + c * 1274126177; h = (h ^ h >>> 13) * 1274126177; return ((h ^ h >>> 16) & 0xffff) / 65535.0; }
    private static double nube(double a, double b, double c) { double s = 0, w = .5; for (int o = 0; o < 4; o++) { int i = (int) Math.floor(a), j = (int) Math.floor(b), l = (int) Math.floor(c); double u = suave(a - i), v = suave(b - j), q = suave(c - l), r = 0; for (int e = 0; e < 8; e++) r += az(i + (e & 1), j + (e >> 1 & 1), l + (e >> 2) + o * 57) * ((e & 1) == 0 ? 1 - u : u) * ((e >> 1 & 1) == 0 ? 1 - v : v) * (e >> 2 == 0 ? 1 - q : q); s += r * w; w *= .5; a *= 2.1; b *= 2.1; c *= 2.1; } return s; }
    private static float[] dir(int i, int j) { double a = i * 2 * Math.PI / NU, b = Math.PI * j / NV - Math.PI / 2; return new float[] { (float) (Math.cos(a) * Math.cos(b)), (float) Math.sin(b), (float) (Math.sin(a) * Math.cos(b)) }; }
    /** Bóveda con nebulosas y estrellas alrededor de la cámara. Va antes que los demás efectos para no taparlos. */
    static void cielo(PoseStack p, CameraRenderState cam, SubmitNodeCollector o) {
        double f = fuerza(); if (f < .02) return; Minecraft mc = Minecraft.getInstance(); float r = Math.min(104, mc.options.getEffectiveRenderDistance() * 16 * .8f); double t = Cliente.ahora();
        if (ruido == null) { ruido = new float[(NU + 1) * (NV + 1) * 2]; for (int j = 0; j <= NV; j++) for (int i = 0; i <= NU; i++) { float[] d = dir(i % NU, j); int q = (j * (NU + 1) + i) * 2; ruido[q] = (float) Math.max(0, Math.min(1, (nube(d[0] * 2.2 + 9, d[1] * 2.2 + 9, d[2] * 2.2 + 9) - .4) * 3.6)); ruido[q + 1] = (float) Math.max(0, Math.min(1, (nube(d[0] * 1.7 + 31, d[1] * 1.7 + 31, d[2] * 1.7 + 31) - .4) * 3.2)); } }
        int a = (int) (Math.min(1, f * 1.15) * 255) << 24, frio = Pantalla.mezcla(color, 0x2a3cff, .55f); int[] c = new int[(NU + 1) * (NV + 1)]; for (int i = 0; i < c.length; i++) c[i] = a | Pantalla.mezcla(Pantalla.mezcla(0x04050f, frio, ruido[i * 2] * .5f), Pantalla.mezcla(color, 0xff4fd8, .35f), ruido[i * 2 + 1] * ruido[i * 2] * .55f);
        var capa = o.order(-2); capa.submitCustomGeometry(p, RenderTypes.eyes(HALO), (m, v) -> boveda((i, j, d) -> Escena.v(v, m, d[0] * r, d[1] * r, d[2] * r, .5f, .5f, c[j * (NU + 1) + i], Escena.PLENA)));
        int e = (int) (Math.min(1, f) * 235) << 24 | 0xffffff; float g = (float) (t * .00025); o.order(-1).submitCustomGeometry(p, RenderTypes.eyes(ESTRELLAS), (m, v) -> boveda((i, j, d) -> Escena.v(v, m, d[0] * r * .985f, d[1] * r * .985f, d[2] * r * .985f, i * 8f / NU + g, j * 4f / NV, e, Escena.PLENA)));
        for (int i = 0; i < 46; i++) { double h = az(i, 3, 1) * 2 * Math.PI, s = az(i, 7, 2) * 1.7 - .55, w = Math.cos(s), b = .55 + .45 * Math.sin(t * (.05 + az(i, 9, 4) * .1) + i); Escena.cartel(p, cam, o.order(-1), RenderTypes.eyes(i % 3 == 0 ? HALO : CHISPA), (float) (Math.cos(h) * w * r * .96), (float) (Math.sin(s) * r * .96), (float) (Math.sin(h) * w * r * .96), (float) (r * (.012 + az(i, 5, 6) * .026) * (.7 + .5 * b)), (int) (f * b * 255) << 24 | (i % 4 == 0 ? Pantalla.mezcla(color, 0xffffff, .5f) : i % 4 == 1 ? 0xbfe4ff : 0xffffff)); }
    }
    private interface Vert { void en(int i, int j, float[] d); }
    private static void boveda(Vert f) { for (int j = 0; j < NV; j++) for (int i = 0; i < NU; i++) { f.en(i, j, dir(i, j)); f.en(i + 1, j, dir(i + 1, j)); f.en(i + 1, j + 1, dir(i + 1, j + 1)); f.en(i, j + 1, dir(i, j + 1)); } }

    // ---------- pantalla ----------
    /** La interfaz del juego se aparta mientras dura. */
    static void registra() {
        for (Identifier i : List.of(VanillaHudElements.CROSSHAIR, VanillaHudElements.HOTBAR, VanillaHudElements.ARMOR_BAR, VanillaHudElements.HEALTH_BAR, VanillaHudElements.FOOD_BAR, VanillaHudElements.AIR_BAR, VanillaHudElements.MOUNT_HEALTH, VanillaHudElements.INFO_BAR, VanillaHudElements.INFO_BAR_FOREGROUND, VanillaHudElements.EXPERIENCE_LEVEL, VanillaHudElements.HELD_ITEM_TOOLTIP, VanillaHudElements.MOB_EFFECTS, VanillaHudElements.BOSS_BAR, VanillaHudElements.SCOREBOARD, VanillaHudElements.OVERLAY_MESSAGE))
            HudElementRegistry.replaceElement(i, h -> (g, d) -> { if (fuerza() < .3) h.extractRenderState(g, d); });
    }
    static void franjas(GuiGraphicsExtractor g, Font f, int w, int h) {
        double q = fuerza(); if (q < .02) return; double t = Cliente.ahora() - t0; int b = (int) Math.round(h * .115 * q); g.fill(0, 0, w, b, 0xff000000); g.fill(0, h - b, w, h, 0xff000000); int c = (int) (q * 200) << 24 | color; g.fill(0, b, w, b + 1, c); g.fill(0, h - b - 1, w, h - b, c);
        double e = suave((t - 8) / 12) * suave((dura - t - 4) / 10); if (e < .04) return; float s = Math.max(1.6f, h / 150f); int an = f.width(tit), alto = (int) (s * 9), px = (int) (w * .06 - 26 * (1 - e)), py = h - b - alto - 16; int al = (int) (e * 255) << 24;
        g.fillGradient(0, py - 14, w, h - b - 1, 0, (int) (e * 120) << 24); g.fill(px - 7, py - 1, px - 4, py + alto + (by.getString().isEmpty() ? 0 : 11), al | color); g.pose().pushMatrix(); g.pose().translate(px, py); g.pose().scale(s, s); g.text(f, tit, 0, 0, al | Pantalla.mezcla(color, 0xffffff, .72f), true); g.pose().popMatrix(); g.text(f, by, px, py + alto + 2, al | 0xffffff, true); g.fill(px, py - 4, px + (int) (an * s * e), py - 3, al | color);
    }
}
