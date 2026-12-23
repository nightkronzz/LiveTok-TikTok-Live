package io.livetok.modos;

import io.livetok.mod.*;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;

import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import io.livetok.mc.Location;
import io.livetok.mc.block.data.BlockData;
import io.livetok.mc.entity.Player;
import io.livetok.mc.util.Vector;

/** Los ataques estelares: secuencias largas que bajan del cielo, cada una con su propia cinemática. Van de uno en uno. */
final class Estelar {
    record Ataque(String n, String color, int dura) {}
    static final List<String> TODOS = List.of("lanzaestelar", "fenix", "anillos", "espadaestelar", "prisma", "supernova");
    static final Map<String, Ataque> DATOS = Map.of(
        "lanzaestelar", new Ataque("Lanza estelar", "#5fd8ff", 122), "fenix", new Ataque("Fénix", "#ffa02e", 124), "anillos", new Ataque("Anillos de gravedad", "#b48cff", 116),
        "espadaestelar", new Ataque("Espada celestial", "#ffe08a", 112), "prisma", new Ataque("Prisma", "#ff7ad9", 116), "supernova", new Ataque("Supernova", "#ff8a4a", 138));
    private static final String[] ARCO = { "#ff5f6d", "#ffa64a", "#ffe45e", "#7dff8a", "#5ed8ff", "#b48cff" };
    /** Entre una cinemática y la siguiente se deja jugar un rato: los ataques que caen en medio se ven desde el jugador. */
    private static final int DESCANSO = 300;
    private final Fx fx; private final Motor m; private int libre, pasada = -DESCANSO; private double hondo;
    Estelar(Fx fx) { this.fx = fx; m = fx.m; }

    boolean ocupado() { return libre > m.tick; }
    /** Se corta lo que estuviera en marcha (fin o reinicio del modo). */
    void corta() { libre = 0; pasada = -DESCANSO; for (Player p : m.jugs()) Red.manda(p, "cine", Red.json("t", 0)); }
    /** «en» es el punto elegido; si falta, cae donde diga el modo. */
    void lanza(String e, int n, String by, Location en) {
        String antes = "";
        for (int i = 0; i < n; i++) {
            String q = e; if (e.equals("controlestelar")) do q = U.uno(TODOS.toArray(new String[0])); while (q.equals(antes)); antes = q;
            int t = Math.max(m.tick + 1, libre); if (t - m.tick > 3600) return; libre = t + DATOS.get(q).dura; String que = q, de = i == 0 ? by : ""; m.luego(t - m.tick, () -> empieza(que, de, en));
        }
    }
    private void empieza(String e, String by, Location en) {
        if (m.jug() == null || m.modo == null) return; Location s = en != null ? en.clone() : fx.suelo(fx.o().centro()), f = s; double r = U.lim(fx.o().radioArena() * .72, 4.5, 7.5); Ataque a = DATOS.get(e);
        double g = giro(s), pozo = pozo(s, r); Location arriba = s.clone().add(0, pozo, 0); double h = cielo(arriba); boolean cine = h >= 18 && cine(e, a, arriba, h, g, by); if (cine) f = arriba; else { pozo = 0; h = cielo(s); } hondo = pozo; double k = h / 30;
        switch (e) {
            case "lanzaestelar" -> lanzaEstelar(f, h, r, by); case "fenix" -> fenix(f, k, r, g, by); case "anillos" -> anillos(f, k, r, by);
            case "espadaestelar" -> espada(f, h, r, g, by); case "prisma" -> prisma(f, k, r, by); default -> supernova(f, k, r, by);
        }
        if (!cine) fx.marca(f, r, 50, a.color);
    }
    /** Dentro de un cráter o de una zanja las paredes taparían la cinemática: cuánto hay que subir para verla desde el borde. */
    private double pozo(Location f, double r) {
        if (!(fx.o() instanceof Modos4.Real || fx.o() instanceof Modos5.TntBox)) return 0; double[] v = new double[16];
        for (int i = 0; i < 16; i++) { Location l = en(f, i * Math.PI / 8, i % 2 == 0 ? r + 2 : r + 7, 1); int y = 0; for (int q = 0; q < 34; q++) { if (l.getBlock().getType().isSolid()) y = q + 1; l.add(0, 1, 0); } v[i] = y; }
        java.util.Arrays.sort(v); double y = Math.min(v[9], 26); return y < 4 || cielo(f) < y + 4 && y < 26 ? 0 : y;
    }
    /** Altura libre sobre el punto, hasta 30 bloques. */
    private double cielo(Location f) { Location l = f.clone().add(0, 2, 0); int i = 2; while (i < 30 && !l.getBlock().getType().isSolid()) { l.add(0, 1, 0); i++; } return Math.max(6, i); }
    /** Desde qué lado mira la cámara: el del jugador. */
    private double giro(Location f) { Player p = m.jug(); Vector v = p.getLocation().toVector().subtract(f.toVector()).setY(0); if (v.length() < 4) v = p.getLocation().getDirection().multiply(-1).setY(0); return v.lengthSquared() < .01 ? 0 : Math.toDegrees(Math.atan2(v.getZ(), v.getX())); }

