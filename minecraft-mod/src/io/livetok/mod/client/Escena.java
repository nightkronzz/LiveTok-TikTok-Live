package io.livetok.mod.client;
import java.io.*;
import java.util.*;
import com.google.gson.JsonObject;
import com.mojang.blaze3d.vertex.*;
import io.livetok.mod.*;
import net.fabricmc.fabric.api.client.rendering.v1.level.LevelRenderContext;
import net.minecraft.client.Minecraft;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.client.renderer.*;
import net.minecraft.client.renderer.block.*;
import net.minecraft.client.renderer.block.model.*;
import net.minecraft.client.renderer.rendertype.*;
import net.minecraft.client.renderer.state.level.CameraRenderState;
import net.minecraft.client.renderer.texture.OverlayTexture;
import net.minecraft.commands.arguments.blocks.BlockStateParser;
import net.minecraft.core.*;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.Identifier;
import net.minecraft.util.LightCoordsUtil;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.levelgen.Heightmap;
import net.minecraft.world.phys.*;
import org.joml.*;
import java.lang.Math;
/** Lo que el mod dibuja dentro del mundo: personajes, círculos de aviso, ondas, bolas de fuego, haces y temblores. */
public final class Escena {
    private Escena() {}
    private static Identifier fx(String n) { return Mundos.id("textures/fx/" + n + ".png"); }
    private static final Identifier ARO = fx("aro"), GUIONES = fx("guiones"), RELLENO = fx("relleno"), ALERTA = fx("alerta"), HALO = fx("halo"), HUMO = fx("humo"), ONDA = fx("onda"), CHISPA = fx("chispa"), RAYO = fx("rayo");
    static final int PLENA = LightCoordsUtil.FULL_BRIGHT; private static final float K = (float) (Math.PI / 180);

    // ---------- personajes ----------
    private static final class Pieza { int g; float x, y, z, a, h, f, rx, ry, rz; final BlockModelRenderState m = new BlockModelRenderState(); BlockState b; boolean puesta; }
    private static final class Obj {
        int id, brillo, suyo, flash = -1; Mallas.Malla m; Mallas.Grupo[] gs; List<Pieza> ps; float[][] piv; float[] des; float ancho = 1; float radio = 3, luzMin = 11; double x, y, z, ax, ay, az, tm, dm = 2, nace; float[] de, a; double tp; int dp, estela; final ArrayDeque<double[]> huella = new ArrayDeque<>();
        double f(double t) { return Math.min(1, dm <= 0 ? 1 : (t - tm) / dm); } double px(double t) { double k = f(t); return ax + (x - ax) * k; } double py(double t) { double k = f(t); return ay + (y - ay) * k; } double pz(double t) { double k = f(t); return az + (z - az) * k; }
        float v(int i, float k) { float d = a[i] - de[i]; if (i < 3 || i > 3 && (i - 4) % 7 < 3) d -= 360 * Math.round(d / 360); return de[i] + d * k; }
        float k(double t) { return dp <= 0 ? 1 : (float) Math.max(0, Math.min(1, (t - tp) / dp)); }
        void pose(DataInputStream d, double t) throws IOException { int n = d.readByte(); float[] q = new float[a.length]; for (int i = 0; i < q.length; i++) q[i] = d.readFloat(); float k = k(t); float[] o = new float[a.length]; for (int i = 0; i < o.length; i++) o[i] = v(i, k); de = o; a = q; tp = t; dp = n; }
    }
    private static final Map<Integer, Obj> OBJ = new LinkedHashMap<>(); private static BlockModelResolver bloques;
    static void modelo(char t, DataInputStream d) throws IOException {
        int id = d.readInt(); double h = Cliente.ahora();
        if (t == '+') {
            Obj o = new Obj(); o.id = id; String nm = d.readUTF(); int rep = nm.indexOf('*'); float paso = rep > 0 ? Float.parseFloat(nm.substring(rep + 1)) : 0; o.m = Mallas.de(rep > 0 ? nm.substring(0, rep) : nm); o.estela = o.m == null ? 0 : ESTELA.getOrDefault(nm, 0); String def = d.readUTF(); o.ax = o.x = d.readDouble(); o.ay = o.y = d.readDouble(); o.az = o.z = d.readDouble(); o.brillo = d.readInt(); o.suyo = d.readInt(); int n = d.readUnsignedByte(); String[] g = new String[n]; for (int i = 0; i < n; i++) g[i] = d.readUTF(); o.a = new float[4 + n * 7]; o.de = o.a; o.nace = o.tm = h; o.piv = new float[n][3]; o.pose(d, h); o.de = o.a; o.dp = 0;
            for (String s : def.split(";")) if (s.trim().startsWith("@")) { String[] k = s.trim().substring(1).split("\\s+"); for (int i = 0; i < n; i++) if (g[i].equals(k[0])) for (int e = 0; e < 3; e++) o.piv[i][e] = Float.parseFloat(k[e + 1]); }
            if (o.m != null) { o.gs = new Mallas.Grupo[n]; for (int i = 0; i < n; i++) { o.gs[i] = o.m.gs.get(rep > 0 ? "g" : g[i]); if (g[i].equals("z")) o.flash = i; } if (rep > 0) { o.des = new float[n]; o.ancho = paso / 2.4f; for (int i = 0; i < n; i++) o.des[i] = (i - (n - 1) / 2f) * paso; } o.radio = o.m.radio * 1.8f + paso * n; }
            else { o.ps = new ArrayList<>(); List<String> l = Arrays.asList(g); for (String s : def.split(";")) { s = s.trim(); if (s.isEmpty() || s.startsWith("@")) continue; String[] k = s.split("\\s+"); int c = k[0].indexOf(':'); Pieza p = new Pieza(); p.g = l.indexOf(c > 0 ? k[0].substring(0, c) : ""); float[] v = new float[9]; for (int i = 1; i < k.length && i < 10; i++) v[i - 1] = Float.parseFloat(k[i]); p.x = v[0]; p.y = v[1]; p.z = v[2]; p.a = v[3]; p.h = v[4]; p.f = v[5]; p.rx = v[6]; p.ry = v[7]; p.rz = v[8]; p.b = bloque(k[0].substring(c + 1)); o.ps.add(p); o.radio = Math.max(o.radio, 2 * (Math.abs(p.x) + Math.abs(p.y) + Math.abs(p.z) + p.a + p.h + p.f)); } if (o.suyo >= 0 && !o.ps.isEmpty()) o.ps.get(0).b = Block.stateById(o.suyo); }
            OBJ.put(id, o); return;
        }
        Obj o = OBJ.get(id); if (o == null) return;
        switch (t) { case '~' -> o.pose(d, h); case '>' -> { double x = d.readDouble(), y = d.readDouble(), z = d.readDouble(); double a = o.px(h), b = o.py(h), c = o.pz(h); if (Math.abs(a - x) + Math.abs(b - y) + Math.abs(c - z) > 24) { a = x; b = y; c = z; } o.ax = a; o.ay = b; o.az = c; o.x = x; o.y = y; o.z = z; o.dm = Math.max(1, Math.min(4, h - o.tm)) * 1.15; o.tm = h; } case 'c' -> { o.suyo = d.readInt(); if (o.ps != null && !o.ps.isEmpty()) { o.ps.get(0).b = Block.stateById(o.suyo); o.ps.get(0).puesta = false; } } case 'b' -> o.brillo = d.readInt(); case '-' -> OBJ.remove(id); default -> { } }
    }
    private static BlockState bloque(String s) { try { return BlockStateParser.parseForBlock(BuiltInRegistries.BLOCK, s, false).blockState(); } catch (Exception e) { return net.minecraft.world.level.block.Blocks.STONE.defaultBlockState(); } }

