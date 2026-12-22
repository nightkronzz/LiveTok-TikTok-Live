package io.livetok.mod.client;
import java.io.*;
import java.util.*;
import com.mojang.blaze3d.vertex.*;
import io.livetok.mod.*;
import net.minecraft.client.renderer.texture.OverlayTexture;
import net.minecraft.resources.Identifier;
/** Modelos 3D propios que lleva el mod. */
final class Mallas {
    private Mallas() {}
    static final Identifier TEX = Mundos.id("textures/modelos.png");
    /** Caras de una capa: posición, normal, textura y color de cada esquina. */
    static final class Capa { float[] p, n, u; int[] c; int v;
        void pinta(PoseStack.Pose m, VertexConsumer o, int luz, boolean plana, int capa) {
            for (int i = 0; i < v; i++) { int k = i * 3; o.addVertex(m, p[k], p[k + 1], p[k + 2]).setColor(c[i]).setUv(u[i * 2], u[i * 2 + 1]).setOverlay(capa).setLight(luz); if (plana) o.setNormal(0, 1, 0); else o.setNormal(m, n[k], n[k + 1], n[k + 2]); }
        } }
    record Halo(float x, float y, float z, float t, int c) {}
    static final class Grupo { float px, py, pz; final Capa[] capas = new Capa[3]; Halo[] halos; }
    static final class Malla { final Map<String, Grupo> gs = new HashMap<>(); float radio; }
    private static Map<String, Malla> todas;
    static Malla de(String n) { if (n.isEmpty()) return null; if (todas == null) todas = carga(); return todas.get(n); }
    private static Map<String, Malla> carga() {
        Map<String, Malla> r = new HashMap<>();
        try (InputStream f = Mallas.class.getResourceAsStream("/assets/livetok/modelos.bin"); DataInputStream d = new DataInputStream(new BufferedInputStream(Objects.requireNonNull(f), 1 << 16))) {
            for (int i = d.readInt(); i > 0; i--) { Malla m = new Malla(); r.put(d.readUTF(), m); for (int g = d.readUnsignedByte(); g > 0; g--) { Grupo q = new Grupo(); m.gs.put(d.readUTF(), q); q.px = d.readFloat(); q.py = d.readFloat(); q.pz = d.readFloat();
                for (int k = 0; k < 3; k++) { int n = d.readInt() * 4; if (n == 0) continue; Capa c = q.capas[k] = new Capa(); c.v = n; c.p = new float[n * 3]; c.n = new float[n * 3]; c.u = new float[n * 2]; c.c = new int[n]; for (int v = 0; v < n; v++) { for (int e = 0; e < 3; e++) c.p[v * 3 + e] = d.readShort() / 256f; for (int e = 0; e < 3; e++) c.n[v * 3 + e] = d.readByte() / 127f; c.u[v * 2] = d.readUnsignedShort() / 65535f; c.u[v * 2 + 1] = d.readUnsignedShort() / 65535f; int rgb = d.readUnsignedByte() << 16 | d.readUnsignedByte() << 8 | d.readUnsignedByte(); c.c[v] = d.readUnsignedByte() << 24 | rgb; m.radio = Math.max(m.radio, Math.max(Math.abs(c.p[v * 3]), Math.max(Math.abs(c.p[v * 3 + 1]), Math.abs(c.p[v * 3 + 2])))); } }
                q.halos = new Halo[d.readUnsignedByte()]; for (int k = 0; k < q.halos.length; k++) { float x = d.readFloat(), y = d.readFloat(), z = d.readFloat(), t = d.readFloat(); int rgb = d.readUnsignedByte() << 16 | d.readUnsignedByte() << 8 | d.readUnsignedByte(); q.halos[k] = new Halo(x, y, z, t, d.readUnsignedByte() << 24 | rgb); } } }
        } catch (IOException | NullPointerException e) { LiveTok.LOG.warn("[LiveTok] Modelos: {}", e.toString()); }
        return r;
    }
}