    // ---------- cinemática ----------
    /** Puntos de la cámara: tick, ángulo, distancia, altura, altura a la que mira y campo de visión. */
    private static double[] recorrido(String e, double k) {
        return switch (e) {
            case "lanzaestelar" -> new double[] { 0, 0, 17, 5, 16 * k, 1, 30, 38, 24, 22 * k, 29 * k, .95, 58, 78, 21, 20 * k, 27 * k, .85, 68, 96, 27, 11, 12 * k, 1.1, 98, 150, 25, 8, 6, 1, 122, 178, 22, 7, 5, 1 };
            case "fenix" -> new double[] { 0, -8, 23, 3, 17 * k, 1, 36, 8, 25, 5, 19 * k, .9, 66, 46, 27, 13 * k, 17 * k, 1, 84, 84, 21, 5, 4, 1.12, 100, 112, 23, 7, 8 * k, 1, 124, 138, 24, 9, 14 * k, 1 };
            case "anillos" -> new double[] { 0, 0, 20, 4, 14 * k, 1, 30, 30, 18, 3, 7 * k, 1, 72, 116, 16, 5, 6 * k, .88, 84, 134, 21, 7, 2, 1.14, 116, 166, 22, 9, 2, 1 };
            case "espadaestelar" -> new double[] { 0, 0, 21, 2, 20 * k, 1, 26, 22, 22, 4, 21 * k, .95, 46, 34, 15, 3, 13 * k, .82, 56, 38, 16, 2.5, 11 * k, .8, 64, 48, 25, 5, 6, 1.15, 112, 120, 23, 9, 6, 1 };
            case "prisma" -> new double[] { 0, 0, 22, 6, 9 * k, 1, 30, 40, 23, 13 * k, 8 * k, 1, 60, 92, 22, 9, 5, .95, 92, 150, 20, 7, 5, .9, 102, 162, 26, 8, 4, 1.12, 116, 176, 24, 9, 3, 1 };
            default -> new double[] { 0, 0, 22, 4, 14 * k, 1, 34, 34, 20, 8, 14 * k, .95, 66, 74, 17, 11 * k, 14 * k, .85, 86, 86, 14, 12 * k, 14 * k, .7, 96, 96, 31, 9, 9 * k, 1.2, 138, 150, 28, 12, 6, 1 };
        };
    }
    static String ajuste() { return LiveTok.YO.cfg.has("cine") ? LiveTok.YO.cfg.get("cine").getAsString() : "on"; }
    private boolean cine(String e, Ataque a, Location f, double h, double g, String by) {
        String q = ajuste(); if (q.equals("off") || !q.equals("siempre") && m.tick - pasada < DESCANSO || m.estado != Motor.E.JUGANDO) return false; boolean hay = false; JsonArray k = new JsonArray(); for (double v : recorrido(e, h / 30)) k.add(Math.round(v * 100) / 100.0);
        JsonObject o = Red.json("x", f.getX(), "y", f.getY(), "z", f.getZ(), "a", g, "t", a.dura, "n", a.n, "by", U.limpia(by), "c", a.color); o.add("k", k);
        for (Player p : m.jugs()) if (Red.alDia(p) && p.getWorld() == f.getWorld() && p.getLocation().distance(f) < 70) { m.burbuja.put(p.getUniqueId(), Math.max(m.tick + a.dura + 30, m.burbuja.getOrDefault(p.getUniqueId(), 0))); Red.manda(p, "cine", o); hay = true; } if (hay) pasada = m.tick + a.dura; return hay;
    }