    // ---------- efectos ----------
    private static final class Ef { String t; double x, y, z, x2, y2, z2, t0; float r; int d, c; long s; float[] p; float[] f; int[] l; boolean fijo; }
    private static final List<Ef> EF = new ArrayList<>(); private static final List<double[]> TEMBLOR = new ArrayList<>(); private static long serie;
    static void efecto(String t, JsonObject o) {
        double h = Cliente.ahora(); if (t.equals("sacude")) { TEMBLOR.add(new double[] { h, Cliente.n(o, "t", 10), Cliente.n(o, "f", .5) }); return; }
        Ef e = new Ef(); e.t = t; e.x = Cliente.n(o, "x", 0); e.y = Cliente.n(o, "y", 0); e.z = Cliente.n(o, "z", 0); e.x2 = Cliente.n(o, "x2", 0); e.y2 = Cliente.n(o, "y2", 0); e.z2 = Cliente.n(o, "z2", 0); e.r = (float) Cliente.n(o, "r", 2); e.d = Math.max(1, (int) Cliente.n(o, "t", 20)); e.c = Cliente.color(Cliente.s(o, "c")); e.t0 = h; e.s = ++serie * 7919; e.fijo = o.has("fijo"); if (o.has("p")) e.p = serieF(o, "p"); if (o.has("mv")) e.f = serieF(o, "mv"); if (o.has("l")) { float[] q = serieF(o, "l"); e.l = new int[q.length]; for (int i = 0; i < q.length; i++) e.l[i] = (int) q[i]; } if (EF.size() > 220) EF.remove(0); EF.add(e);
    }
    private static float[] serieF(JsonObject o, String k) { var a = o.getAsJsonArray(k); float[] r = new float[a.size()]; for (int i = 0; i < r.length; i++) r[i] = a.get(i).getAsFloat(); return r; }
    /** Las nubes de las explosiones del juego sobran: aquí las explosiones son nuestras. Si alguna llega suelta, se cambia por una bola de fuego. */
    public static boolean tapa(net.minecraft.core.particles.ParticleOptions q, double x, double y, double z) {
        // Pegadas a la cara no dejan ver: en primera persona solo se quedan las que están a un paso.
        var mc = Minecraft.getInstance(); if (q instanceof net.minecraft.core.particles.SimpleParticleType && Pantalla.jugando() && mc.player != null && mc.options.getCameraType().isFirstPerson() && mc.player.getEyePosition().distanceToSqr(x, y, z) < 3.2) return true;
        boolean g = q.getType() == net.minecraft.core.particles.ParticleTypes.EXPLOSION_EMITTER; if (!g && q.getType() != net.minecraft.core.particles.ParticleTypes.EXPLOSION || !Pantalla.jugando() && OBJ.isEmpty() && EF.isEmpty()) return false; double h = Cliente.ahora();
        for (Ef e : EF) if (e.t.equals("bola") && h - e.t0 < 14 && (e.x - x) * (e.x - x) + (e.y - y) * (e.y - y) + (e.z - z) * (e.z - z) < (e.r * 2 + 4) * (e.r * 2 + 4)) return true;
        Ef e = new Ef(); e.t = "bola"; e.x = x; e.y = y; e.z = z; e.r = g ? 2.6f : 1.1f; e.d = g ? 22 : 14; e.c = 0xff8a2e; e.t0 = h; e.s = ++serie * 7919; EF.add(e); return true;
    }
    static void tick(Minecraft mc) { double h = Cliente.ahora(); EF.removeIf(e -> h - e.t0 > e.d); TEMBLOR.removeIf(e -> h - e[0] > e[1]); if (mc.level == null) limpia(); for (Obj b : OBJ.values()) if (b.estela != 0) { double[] q = { b.px(h), b.py(h), b.pz(h) }; b.huella.addFirst(q); while (b.huella.size() > 14) b.huella.removeLast(); } }
    static void fin() { EF.clear(); TEMBLOR.clear(); }
    static void limpia() { OBJ.clear(); fin(); }
    /** Color de la estela que dejan los modelos que vuelan deprisa. */
    private static final Map<String, Integer> ESTELA = Map.of("meteoro", 0xff7a2a, "cometa", 0x7fdcff, "fenix", 0xffa02e, "espada", 0xffe9a0, "tridente", 0x66f0e0, "flecha", 0xffffff, "bomba", 0xff9a4a, "tiburon", 0x8fd8ff);
    /** Giro y empujón de la cámara en este instante: {yaw, pitch, arriba, lado}; null si no tiembla. */
    public static float[] sacudida(float parcial) {
        if (TEMBLOR.isEmpty()) return null; double h = Cliente.tick + parcial, f = 0; for (double[] e : TEMBLOR) { double k = 1 - (h - e[0]) / e[1]; if (k > 0) f += e[2] * k * k; } f = Math.min(2.4, f) * Minecraft.getInstance().options.screenEffectScale().get(); if (f < .01) return null;
        return new float[] { (float) (onda(h, 1) * f * 1.7), (float) (onda(h, 2) * f * 1.5), (float) (onda(h, 3) * f * .09), (float) (onda(h, 4) * f * .07) };
    }
    private static double onda(double t, int s) { return Math.sin(t * 2.9 + s * 1.7) * .5 + Math.sin(t * 5.3 + s * 4.1) * .32 + Math.sin(t * 8.9 + s * 2.3) * .18; }

