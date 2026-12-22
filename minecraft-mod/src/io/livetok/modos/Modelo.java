package io.livetok.modos;

import io.livetok.mod.*;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

import io.livetok.mc.Location;
import io.livetok.mc.entity.BlockDisplay;
import io.livetok.mc.entity.Display;
import io.livetok.mc.entity.TextDisplay;
import org.joml.Matrix4f;

/**
 * Modelo 3D hecho con bloques (block display) y animado con interpolación: piezas agrupadas que giran sobre su eje.
 * Definición: «grupo:bloque cx cy cz ancho alto fondo [rx ry rz]; …» en bloques, con el frente hacia +Z.
 */
final class Modelo {
    static final class Pieza { BlockDisplay e; String g; float x, y, z, a, h, f, rx, ry, rz; }
    static final class Grupo { float px, py, pz, rx, ry, rz, x, y, z, s = 1; }
    final Motor m; final List<Pieza> ps = new ArrayList<>(); final Map<String, Grupo> gs = new HashMap<>();
    final int id = ++SERIE; private static int SERIE; private final String def; private final List<String> orden = new ArrayList<>(); private int brillo = -1, suyo = -1; private final boolean bloques; Location pos; float yaw, pitch, roll, esc = 1; TextDisplay nombre; float altoNombre; boolean vivo = true, fijo;