    // ---------- piezas comunes ----------
    private static double va(double v) { v = U.lim(v, 0.0, 1.0); return v * v * (3 - 2 * v); }
    private static Location en(Location f, double g, double r, double y) { return f.clone().add(Math.cos(g) * r, y, Math.sin(g) * r); }
    /** El golpe final: cúpula de luz, ondas, sacudida y rotura en tres anillos para que no caiga todo a la vez. */
    private void golpe(Location f, double r, String color, String by) {
        Red.esfera(f, r * 2.6, 22, color); Red.esfera(f, r * 1.5, 14, "#ffffff"); Red.onda(f, r * 2.8, 20, color); m.luego(4, () -> Red.onda(f, r * 2.1, 18, "#ffffff")); Red.brillo(f.clone().add(0, 1.5, 0), r * 1.4, 14, color, false);
        for (Player p : f.getWorld().getPlayers()) { double q = p.getLocation().distance(f); if (q < 60) { Red.sacude(p, 2.1 * (1 - q / 70), 26); Red.destello(p, "#ffffff", .3, 9); } }
        if (hondo > 0) Red.haz(f, f.clone().subtract(0, hondo, 0), r * .3, 26, color);
        U.son(f, "entity.generic.explode", 4, .55); U.son(f, "item.mace.smash_ground_heavy", 4, .6); m.boom(f.clone().add(0, .4, 0), r * .55, by, ""); m.luego(3, () -> fx.o().impacto(f.clone().add(0, .4, 0), r * .8, "")); m.luego(6, () -> fx.o().impacto(f.clone().add(0, .4, 0), r, ""));
    }
    private void rayoDe(Location a, Location b, double r, int t, String c) { Red.haz(a, b, r, t, c); }

    // ---------- los seis ataques ----------
    /** Una estación baja del espacio, despliega sus paneles, se carga y perfora el suelo con un haz. */
    private void lanzaEstelar(Location f, double h, double r, String by) {
        double k = Math.max(.35, 1.2 * h / 30), boca = 3.9 * k; Location s = f.clone().add(0, h - 2 * k, 0); Modelo x = new Modelo(m, s.clone().add(0, 16, 0), (float) k, Mo.ESTACION).llama(by); Modelo[] z = { null }; pliega(x, 1); x.pose(0); U.son(f, "block.beacon.activate", 4, .5); U.son(f, "block.portal.trigger", 2, .6);
        m.cada(1, 122, t -> {
            Location b = s.clone().subtract(0, boca, 0); if (t <= 28) x.va(s.clone().add(0, 16 * (1 - va(t / 28.0)), 0)); else if (t > 98) x.va(s.clone().add(0, 26 * Math.pow((t - 98) / 20.0, 2), 0));
            if (t % 2 == 0) { x.yaw = t * 1.3f; x.gira("a", 0, t < 40 ? t * 4 : 160 + (t - 40) * (t < 98 ? 13 : 6), 0); pliega(x, t < 98 ? 1 - va((t - 16) / 24.0) : va((t - 98) / 12.0)); x.pose(2); }
            if (t == 18) U.son(f, "block.piston.extend", 4, .5); if (t == 38) { U.son(f, "block.beacon.power_select", 4, .7); Red.aspira(b, 9 * k + 2, 30, "#5fd8ff"); Red.brillo(b, 2.4 * k + .4, 30, "#5fd8ff", true); }
            if (t >= 40 && t < 66 && t % 4 == 0) { for (int i = 0; i < 4; i++) { double g = Math.toRadians(-x.yaw + i * 90 + 90); rayoDe(en(s, g, 9.5 * k, 1.4 * k), b, .1 + (t - 40) * .008, 7, "#8fe6ff"); } U.son(f, "block.note_block.bit", 3, .6 + (t - 40) * .045); }
            if (t == 54) U.son(f, "entity.warden.sonic_charge", 4, 1.3);
            if (t == 66) { double q = (h - 2 * k - boca) / 40; z[0] = new Modelo(m, f, (float) Math.max(.2, q), Mo.LASER); z[0].pose(0); golpe(f, r * .8, "#5fd8ff", by); Red.haz(b, f, 1.5 * k + .4, 34, "#5fd8ff"); U.son(f, "entity.warden.sonic_boom", 4, .6); U.son(f, "block.beacon.deactivate", 4, .5); }
            if (t > 66 && t <= 98) { if (t % 3 == 0) { z[0].gira("a", 0, t * 16, 0).gira("c", 0, -t * 20, 0); z[0].pose(3); U.par(f, "lava", 8, 1, 0); U.par(f, "flame", 16, 1.2, .12); U.par(f, "end_rod", 6, .8, .16); }
                if (t % 8 == 0) { double hondo = (t - 66) * .13; fx.o().impacto(f.clone().add(0, -hondo, 0), Math.min(r, 2.6 + (t - 66) * .13), ""); Red.onda(f, r * 1.5, 14, "#9fe8ff"); for (Player p : f.getWorld().getPlayers()) if (p.getLocation().distance(f) < 50) Red.sacude(p, .9, 9); U.son(f, "block.fire.extinguish", 2, .5); U.son(f, "entity.generic.explode", 1.6, 1.3); } }
            if (t == 98) { z[0].quitar(); Red.brillo(b, 3 * k, 12, "#ffffff", false); U.son(f, "block.beacon.deactivate", 4, .8); } if (t >= 118) { x.quitar(); return false; } return true;
        });
    }
    private static void pliega(Modelo x, double q) { double a = 84 * q; x.gira("p1", -a, 0, 0).gira("p3", a, 0, 0).gira("p2", 0, 0, a).gira("p4", 0, 0, -a); }