    // ---------- dibujo ----------
    static void pinta(LevelRenderContext x) {
        if (OBJ.isEmpty() && EF.isEmpty() && !Cine.activa()) return; Minecraft mc = Minecraft.getInstance(); ClientLevel w = mc.level; if (w == null) return; Cliente.parcial = x.levelState().worldPartialTicks; double t = Cliente.ahora(); CameraRenderState cam = x.levelState().cameraRenderState; PoseStack p = x.poseStack(); SubmitNodeCollector o = x.submitNodeCollector(); if (Cine.activa()) Cine.cielo(p, cam, o);
        for (Obj b : OBJ.values()) if (b.estela != 0 && b.huella.size() > 2) estela(b, t, cam, p, o);
        for (Obj b : OBJ.values()) try { objeto(b, t, w, mc, cam, p, o); } catch (RuntimeException e) { LiveTok.LOG.warn("[LiveTok] Modelo: {}", e.toString()); OBJ.remove(b.id); break; }
        for (Ef e : EF) { double k = (t - e.t0) / e.d; if (k < 0 || k > 1) continue; p.pushPose(); p.translate(e.x - cam.pos.x, e.y - cam.pos.y, e.z - cam.pos.z); switch (e.t) { case "marca" -> marca(e, t, (float) k, cam, p, o); case "onda" -> ondaSuelo(e, (float) k, p, o); case "bola" -> bola(e, (float) k, cam, p, o); case "haz" -> haz(e, t, (float) k, cam, p, o); case "esfera" -> esfera(e, (float) k, cam, p, o); case "brillo" -> brillo(e, t, (float) k, cam, p, o); case "aspira" -> aspira(e, (float) k, cam, p, o); case "nebula" -> nebula(e, t, (float) k, cam, p, o); case "trazos" -> trazos(e, t, (float) k, cam, p, o); default -> { } } p.popPose(); }
    }
    private static void objeto(Obj b, double t, ClientLevel w, Minecraft mc, CameraRenderState cam, PoseStack p, SubmitNodeCollector o) {
        double x = b.px(t), y = b.py(t), z = b.pz(t); float k = b.k(t), esc = Math.max(.001f, b.v(3, k)), r = b.radio * esc; if (cam.cullFrustum != null && !cam.cullFrustum.isVisible(new AABB(x - r, y - r, z - r, x + r, y + r, z + r))) return;
        BlockPos bp = BlockPos.containing(x, y + .5, z); int l = w.isLoaded(bp) ? LightCoordsUtil.getLightCoords(w, bp) : PLENA, luz = LightCoordsUtil.pack(Math.max(12, LightCoordsUtil.block(l)), LightCoordsUtil.sky(l));
        p.pushPose(); p.translate(x - cam.pos.x, y - cam.pos.y, z - cam.pos.z); int suelo = w.getHeight(Heightmap.Types.MOTION_BLOCKING, Mth(x), Mth(z)); double alto = y - suelo; if (r > 1.2 && alto > .4 && alto < 40) { float s = (float) Math.min(6, r * .55) * (1 + (float) alto * .012f), a = (float) (.5 * (1 - alto / 40)); p.pushPose(); p.translate(0, -alto + .04, 0); llano(p, o, RenderTypes.entityTranslucent(HALO), s, 0, (int) (a * 255) << 24, luz); p.popPose(); }
        p.mulPose(new Matrix4f().rotateY(b.v(0, k) * K).rotateX(b.v(1, k) * K).rotateZ(b.v(2, k) * K).scale(esc));
        if (b.brillo != -1 && b.m != null) cartel(p, cam, o, RenderTypes.eyes(HALO), 0, r * .12f, 0, r * .55f, alfa(b.brillo, .55f));
        int n = b.piv.length; Matrix4f[] ms = new Matrix4f[n]; for (int i = 0; i < n; i++) { int q = 4 + i * 7; float[] v = b.piv[i]; ms[i] = new Matrix4f().translate(b.v(q + 3, k) + v[0], b.v(q + 4, k) + v[1], b.v(q + 5, k) + v[2]).rotateY(b.v(q + 1, k) * K).rotateX(b.v(q, k) * K).rotateZ(b.v(q + 2, k) * K).scale(Math.max(.001f, b.v(q + 6, k))).translate(-v[0], -v[1], -v[2]); if (b.des != null) ms[i].translateLocal(b.des[i], 0, 0).scale(b.ancho, 1, 1); }
        if (b.m != null) for (int i = 0, capa = b.flash >= 0 && b.v(4 + b.flash * 7 + 6, k) > .5f ? OverlayTexture.pack(12, OverlayTexture.WHITE_OVERLAY_V) : OverlayTexture.NO_OVERLAY; i < n; i++) { Mallas.Grupo g = b.gs[i]; if (g == null) continue; p.pushPose(); p.mulPose(ms[i]); for (int c = 0; c < 3; c++) { Mallas.Capa q = g.capas[c]; if (q == null) continue; boolean plana = c == 2; int lz = plana ? PLENA : luz; o.submitCustomGeometry(p, c == 1 ? RenderTypes.entityTranslucentCull(Mallas.TEX) : RenderTypes.entityCutoutCull(Mallas.TEX), (m, v) -> q.pinta(m, v, lz, plana, capa)); }
            float late = .92f + .08f * (float) Math.sin(t * .5 + b.id); for (Mallas.Halo h : g.halos) cartel(p, cam, o, RenderTypes.eyes(HALO), h.x(), h.y(), h.z(), h.t() / 2 * late, alfa(h.c(), (h.c() >>> 24) / 255f)); p.popPose(); }
        else { if (bloques == null) bloques = new BlockModelResolver(mc.getModelManager()); for (Pieza q : b.ps) { if (!q.puesta) { bloques.update(q.m, q.b, BlockDisplayContext.create()); q.puesta = true; } p.pushPose(); if (q.g >= 0) p.mulPose(ms[q.g]); p.mulPose(new Matrix4f().translate(q.x, q.y, q.z).rotateY(q.ry * K).rotateX(q.rx * K).rotateZ(q.rz * K).scale(q.a, q.h, q.f).translate(-.5f, -.5f, -.5f)); q.m.submit(p, o, PLENA, OverlayTexture.NO_OVERLAY, b.brillo == -1 ? 0 : 0xff000000 | b.brillo); p.popPose(); } }
        p.popPose();
    }
    private static int Mth(double v) { return (int) Math.floor(v); }
    private static int alfa(int c, float a) { return (int) (Math.max(0, Math.min(1, a)) * 255) << 24 | c & 0xffffff; }
    static void v(VertexConsumer o, PoseStack.Pose m, float x, float y, float z, float u, float w, int c, int luz) { o.addVertex(m, x, y, z).setColor(c).setUv(u, w).setOverlay(OverlayTexture.NO_OVERLAY).setLight(luz).setNormal(0, 1, 0); }
    /** Imagen tumbada en el suelo, girada. */
    private static void llano(PoseStack p, SubmitNodeCollector o, RenderType t, float r, float giro, int c, int luz) { if ((c >>> 24) < 4) return; float a = (float) Math.cos(giro) * r, b = (float) Math.sin(giro) * r; o.submitCustomGeometry(p, t, (m, q) -> { v(q, m, -a + b, 0, -b - a, 0, 0, c, luz); v(q, m, -a - b, 0, -b + a, 0, 1, c, luz); v(q, m, a - b, 0, b + a, 1, 1, c, luz); v(q, m, a + b, 0, b - a, 1, 0, c, luz); }); }
    /** Imagen que siempre mira a la cámara, dentro de la postura actual. */
    static void cartel(PoseStack p, CameraRenderState cam, OrderedSubmitNodeCollector o, RenderType t, float x, float y, float z, float r, int c) { cartel(p, cam, o, t, x, y, z, r, c, 0); }
    static void cartel(PoseStack p, CameraRenderState cam, OrderedSubmitNodeCollector o, RenderType t, float x, float y, float z, float r, int c, float giro) {
        Matrix4f m = p.last().pose(); Vector3f q = m.transformPosition(new Vector3f(x, y, z)); float s = r * m.getScale(new Vector3f()).x; Vector3f a = new Vector3f(s, 0, 0).rotateZ(giro).rotate(cam.orientation), b = new Vector3f(0, s, 0).rotateZ(giro).rotate(cam.orientation); PoseStack n = new PoseStack();
        o.submitCustomGeometry(n, t, (e, g) -> { v(g, e, q.x - a.x - b.x, q.y - a.y - b.y, q.z - a.z - b.z, 0, 1, c, PLENA); v(g, e, q.x + a.x - b.x, q.y + a.y - b.y, q.z + a.z - b.z, 1, 1, c, PLENA); v(g, e, q.x + a.x + b.x, q.y + a.y + b.y, q.z + a.z + b.z, 1, 0, c, PLENA); v(g, e, q.x - a.x + b.x, q.y - a.y + b.y, q.z - a.z + b.z, 0, 0, c, PLENA); });
    }
    private static float sale(float k) { return 1 - (1 - k) * (1 - k) * (1 - k); }
    private static void marca(Ef e, double t, float k, CameraRenderState cam, PoseStack p, SubmitNodeCollector o) {
        float entra = Math.min(1, k * 6), r = e.r * (1.25f - .25f * sale(entra)), fin = k > .72f ? (float) (.5 + .5 * Math.sin(t * 1.9)) : 0; int c = Pantalla.mezcla(e.c, 0xffffff, fin * .6f); float a = entra * (k > .95f ? (1 - k) * 20 : 1);
        p.translate(0, .03, 0); llano(p, o, RenderTypes.eyes(RELLENO), r * sale(k), 0, alfa(c, a * (.55f + fin * .25f)), PLENA); p.translate(0, .012, 0); llano(p, o, RenderTypes.eyes(ARO), r, 0, alfa(c, a), PLENA); p.translate(0, .012, 0); llano(p, o, RenderTypes.eyes(GUIONES), r * 1.02f, (float) t * .09f, alfa(c, a * .9f), PLENA);
        if (e.r > 1.2f) { p.translate(0, 1.5 + Math.sin(t * .35) * .16, 0); cartel(p, cam, o, RenderTypes.eyes(ALERTA), 0, 0, 0, Math.min(1.1f, .45f + e.r * .1f) * (1 + fin * .16f), alfa(c, a * .95f)); }
    }
    private static void ondaSuelo(Ef e, float k, PoseStack p, SubmitNodeCollector o) {
        float r = e.r * sale(k), a = (1 - k) * (1 - k); p.translate(0, .12, 0); llano(p, o, RenderTypes.eyes(ONDA), r, 0, alfa(e.c, a), PLENA); float h = (.5f + e.r * .09f) * (1 - k); int c = alfa(e.c, a * .55f), z = e.c & 0xffffff; if (h < .05f || a < .03f) return;
        o.submitCustomGeometry(p, RenderTypes.eyes(HALO), (m, q) -> { int n = 40; for (int i = 0; i < n; i++) { float g = (float) (i * 2 * Math.PI / n), f = (float) ((i + 1) * 2 * Math.PI / n), x = (float) Math.cos(g) * r, y = (float) Math.sin(g) * r, x2 = (float) Math.cos(f) * r, y2 = (float) Math.sin(f) * r; v(q, m, x, 0, y, .5f, .5f, c, PLENA); v(q, m, x2, 0, y2, .5f, .5f, c, PLENA); v(q, m, x2 * 1.04f, h, y2 * 1.04f, .5f, .5f, z, PLENA); v(q, m, x * 1.04f, h, y * 1.04f, .5f, .5f, z, PLENA); v(q, m, x * 1.04f, h, y * 1.04f, .5f, .5f, z, PLENA); v(q, m, x2 * 1.04f, h, y2 * 1.04f, .5f, .5f, z, PLENA); v(q, m, x2, 0, y2, .5f, .5f, c, PLENA); v(q, m, x, 0, y, .5f, .5f, c, PLENA); } });
    }
    private static double az(long s, int i) { long h = s * 1103515245L + i * 12345L + 77; h ^= h >>> 13; h *= 0x5bd1e995L; h ^= h >>> 15; return (h & 0xffff) / 65535.0; }
    private static void bola(Ef e, float k, CameraRenderState cam, PoseStack p, SubmitNodeCollector o) {
        float r = e.r; if (k < .4f) { float f = 1 - k / .4f; cartel(p, cam, o, RenderTypes.eyes(HALO), 0, r * .3f, 0, r * (2 + 1.6f * sale(k / .4f)), alfa(0xfff0c8, f)); cartel(p, cam, o, RenderTypes.eyes(HALO), 0, r * .3f, 0, r * 3.4f, alfa(e.c, f * .8f)); }
        int n = Math.min(26, 11 + (int) (r * 2.6f)); float[][] hs = new float[n][]; for (int i = 0; i < n; i++) { double g = az(e.s, i) * 6.283, s = Math.asin(az(e.s, i + 50) * 1.3 - .3), d = r * (.35 + .75 * az(e.s, i + 100)) * sale(k); float x = (float) (Math.cos(g) * Math.cos(s) * d), y = (float) (Math.sin(s) * d + k * k * r * .5), z = (float) (Math.sin(g) * Math.cos(s) * d), q = Math.max(0, Math.min(1, k * 1.35f - (float) az(e.s, i + 150) * .25f)), t = r * (.38f + .42f * (float) az(e.s, i + 200)) * (.5f + .75f * sale(k)); int c = q < .22f ? Pantalla.mezcla(0xfff3c0, 0xffb02e, q / .22f) : q < .5f ? Pantalla.mezcla(0xffb02e, e.c == 0xffffff ? 0xd9d9e0 : 0xd8421a, (q - .22f) / .28f) : Pantalla.mezcla(e.c == 0xffffff ? 0xd9d9e0 : 0xd8421a, 0x2c2a30, Math.min(1, (q - .5f) / .22f)); float vx = (float) (e.x + x - cam.pos.x), vy = (float) (e.y + y - cam.pos.y), vz = (float) (e.z + z - cam.pos.z); hs[i] = new float[] { x, y, z, t, Float.intBitsToFloat(c & 0xffffff), vx * vx + vy * vy + vz * vz, (float) az(e.s, i + 250) * 1.5f - .75f + k * ((i & 1) == 0 ? .5f : -.5f) }; }
        Arrays.sort(hs, (a, b) -> Float.compare(b[5], a[5])); for (float[] q : hs) cartel(p, cam, o, RenderTypes.eyes(HUMO), q[0], q[1], q[2], q[3], alfa(Float.floatToRawIntBits(q[4]), (k > .55f ? (1 - k) / .45f : 1) * .94f), q[6]);
        for (int i = 0; i < n; i++) { double g = az(e.s, i + 300) * 6.283, d = r * (1.1 + 1.5 * az(e.s, i + 350)) * sale(k), y = r * (.5 + 1.8 * az(e.s, i + 400)) * k - r * 2.6 * k * k; cartel(p, cam, o, RenderTypes.eyes(CHISPA), (float) (Math.cos(g) * d), (float) y, (float) (Math.sin(g) * d), .22f + r * .06f, alfa(0xffd27a, 1 - k)); }
    }
    private static void haz(Ef e, double t, float k, CameraRenderState cam, PoseStack p, SubmitNodeCollector o) {
        Vector3f d = new Vector3f((float) (e.x2 - e.x), (float) (e.y2 - e.y), (float) (e.z2 - e.z)), v = new Vector3f((float) (cam.pos.x - e.x), (float) (cam.pos.y - e.y), (float) (cam.pos.z - e.z)); if (e.f != null) { Vector3f q = new Vector3f(e.f[0], e.f[1], e.f[2]).mul(k); p.translate(q.x, q.y, q.z); v.sub(q); d.sub(q).add(e.f[3] * k, e.f[4] * k, e.f[5] * k); }
        Vector3f l = new Vector3f(d).cross(v); if (l.lengthSquared() < 1e-6) return; l.normalize(); float a = (e.fijo ? Math.min(1, (1 - k) * 5) : Math.min(1, k * 8) * Math.min(1, (1 - k) * 6)) * (.88f + .12f * (float) Math.sin(t * 2.3));
        for (int i = 0; i < 2; i++) { float w = e.r * (i == 0 ? 3.2f : 1.1f); int c = alfa(i == 0 ? e.c : 0xffffff, a * (i == 0 ? .85f : 1)); o.submitCustomGeometry(p, RenderTypes.eyes(RAYO), (m, q) -> { v(q, m, -l.x * w, -l.y * w, -l.z * w, 0, 0, c, PLENA); v(q, m, l.x * w, l.y * w, l.z * w, 1, 0, c, PLENA); v(q, m, d.x + l.x * w, d.y + l.y * w, d.z + l.z * w, 1, 1, c, PLENA); v(q, m, d.x - l.x * w, d.y - l.y * w, d.z - l.z * w, 0, 1, c, PLENA); v(q, m, d.x - l.x * w, d.y - l.y * w, d.z - l.z * w, 0, 1, c, PLENA); v(q, m, d.x + l.x * w, d.y + l.y * w, d.z + l.z * w, 1, 1, c, PLENA); v(q, m, l.x * w, l.y * w, l.z * w, 1, 0, c, PLENA); v(q, m, -l.x * w, -l.y * w, -l.z * w, 0, 0, c, PLENA); }); }
        cartel(p, cam, o, RenderTypes.eyes(HALO), 0, 0, 0, e.r * 5, alfa(e.c, a)); cartel(p, cam, o, RenderTypes.eyes(HALO), d.x, d.y, d.z, e.r * 7, alfa(e.c, a));
    }
    /** Cinta de luz por donde acaba de pasar. */
    private static void estela(Obj b, double t, CameraRenderState cam, PoseStack p, SubmitNodeCollector o) {
        List<double[]> h = new ArrayList<>(b.huella); h.add(0, new double[] { b.px(t), b.py(t), b.pz(t) }); double[] q = h.get(0), u = h.get(Math.min(5, h.size() - 1)); double vel = Math.sqrt((q[0] - u[0]) * (q[0] - u[0]) + (q[1] - u[1]) * (q[1] - u[1]) + (q[2] - u[2]) * (q[2] - u[2])) / 5; float fz = (float) Math.min(1, (vel - .25) / .5); if (fz <= 0 || b.m == null) return;
        float ancho = Math.min(4, b.m.radio * .62f * Math.max(.001f, b.v(3, b.k(t)))); int n = h.size(); float[][] pt = new float[n][]; for (int i = 0; i < n; i++) { double[] a = h.get(i); pt[i] = new float[] { (float) (a[0] - cam.pos.x), (float) (a[1] - cam.pos.y), (float) (a[2] - cam.pos.z) }; }
        float[][] ld = new float[n][]; for (int i = 0; i < n; i++) { float[] a = pt[Math.max(0, i - 1)], c = pt[Math.min(n - 1, i + 1)]; Vector3f l = new Vector3f(c[0] - a[0], c[1] - a[1], c[2] - a[2]).cross(pt[i][0], pt[i][1], pt[i][2]); if (l.lengthSquared() < 1e-6) l.set(0, 1, 0); l.normalize(); ld[i] = new float[] { l.x, l.y, l.z }; }
        for (int e = 0; e < 2; e++) { float w = ancho * (e == 0 ? 1.7f : .6f), al = fz * (e == 0 ? .75f : .9f); int c = e == 0 ? b.estela : Pantalla.mezcla(b.estela, 0xffffff, .7f); o.submitCustomGeometry(p, RenderTypes.eyes(RAYO), (m, v) -> { for (int i = 0; i < n - 1; i++) { float a = 1 - (float) i / (n - 1), z = 1 - (float) (i + 1) / (n - 1), wa = w * (.25f + .75f * a), wz = w * (.25f + .75f * z); int ca = alfa(c, i == 0 ? 0 : al * a * a), cz = alfa(c, al * z * z); float[] A = pt[i], B = pt[i + 1], L = ld[i], N = ld[i + 1]; for (int s = 1; s >= -1; s -= 2) { v(v, m, A[0] - L[0] * wa * s, A[1] - L[1] * wa * s, A[2] - L[2] * wa * s, 0, .5f, ca, PLENA); v(v, m, A[0] + L[0] * wa * s, A[1] + L[1] * wa * s, A[2] + L[2] * wa * s, 1, .5f, ca, PLENA); v(v, m, B[0] + N[0] * wz * s, B[1] + N[1] * wz * s, B[2] + N[2] * wz * s, 1, .5f, cz, PLENA); v(v, m, B[0] - N[0] * wz * s, B[1] - N[1] * wz * s, B[2] - N[2] * wz * s, 0, .5f, cz, PLENA); } } }); }
        if (fz > .3f) { p.pushPose(); p.translate(pt[0][0], pt[0][1], pt[0][2]); cartel(p, cam, o, RenderTypes.eyes(HALO), 0, 0, 0, ancho * 2.6f, alfa(b.estela, fz * .7f)); p.popPose(); }
    }
    /** Cúpula de energía que se abre: brilla más en el borde. */
    private static void esfera(Ef e, float k, CameraRenderState cam, PoseStack p, SubmitNodeCollector o) {
        float r = e.r * sale(k), a = (1 - k) * (1 - k); int nu = 28, nv = 14; Vector3f ojo = new Vector3f((float) (cam.pos.x - e.x), (float) (cam.pos.y - e.y), (float) (cam.pos.z - e.z)); float[][] g = new float[(nu + 1) * (nv + 1)][]; int[] c = new int[g.length];
        for (int j = 0; j <= nv; j++) for (int i = 0; i <= nu; i++) { double h = i * 2 * Math.PI / nu, b = Math.PI * j / nv - Math.PI / 2; float x = (float) (Math.cos(h) * Math.cos(b)), y = (float) Math.sin(b), z = (float) (Math.sin(h) * Math.cos(b)); Vector3f w = new Vector3f(ojo).sub(x * r, y * r, z * r); float f = 1 - Math.abs(w.dot(x, y, z)) / Math.max(.01f, w.length()); int q = j * (nu + 1) + i; g[q] = new float[] { x * r, y * r, z * r }; c[q] = alfa(Pantalla.mezcla(e.c, 0xffffff, f * f * .6f), a * (.1f + .9f * f * f * f)); }
        o.submitCustomGeometry(p, RenderTypes.eyes(HALO), (m, v) -> { for (int j = 0; j < nv; j++) for (int i = 0; i < nu; i++) { int[] q = { j * (nu + 1) + i, j * (nu + 1) + i + 1, (j + 1) * (nu + 1) + i + 1, (j + 1) * (nu + 1) + i }; for (int s = 0; s < 8; s++) { int n = q[s < 4 ? s : 7 - s]; v(v, m, g[n][0], g[n][1], g[n][2], .5f, .5f, c[n], PLENA); } } });
    }
    /** Luz que crece hasta su tamaño y luego se apaga. */
    private static void brillo(Ef e, double t, float k, CameraRenderState cam, PoseStack p, SubmitNodeCollector o) {
        float f = e.fijo ? sale(k) * Math.min(1, (1 - k) * 8) : (float) Math.sin(Math.PI * Math.min(1, k)), r = e.r * (.25f + .75f * f) * (.94f + .06f * (float) Math.sin(t * 1.7)); cartel(p, cam, o, RenderTypes.eyes(HALO), 0, 0, 0, r * 2.2f, alfa(e.c, f * .8f)); cartel(p, cam, o, RenderTypes.eyes(HALO), 0, 0, 0, r, alfa(0xffffff, f)); cartel(p, cam, o, RenderTypes.eyes(CHISPA), 0, 0, 0, r * 2.6f, alfa(Pantalla.mezcla(e.c, 0xffffff, .5f), f));
    }
    /** Hilos de luz que caen hacia un punto. */
    private static void aspira(Ef e, float k, CameraRenderState cam, PoseStack p, SubmitNodeCollector o) {
        Vector3f ojo = new Vector3f((float) (cam.pos.x - e.x), (float) (cam.pos.y - e.y), (float) (cam.pos.z - e.z));
        o.submitCustomGeometry(p, RenderTypes.eyes(RAYO), (m, q) -> { for (int i = 0; i < 34; i++) { float d = (float) az(e.s, i) * .45f, f = (k - d) / .55f; if (f <= 0 || f >= 1) continue; double g = az(e.s, i + 60) * 6.283, s = Math.asin(az(e.s, i + 120) * 2 - 1); Vector3f n = new Vector3f((float) (Math.cos(g) * Math.cos(s)), (float) Math.sin(s), (float) (Math.sin(g) * Math.cos(s))), a = new Vector3f(n).mul(e.r * (1 - f * f)), b = new Vector3f(n).mul(e.r * Math.min(1, 1 - f * f + .1f + .22f * f)), l = new Vector3f(n).cross(new Vector3f(ojo).sub(a)); if (l.lengthSquared() < 1e-6) continue; l.normalize(.05f + e.r * .009f); int c = alfa(Pantalla.mezcla(e.c, 0xffffff, (float) az(e.s, i + 200) * .7f), Math.min(1, f * 5)), z = c & 0xffffff; for (int u = 1; u >= -1; u -= 2) { v(q, m, a.x - l.x * u, a.y - l.y * u, a.z - l.z * u, 0, .5f, c, PLENA); v(q, m, a.x + l.x * u, a.y + l.y * u, a.z + l.z * u, 1, .5f, c, PLENA); v(q, m, b.x + l.x * u, b.y + l.y * u, b.z + l.z * u, 1, .5f, z, PLENA); v(q, m, b.x - l.x * u, b.y - l.y * u, b.z - l.z * u, 0, .5f, z, PLENA); } } });
    }
    /** Nube de gas de colores con estrellas que queda después de una supernova. */
    private static void nebula(Ef e, double t, float k, CameraRenderState cam, PoseStack p, SubmitNodeCollector o) {
        int[] cs = { e.c, 0x4a7dff, 0xff5fc8, 0x7df9ff, 0xffb14a }; float a = Math.min(1, k * 6) * (1 - k); for (int i = 0; i < 44; i++) { double g = az(e.s, i) * 6.283 + t * .004, s = Math.asin(az(e.s, i + 50) * 1.7 - .8), d = e.r * (.25 + .85 * az(e.s, i + 100)) * (.35 + .65 * sale(k)); cartel(p, cam, o, RenderTypes.eyes(HALO), (float) (Math.cos(g) * Math.cos(s) * d), (float) (Math.sin(s) * d * .7), (float) (Math.sin(g) * Math.cos(s) * d), e.r * (.3f + .35f * (float) az(e.s, i + 150)), alfa(cs[i % cs.length], a * .42f)); }
        for (int i = 0; i < 40; i++) { double g = az(e.s, i + 300) * 6.283, s = Math.asin(az(e.s, i + 350) * 1.8 - .85), d = e.r * (.4 + az(e.s, i + 400)) * sale(k); cartel(p, cam, o, RenderTypes.eyes(CHISPA), (float) (Math.cos(g) * Math.cos(s) * d), (float) (Math.sin(s) * d), (float) (Math.sin(g) * Math.cos(s) * d), .25f + (float) az(e.s, i + 450) * .55f, alfa(0xffffff, a * (.5f + .5f * (float) Math.sin(t * .4 + i)))); }
    }
    /** Constelación: las estrellas se encienden una a una y las unen líneas de luz. En «mv» va hacia dónde queda la derecha del dibujo. */
    private static void trazos(Ef e, double t, float k, CameraRenderState cam, PoseStack p, SubmitNodeCollector o) {
        if (e.p == null || e.l == null || e.f == null) return; int n = e.p.length / 2, nl = e.l.length / 2; float sal = Math.min(1, (1 - k) * 8), q = k / .62f; float[][] w = new float[n][]; for (int i = 0; i < n; i++) w[i] = new float[] { e.f[0] * e.p[i * 2] * e.r, e.p[i * 2 + 1] * e.r, e.f[2] * e.p[i * 2] * e.r };
        for (int i = 0; i < nl; i++) { float f = Math.max(0, Math.min(1, q * (nl + 2) - i - 1)); if (f <= 0) continue; float[] a = w[e.l[i * 2]], b = w[e.l[i * 2 + 1]]; Vector3f d = new Vector3f(b[0] - a[0], b[1] - a[1], b[2] - a[2]).mul(f), l = new Vector3f(d).cross((float) (cam.pos.x - e.x) - a[0], (float) (cam.pos.y - e.y) - a[1], (float) (cam.pos.z - e.z) - a[2]); if (l.lengthSquared() < 1e-6) continue; l.normalize(.13f * e.r); int c = alfa(Pantalla.mezcla(e.c, 0xffffff, .45f), sal * .95f); o.submitCustomGeometry(p, RenderTypes.eyes(RAYO), (m, v) -> { for (int u = 1; u >= -1; u -= 2) { v(v, m, a[0] - l.x * u, a[1] - l.y * u, a[2] - l.z * u, 0, .5f, c, PLENA); v(v, m, a[0] + l.x * u, a[1] + l.y * u, a[2] + l.z * u, 1, .5f, c, PLENA); v(v, m, a[0] + d.x + l.x * u, a[1] + d.y + l.y * u, a[2] + d.z + l.z * u, 1, .5f, c, PLENA); v(v, m, a[0] + d.x - l.x * u, a[1] + d.y - l.y * u, a[2] + d.z - l.z * u, 0, .5f, c, PLENA); } }); }
        for (int i = 0; i < n; i++) { float f = Math.max(0, Math.min(1, q * (n + 3) - i)); if (f <= 0) continue; float s = e.r * (.55f + .8f * (1 - f)) * (.85f + .15f * (float) Math.sin(t * .6 + i * 2)); cartel(p, cam, o, RenderTypes.eyes(HALO), w[i][0], w[i][1], w[i][2], s * 1.3f, alfa(e.c, sal * f * .9f)); cartel(p, cam, o, RenderTypes.eyes(CHISPA), w[i][0], w[i][1], w[i][2], s * 1.7f, alfa(0xffffff, sal * f)); }
    }
}