    Modelo(Motor m, Location at, float esc, String def) {
        this.m = m; this.def = def; bloques = at.getWorld().getPlayers().stream().anyMatch(p -> !Red.tiene(p)); pos = at.clone(); pos.setYaw(0); pos.setPitch(0); this.esc = esc;
        for (String s : def.split(";")) {
            s = s.trim(); if (s.isEmpty()) continue;
            if (s.startsWith("@")) { String[] k = s.substring(1).split("\\s+"); Grupo g = g(k[0]); g.px = Float.parseFloat(k[1]); g.py = Float.parseFloat(k[2]); g.pz = Float.parseFloat(k[3]); continue; }
            String[] k = s.split("\\s+"); int c = k[0].indexOf(':'); Pieza p = new Pieza();
            p.g = c > 0 ? k[0].substring(0, c) : ""; String bl = k[0].substring(c + 1); g(p.g);
            float[] v = new float[9]; for (int i = 1; i < k.length && i < 10; i++) v[i - 1] = Float.parseFloat(k[i]);
            p.x = v[0]; p.y = v[1]; p.z = v[2]; p.a = v[3]; p.h = v[4]; p.f = v[5]; p.rx = v[6]; p.ry = v[7]; p.rz = v[8];
            if (bloques) { p.e = pos.getWorld().spawn(pos, BlockDisplay.class, e -> { ((Capa) e.h).livetok$vainilla(true); e.setBlock(U.b(bl)); prepara(e); e.setTransformationMatrix(matriz(p)); }); m.marca(p.e); }
            ps.add(p); altoNombre = Math.max(altoNombre, p.y + p.h / 2);
        }
        orden.addAll(gs.keySet()); m.modelos.add(this); for (var p : pos.getWorld().getPlayers()) nace(p);
    }
    // ---------- envío a quien lleva el mod ----------
    private interface Escribe { void a(java.io.DataOutputStream o) throws java.io.IOException; }
    private static byte[] datos(Escribe e) { var b = new java.io.ByteArrayOutputStream(); try { e.a(new java.io.DataOutputStream(b)); } catch (java.io.IOException x) { throw new IllegalStateException(x); } return b.toByteArray(); }
    private void postura(java.io.DataOutputStream o, int ticks) throws java.io.IOException { o.writeByte(Math.min(127, ticks)); o.writeFloat(yaw); o.writeFloat(pitch); o.writeFloat(roll); o.writeFloat(esc); for (String k : orden) { Grupo g = gs.get(k); o.writeFloat(g.rx); o.writeFloat(g.ry); o.writeFloat(g.rz); o.writeFloat(g.x); o.writeFloat(g.y); o.writeFloat(g.z); o.writeFloat(g.s); } }
    void nace(io.livetok.mc.entity.Player p) { if (vivo && Red.tiene(p) && p.getWorld() == pos.getWorld()) Red.manda(p, "m+", datos(o -> { o.writeInt(id); o.writeUTF(Mo.nombre(def)); o.writeUTF(def); o.writeDouble(pos.getX()); o.writeDouble(pos.getY()); o.writeDouble(pos.getZ()); o.writeInt(brillo); o.writeInt(suyo); o.writeByte(orden.size()); for (String k : orden) o.writeUTF(k); postura(o, 0); })); }
    /** Cambia el bloque de la primera pieza (objetos que imitan un bloque del mundo). */
    void bloque(io.livetok.mc.block.data.BlockData b) { suyo = net.minecraft.world.level.block.Block.getId(b.s); manda("mc", o -> { o.writeInt(id); o.writeInt(suyo); }); if (bloques) ps.get(0).e.setBlock(b); }
    private void manda(String t, Escribe e) { byte[] b = null; for (var p : pos.getWorld().getPlayers()) if (Red.tiene(p)) { if (b == null) b = datos(e); Red.manda(p, t, b); } }
    static void prepara(Display e) { e.setPersistent(false); e.setBrightness(new Display.Brightness(15, 15)); e.setViewRange(6f); e.setShadowRadius(0); try { e.setTeleportDuration(3); } catch (Throwable x) { /* 1.20.2+ */ } }
    Grupo g(String n) { return gs.computeIfAbsent(n, k -> new Grupo()); }
    Modelo gira(String n, double rx, double ry, double rz) { Grupo g = g(n); g.rx = (float) rx; g.ry = (float) ry; g.rz = (float) rz; return this; }
    Modelo mueve(String n, double x, double y, double z) { Grupo g = g(n); g.x = (float) x; g.y = (float) y; g.z = (float) z; return this; }
    Modelo mira(double yaw, double pitch, double roll) { this.yaw = (float) yaw; this.pitch = (float) pitch; this.roll = (float) roll; return this; }
    /** Mira hacia una dirección del mundo. */
    Modelo hacia(io.livetok.mc.util.Vector v) { if (v.lengthSquared() > 1e-6) { yaw = (float) Math.toDegrees(Math.atan2(v.getX(), v.getZ())); pitch = (float) -Math.toDegrees(Math.atan2(v.getY(), Math.hypot(v.getX(), v.getZ()))); } return this; }
    Matrix4f matriz(Pieza p) {
        Grupo g = gs.get(p.g); float k = (float) (Math.PI / 180);
        Matrix4f x = new Matrix4f().rotateY(yaw * k).rotateX(pitch * k).rotateZ(roll * k).scale(Math.max(.001f, esc));
        x.translate(g.x + g.px, g.y + g.py, g.z + g.pz).rotateY(g.ry * k).rotateX(g.rx * k).rotateZ(g.rz * k).scale(g.s).translate(-g.px, -g.py, -g.pz);
        return x.translate(p.x, p.y, p.z).rotateY(p.ry * k).rotateX(p.rx * k).rotateZ(p.rz * k).scale(p.a, p.h, p.f).translate(-.5f, -.5f, -.5f);
    }
    /** Aplica la pose suavizada en «ticks». */
    Modelo pose(int ticks) { if (vivo) manda("m~", o -> { o.writeInt(id); postura(o, ticks); }); if (vivo && bloques) for (Pieza p : ps) { p.e.setInterpolationDelay(0); p.e.setInterpolationDuration(ticks); p.e.setTransformationMatrix(matriz(p)); } return this; }
    Modelo va(Location l) {
        if (!vivo) return this;
        pos = l.clone(); pos.setYaw(0); pos.setPitch(0);
        manda("m>", o -> { o.writeInt(id); o.writeDouble(pos.getX()); o.writeDouble(pos.getY()); o.writeDouble(pos.getZ()); });
        if (bloques) for (Pieza p : ps) p.e.teleport(pos);
        if (nombre != null) nombre.teleport(pos.clone().add(0, altoNombre * esc + .8, 0));
        return this;
    }
    Modelo llama(String by) {
        if (by == null || by.isEmpty()) return this;
        nombre = m.cartel(pos.clone().add(0, altoNombre * esc + .8, 0), "<bold>" + m.grad(U.limpia(by)) + "</bold>", Math.max(1.4f, Math.min(3f, esc * 1.4f)));
        try { nombre.setTeleportDuration(3); } catch (Throwable x) { /* nada */ }
        return this;
    }
    /** Pieza permanente de la arena: no frena la cola de regalos. */
    Modelo fija() { fijo = true; return this; }
    void brilla(io.livetok.mc.Color c) { brillo = c.asRGB(); manda("mb", o -> { o.writeInt(id); o.writeInt(brillo); }); if (bloques) for (Pieza p : ps) { p.e.setGlowing(true); p.e.setGlowColorOverride(c); } }
    void quitar() { if (vivo) manda("m-", o -> o.writeInt(id)); vivo = false; if (bloques) for (Pieza p : ps) p.e.remove(); if (nombre != null) nombre.remove(); m.modelos.remove(this); }
}