    private static final double[] ESTRELLAS = { 0, 7.4, 1.5, 6.6, 0, 4.6, 0, 1.6, 0, -1.4, -3.4, 3.8, -6.8, 6.2, -10.6, 5.4, -7.4, 2.4, -3.8, .6, 3.4, 3.8, 6.8, 6.2, 10.6, 5.4, 7.4, 2.4, 3.8, .6, 0, -5.2, -2.6, -7.4, 2.6, -7.4, 0, -9 };
    private static final int[] LINEAS = { 1, 0, 0, 2, 2, 3, 3, 4, 2, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 3, 2, 10, 10, 11, 11, 12, 12, 13, 13, 14, 14, 3, 4, 15, 15, 16, 15, 17, 15, 18 };
    /** Las estrellas dibujan un ave, el dibujo cobra vida, da una vuelta y se lanza en picado. */
    private void fenix(Location f, double k, double r, double g, String by) {
        double a0 = Math.toRadians(g), alto = 19 * k; Location c = f.clone().add(0, alto, 0); Vector lado = new Vector(-Math.sin(a0), 0, Math.cos(a0)); Red.trazos(c, 1.05 * Math.max(.45, k), 46, "#ffa02e", lado, ESTRELLAS, LINEAS); U.son(f, "block.conduit.activate", 3, .7); Modelo[] x = { null, null }; Location[] ant = { c.clone(), null };
        m.cada(1, 124, t -> {
            if (t < 34 && t % 2 == 0) U.son(f, "block.amethyst_block.chime", 3, .6 + t * .035);
            if (t == 38) { x[0] = new Modelo(m, c, .3f, Mo.FENIX).llama(by); x[0].hacia(new Vector(Math.cos(a0), 0, Math.sin(a0))); x[0].pose(0); x[0].brilla(U.color("#ffa02e")); Red.esfera(c, 13 * k + 2, 20, "#ffa02e"); Red.brillo(c, 7, 18, "#ffd27a", false); U.son(f, "item.totem.use", 3, .8); U.son(f, "entity.ender_dragon.growl", 3, 1.7); for (Player p : f.getWorld().getPlayers()) if (p.getLocation().distance(f) < 60) Red.destello(p, "#ffc070", .28, 10); }
            if (t >= 38 && t < 86) {
                Modelo q = x[0]; q.esc = (float) (Math.max(.4, k) * (.3 + 1.15 * va((t - 38) / 12.0))); Location l; if (t < 72) { double v = (t - 38) / 34.0, an = a0 + v * Math.PI * 1.9, d = 11 * va(v * 1.7); l = en(f, an, d, alto + 4 * k * Math.sin(v * Math.PI) - 1.5 * v); ant[1] = l; } else { double v = (t - 72) / 14.0, w = v * v; l = ant[1].clone().add(f.toVector().subtract(ant[1].toVector()).multiply(w)); l.add(0, Math.sin(v * Math.PI) * 3 * k, 0); }
                Vector d = l.toVector().subtract(ant[0].toVector()); if (t > 39 && d.length() > .05) q.hacia(d); ant[0] = l; q.va(l); if (t % 2 == 0) { if (t < 72) { double al = Math.sin(t * .42) * 30; q.gira("i", 0, 0, al).gira("d", 0, 0, -al).gira("i2", 0, 0, al * .7).gira("d2", 0, 0, -al * .7).gira("t", Math.sin(t * .3) * 9, Math.sin(t * .24) * 13, 0); q.roll = -16; } else { q.gira("i", 0, 46, 14).gira("d", 0, -46, -14).gira("i2", 0, 34, 6).gira("d2", 0, -34, -6).gira("t", 0, 0, 0); q.roll = (t - 72) * 24; } q.pose(2); }
                U.par(l, "flame", 14, 1.1, .03); U.par(l, "lava", 2, .8, 0); if (t % 9 == 0) U.son(l, "entity.ender_dragon.flap", 3, 1.2); if (t == 72) { U.son(f, "entity.phantom.swoop", 4, .5); U.son(f, "entity.blaze.shoot", 4, .5); }
            }
            if (t == 86) { x[0].quitar(); golpe(f, r, "#ff8a2e", by); for (int i = 0; i < 10; i++) { double an = i * Math.PI / 5; int e = i; m.luego(2 + i, () -> { Location l = fx.suelo(en(f, an, r + 1.5, 0)); Red.haz(l, l.clone().add(0, 9, 0), .7, 20, e % 2 == 0 ? "#ff7a2a" : "#ffc04a"); U.par(l, "flame", 30, .3, .16); U.par(l, "lava", 6, .2, 0); U.son(l, "entity.blaze.shoot", 1.6, .8 + e * .06); }); } }
            if (t == 96) { x[1] = new Modelo(m, f.clone().add(0, 1, 0), .35f, Mo.FENIX); U.son(f, "item.totem.use", 2, 1.3); }
            if (t > 96) { double v = (t - 96) / 26.0; x[1].va(f.clone().add(Math.cos(v * 9) * 2.4, 1 + v * v * 30 * k, Math.sin(v * 9) * 2.4)); if (t % 2 == 0) { double al = Math.sin(t * .8) * 34; x[1].pitch = -72; x[1].yaw = t * 22; x[1].gira("i", 0, 0, al).gira("d", 0, 0, -al).gira("i2", 0, 0, al * .6).gira("d2", 0, 0, -al * .6).pose(2); } U.par(x[1].pos, "flame", 6, .3, .02); if (t >= 122) { x[1].quitar(); return false; } } return true;
        });
    }
    /** Tres anillos anulan la gravedad: el suelo se desprende y flota hasta que todo cae de golpe. */
    private void anillos(Location f, double k, double r, String by) {
        double alto = 6.2 * Math.max(.7, k); Location c = f.clone().add(0, alto, 0); float e = (float) (r / 4.1); Modelo x = new Modelo(m, c.clone().add(0, 24 * k, 0), e, Mo.ANILLOS).llama(by); x.pose(0); List<Modelo> bs = new ArrayList<>(); List<double[]> ps = new ArrayList<>(); U.son(f, "block.beacon.activate", 4, .6); U.son(f, "block.respawn_anchor.charge", 3, .5);
        m.cada(1, 116, t -> {
            if (t <= 28) x.va(c.clone().add(0, 24 * k * (1 - va(t / 28.0)), 0)); if (t % 2 == 0) { double q = va((t - 14) / 24.0) * (1 - va((t - 68) / 10.0)), v = t * 7; x.gira("a", v * .8 * q, t * 5, 0).gira("b", 0, -t * 7, v * 1.1 * q).gira("e", v * 1.5 * q, t * 9, v * .6 * q).mueve("a", 0, (1 - q) * 1.1 * (t < 60 ? 1 : 0), 0).mueve("e", 0, -(1 - q) * 1.1 * (t < 60 ? 1 : 0), 0); if (t < 78) x.pose(2); }
            if (t == 28) { Red.brillo(c, 3.2, 52, "#b48cff", true); Red.aspira(c, r * 1.8, 44, "#b48cff"); U.son(f, "entity.warden.sonic_charge", 4, .5); } if (t == 46) Red.aspira(c, r * 1.6, 36, "#7df9ff"); if (t >= 28 && t < 78 && t % 10 == 0) { U.son(f, "block.beacon.ambient", 3, .5 + (t - 28) * .02); Red.onda(f, r * 1.4, 16, "#b48cff"); }
            if (t >= 30 && t < 62 && t % 2 == 0) { double g = U.r(0, 6.283), d = Math.sqrt(U.R.nextDouble()) * r; Location s = fx.suelo(en(f, g, d, 0)).subtract(0, .5, 0); BlockData b = s.getBlock().getBlockData(); if (!b.getMaterial().isAir()) { Modelo q = new Modelo(m, s, (float) U.r(.7, 1.15), "a:stone 0 0 0 1 1 1"); q.bloque(b); bs.add(q); ps.add(new double[] { s.getX(), s.getY(), s.getZ(), U.r(2, alto + 2.5), U.r(-6, 6), U.r(-6, 6), t }); U.trozos(s.clone().add(0, .6, 0), b, 8, .3); } }
            for (int i = 0; i < bs.size(); i++) { double[] q = ps.get(i); double v = t < 80 ? va((t - q[6]) / 22.0) : Math.max(0, 1 - Math.pow((t - 80) / 4.0, 2)); if (t <= 84) { bs.get(i).va(new Location(f.getWorld(), q[0], q[1] + q[3] * v + (t < 80 ? Math.sin(t * .15 + i) * .15 : 0), q[2])); if (t % 2 == 0) bs.get(i).gira("a", (t - q[6]) * q[4], (t - q[6]) * q[5], 0).pose(2); } }
            if (t >= 32 && t < 78) for (Player p : m.jugs()) if (p.getWorld() == f.getWorld()) { double q = p.getLocation().toVector().setY(0).distance(f.toVector().setY(0)); if (q < r + 2) { U.vel(p, new Vector(0, p.getLocation().getY() < f.getY() + alto * .55 ? .16 : .035, 0)); p.setFallDistance(0); } }
            if (t == 76) { U.son(f, "block.beacon.power_select", 4, .5); x.gira("a", 0, 0, 0).gira("b", 0, 0, 0).gira("e", 0, 0, 0).mueve("a", 0, 0, 0).mueve("e", 0, 0, 0); x.pose(3); } if (t > 76 && t <= 80) x.va(c.clone().add(0, (t - 76) * .8, 0)); if (t > 80 && t <= 84) x.va(c.clone().add(0, 3.2 - (alto + 2.6) * Math.pow((t - 80) / 4.0, 2), 0));
            if (t == 84) { for (Modelo q : bs) { U.par(q.pos, "poof", 5, .3, .05); q.quitar(); } for (Player p : m.jugs()) if (p.getLocation().getY() > f.getY() + 1 && p.getLocation().distance(f) < r + 12) U.vel(p, new Vector(0, -1.2, 0)); golpe(f, r, "#b48cff", by); m.luego(8, () -> Red.onda(f, r * 3.4, 24, "#7df9ff")); U.son(f, "block.bell.resonate", 4, .5); }
            if (t > 88 && t % 2 == 0) { x.esc = (float) Math.max(.02, e * (1 - va((t - 88) / 18.0))); x.gira("a", 0, t * 14, 0).gira("b", 0, -t * 16, 0).gira("e", 0, t * 20, 0).pose(2); } if (t >= 108) { x.quitar(); return false; } return true;
        });
    }
    /** Se abre un portal, asoma una espada enorme, todo calla un instante y cae. */
    private void espada(Location f, double h, double r, double g, String by) {
        double k = Math.max(.35, h / 30), e = 1.3 * k, largo = 16.9 * e; Location c = f.clone().add(0, h - 1, 0); Modelo po = new Modelo(m, c, .05f, Mo.PORTAL).llama(by); Modelo[] x = { null }; po.pose(0); U.son(f, "block.end_portal.spawn", 3, .8); U.son(f, "block.portal.trigger", 3, .5);
        m.cada(1, 112, t -> {
            if (t % 2 == 0 && t < 88) { po.esc = (float) Math.max(.02, 1.45 * k * (t < 60 ? va(t / 18.0) : 1 - va((t - 70) / 14.0))); po.gira("a", 0, t * 4, 0).gira("b", 0, -t * 9, 0).pose(2); U.par(c, "portal", 14, 3, .6); } if (t == 88) po.quitar();
            if (t == 16) { Red.aspira(c, 12 * k, 30, "#c89bff"); Red.brillo(c, 5 * k, 40, "#ffe08a", true); } if (t == 20) { x[0] = new Modelo(m, c, .05f, Mo.ESPADA); x[0].yaw = (float) (90 - g - 60); x[0].pose(0); U.son(f, "item.trident.return", 4, .5); U.son(f, "block.bell.use", 3, .5); }
            if (t > 20 && t <= 46) { double q = va((t - 20) / 26.0); x[0].esc = (float) Math.max(.05, e * q); x[0].va(c.clone().subtract(0, largo * q, 0)); if (t % 2 == 0) x[0].pose(2); if (t % 6 == 0) U.son(f, "block.amethyst_block.resonate", 3, .5 + (t - 20) * .02); }
            Location punta = c.clone().subtract(0, largo, 0); if (t == 47) { Red.brillo(punta, 1.8, 10, "#ffffff", false); U.son(f, "block.amethyst_cluster.break", 4, .5); } if (t == 56) { U.son(f, "item.trident.riptide_3", 4, .5); Red.haz(c, f, .5, 6, "#ffe08a"); }
            if (t > 56 && t <= 61) { double v = Math.pow((t - 56) / 5.0, 1.6); x[0].va(punta.clone().add(0, -(punta.getY() - f.getY() + 3.4 * k) * v, 0)); }
            if (t == 61) { golpe(f, r, "#ffe08a", by); U.son(f, "block.anvil.land", 4, .5); U.son(f, "item.trident.thunder", 4, .7); U.son(f, "block.bell.resonate", 4, .6); for (int i = 0; i < 7; i++) { double a = i * Math.PI * 2 / 7 + .3; Location b = fx.suelo(en(f, a, r * 1.5, 0)); Red.haz(f.clone().add(0, .5, 0), b.add(0, .3, 0), .35, 30, i % 2 == 0 ? "#ffe08a" : "#ffffff"); } }
            if (t > 66 && t <= 94 && t % 6 == 0) fx.rayo(fx.suelo(en(f, U.r(0, 6.283), U.r(2, r), 0)), 1.8, ""); if (t > 61 && t < 98 && t % 2 == 0) U.par(f.clone().add(0, U.r(0, 9 * k), 0), "end_rod", 3, .7, .03);
            if (t >= 98) { x[0].va(x[0].pos.clone().add(0, .35, 0)); if (t % 2 == 0) { x[0].esc = (float) Math.max(.02, e * (1 - va((t - 98) / 12.0))); x[0].yaw += 18; x[0].pose(2); } U.par(x[0].pos.clone().add(0, 4 * k, 0), "end_rod", 8, .8, .08); if (t == 98) { U.son(f, "block.beacon.deactivate", 3, 1.4); Red.brillo(f.clone().add(0, 6 * k, 0), 5, 16, "#ffe08a", false); } if (t >= 110) { x[0].quitar(); return false; } } return true;
        });
    }
    /** Seis prismas giran, tejen una red de luz y barren el suelo hacia el centro. */
    private void prisma(Location f, double k, double r, String by) {
        int n = 6; double y0 = 5.5 * Math.max(.7, k), y1 = 14 * Math.max(.5, k), d0 = r + 2.5; Location c = f.clone().add(0, y1, 0); Modelo g = new Modelo(m, c, .1f, Mo.PRISMA).llama(by); List<Modelo> ps = new ArrayList<>(); for (int i = 0; i < n; i++) { Modelo q = new Modelo(m, en(f, i * Math.PI / 3, 26, y0 + 8), .85f, Mo.PRISMA); q.pose(0); ps.add(q); } g.pose(0); U.son(f, "block.amethyst_block.resonate", 4, .5);
        m.cada(1, 116, t -> {
            double fin = va((t - 92) / 7.0); if (t <= 100) for (int i = 0; i < n; i++) { Location a = punta(f, i, t, d0, y0); ps.get(i).va(a.clone().add(c.toVector().subtract(a.toVector()).multiply(fin))); if (t % 2 == 0) { double an = giroP(i, t); ps.get(i).mira(-Math.toDegrees(an) + 90, -18 * va((t - 46) / 6.0), 0).gira("a", 0, t * 9, 0); if (t > 92) ps.get(i).esc = (float) Math.max(.05, .85 * (1 - fin)); ps.get(i).pose(2); } }
            if (t % 2 == 0 && t < 104) { g.esc = (float) (2 * Math.max(.45, k) * va(t / 20.0) * (1 + .35 * fin)); g.gira("a", 0, -t * 6, Math.sin(t * .1) * 14); g.yaw = t * 3; g.pose(2); }
            if (t >= 20 && t < 92 && t % 4 == 0) for (int i = 0; i < n; i++) { Location a = punta(f, i, t, d0, y0), a2 = punta(f, i, t + 5, d0, y0), b = punta(f, i + 1, t, d0, y0), b2 = punta(f, i + 1, t + 5, d0, y0); if (t >= 20 + i * 3) Red.haz(a, b, a2, b2, .16, 5, ARCO[i]); if (t >= 34) Red.haz(a, c, a2, c, .12, 5, ARCO[i]); if (t >= 48) { Location s = barrido(f, i, t, r), s2 = barrido(f, i, t + 5, r); Red.haz(a, s, a2, s2, .42, 5, ARCO[i]); U.polvo(s.clone().add(0, .3, 0), U.color(ARCO[i]), 1.8, 6, .3); if ((t / 4 + i) % 3 == 0) { fx.o().impacto(s, 1.7, ""); U.par(s, "firework", 6, .2, .12); } } }
            if (t >= 20 && t < 40 && (t - 20) % 3 == 0) U.son(f, "block.amethyst_block.chime", 4, .6 + (t - 20) * .06); if (t == 48) { U.son(f, "entity.warden.sonic_boom", 3, 1.6); U.son(f, "block.beacon.power_select", 4, 1.3); } if (t >= 48 && t < 92 && t % 5 == 0) U.son(f, "block.beacon.ambient", 3, 1 + (t - 48) * .018);
            if (t == 82) Red.aspira(c, 11, 20, "#ff7ad9"); if (t == 99) { ps.forEach(Modelo::quitar); Red.haz(c, f, 2.6, 16, "#ffffff"); for (int i = 0; i < n; i++) { double a = i * Math.PI / 3; Red.haz(en(c, a, 1.6, 0), en(f, a, 1.6, 0), .7, 16, ARCO[i]); } golpe(f, r, "#ff7ad9", by); m.luego(3, () -> Red.esfera(f, r * 3, 24, "#7df9ff")); m.luego(6, () -> Red.esfera(f, r * 3.4, 26, "#ffe45e")); U.son(f, "block.glass.break", 4, .5); U.son(f, "entity.warden.sonic_boom", 4, .8); }
            if (t >= 102) { if (t % 2 == 0) { g.esc = (float) Math.max(.02, g.esc * .6); g.pose(2); } if (t >= 112) { g.quitar(); return false; } } return true;
        });
    }
    private static double giroP(int i, double t) { return i * Math.PI / 3 + t * .035 + Math.pow(Math.max(0, t - 40), 1.5) * .0022; }
    private static Location punta(Location f, int i, double t, double d, double y) { double q = va(t / 20.0); return en(f, giroP(i, t), 26 + (d - 26) * q, y + 8 * (1 - q) + Math.sin(t * .12 + i) * .4); }
    private static Location barrido(Location f, int i, double t, double r) { double q = va((t - 48) / 44.0); return en(f, giroP(i, t) + 1.9 * q + .5, r * (1 - q) + .3, .1); }

    /** Nace una estrella, crece, se hunde sobre sí misma y estalla dejando una nebulosa. */
    private void supernova(Location f, double k, double r, String by) {
        Location c = f.clone().add(0, 14 * k, 0); double e = 2.3 * Math.max(.4, k); Modelo x = new Modelo(m, c, .05f, Mo.ESTRELLA).llama(by); x.pose(0); x.brilla(U.color("#ffb04a")); Red.aspira(c, 15 * k, 34, "#ffd27a"); U.son(f, "block.beacon.activate", 4, .5); U.son(f, "entity.warden.heartbeat", 4, .5);
        m.cada(1, 138, t -> {
            if (t < 90 && t % 2 == 0) { double q = t < 34 ? va(t / 34.0) : t < 64 ? 1 + .05 * Math.sin(t * .8) + (t - 34) * .006 : Math.max(.05, 1.2 * (1 - va((t - 64) / 18.0))); double v = t * (t < 64 ? 3 : 3 + (t - 64) * .9); x.esc = (float) (e * q); x.gira("n", 0, v, 0).gira("a", v * .5, v * .8, 0).gira("b", 18, -v * 1.4, 24); x.pose(2); }
            if (t < 64 && t % 3 == 0) U.par(c, "flame", 12, 2.2 * k, .05); if (t >= 24 && t < 64 && t % 10 == 4) { U.son(f, "entity.warden.heartbeat", 4, .6 + (t - 24) * .01); Red.esfera(c, 7 * k + 1, 16, "#ff8a4a"); }
            if (t == 58) { Red.aspira(c, 17 * k, 30, "#ff8a4a"); U.son(f, "entity.warden.sonic_charge", 4, .5); } if (t == 66) Red.aspira(c, 14 * k, 24, "#ffffff"); if (t == 64) U.son(f, "block.respawn_anchor.deplete", 4, .5);
            if (t > 62 && t < 84) for (Player p : m.jugs()) if (!m.protegido(p) && p.getWorld() == f.getWorld() && p.getLocation().distance(f) < 16) U.vel(p, p.getVelocity().multiply(.8).add(U.plano(f.toVector().subtract(p.getLocation().toVector())).multiply(.09)));
            if (t == 82) { Red.brillo(c, 1.1, 10, "#bfe4ff", true); U.son(f, "block.amethyst_cluster.break", 3, 1.6); }
            if (t == 90) { x.quitar(); Red.esfera(c, 24 * k + 4, 30, "#ffffff"); Red.brillo(c, 16 * k, 20, "#ffd27a", false); Red.nebula(c, 15 * k + 2, 48, "#b48cff"); U.son(f, "entity.warden.sonic_boom", 4, .5); U.son(f, "entity.lightning_bolt.thunder", 4, .5); m.luego(4, () -> Red.esfera(c, 21 * k + 4, 30, "#ff8a4a")); m.luego(9, () -> Red.esfera(c, 18 * k + 4, 32, "#b48cff")); for (int i = 0; i < 9; i++) { double a = i * Math.PI * 2 / 9; Red.haz(c, fx.suelo(en(f, a, r, 0)), .3, 14, i % 2 == 0 ? "#ffd27a" : "#ff8a4a"); } }
            if (t == 94) { golpe(f, r * 1.12, "#ff8a4a", by); for (int i = 0; i < 6; i++) { double a = U.r(0, 6.283); m.luego(3 + i * 3, () -> m.boom(fx.suelo(en(f, a, r * .8, 0)), 2.2, "", "")); } } if (t > 94 && t % 4 == 0) U.par(f.clone().add(0, 5 * k, 0), "end_rod", 10, 5, .02); return t < 134;
        });
    }
}
