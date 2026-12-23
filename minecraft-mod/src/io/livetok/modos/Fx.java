package io.livetok.modos;

import io.livetok.mod.*;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.Iterator;
import java.util.List;
import java.util.Map;

import io.livetok.mc.Bukkit;
import io.livetok.mc.Color;
import io.livetok.mc.FireworkEffect;
import io.livetok.mc.Location;
import io.livetok.mc.Material;
import io.livetok.mc.block.Block;
import io.livetok.mc.block.data.BlockData;
import io.livetok.mc.entity.Arrow;
import io.livetok.mc.entity.Entity;
import io.livetok.mc.entity.Firework;
import io.livetok.mc.entity.LivingEntity;
import io.livetok.mc.entity.Player;
import io.livetok.mc.entity.TNTPrimed;
import io.livetok.mc.inventory.ItemStack;
import io.livetok.mc.util.Vector;

/** Efectos animados que sirven en todos los modos. Lo que rompen o empujan lo decide cada modo en impacto(). */
final class Fx {
    final Motor m; final Map<Block, Integer> temp = new HashMap<>();
    final Estelar estelar;
    Fx(Motor m) { this.m = m; estelar = new Estelar(this); }
    Modo o() { return m.modo; }

    // ---------- utilidades ----------
    /** Baja hasta el primer bloque sólido (o la altura del jugador si no hay). */
    Location suelo(Location l) {
        Location c = l.clone().add(0, 3, 0); int min = c.getWorld().getMinHeight();
        for (int i = 0; i < 45 && c.getBlockY() > min; i++) { if (c.getBlock().getType().isSolid() && c.getBlock().getType() != Material.BARRIER) { c.setY(c.getBlockY() + 1); return c; } c.subtract(0, 1, 0); }
        return l.clone();
    }
    Location techo(double h) { Location l = o().blanco(); double y = Math.max(l.getY(), m.jug() == null ? l.getY() : m.jug().getLocation().getY()); l.setY(y + h); if (o().mundoReal()) { l.setY(y + 1); for (int i = 1; i < h && !l.clone().add(0, 1, 0).getBlock().getType().isSolid(); i++) l.add(0, 1, 0); } return l; }
    /** Círculo en el suelo que avisa de dónde va a caer algo. */
    void marca(Location f, double r, int ticks, String color) { Location c = f.clone().add(0, .15, 0); Red.marca(c, r, ticks, color); if (c.getWorld().getPlayers().stream().allMatch(Red::tiene)) return; Color k = U.color(color); m.cada(4, ticks, t -> { double q = r * (1 - .75 * t / ticks); for (int i = 0; i < 28; i++) { double g = i * Math.PI / 14; U.polvo(c.clone().add(Math.cos(g) * r, 0, Math.sin(g) * r), k, 1.5, 1, 0); if (i % 2 == 0) U.polvo(c.clone().add(Math.cos(g) * q, 0, Math.sin(g) * q), k, .9, 1, 0); } return true; }); }
    Vector azar() { double a = U.r(0, Math.PI * 2); return new Vector(Math.cos(a), 0, Math.sin(a)); }
    interface P { void en(int t, Location l); }
    /** Mueve un modelo de A a B y avisa en cada paso y al llegar. */
    void vuela(Modelo x, Location a, Location b, int ticks, double arco, P paso, Runnable fin) {
        x.hacia(b.toVector().subtract(a.toVector()));
        m.cada(1, ticks + 2, t -> {
            double f = Math.min(1, (double) t / ticks); Location l = a.clone().add(b.toVector().subtract(a.toVector()).multiply(f)); l.add(0, Math.sin(f * Math.PI) * arco, 0); x.va(l);
            if (paso != null) paso.en(t, l); if (f >= 1) { if (fin != null) fin.run(); return false; } return true;
        });
    }
    void tiembla(Location c, double r, double f) { for (Player p : m.jugs()) if (p.getWorld() == c.getWorld() && p.getLocation().distance(c) < r && !m.protegido(p)) { try { p.playHurtAnimation(U.R.nextInt(360)); } catch (Throwable e) { /* 1.20+ */ } } }
    void pon(Block b, String id, int ticks) { if (!b.getType().isAir()) return; b.setBlockData(U.b(id), false); temp.put(b, m.tick + ticks); m.luego(ticks, () -> saca(b)); }
    void saca(Block b) { if (temp.remove(b) != null) { U.trozos(b.getLocation().add(.5, .5, .5), b.getBlockData(), 8, .2); b.setBlockData(U.AIRE, false); } }
    void restaura() { for (Iterator<Block> i = temp.keySet().iterator(); i.hasNext();) { i.next().setBlockData(U.AIRE, false); i.remove(); } }
    boolean caeEncima(Location l, double r) { return o().cerca(l, r) != null; }

    // ---------- reparto ----------
    void lanza(String e, int n, String by) {
        Player p = m.jug(); if (p == null) return;
        switch (e) {
            case "tnt": { int k = U.lim(n, 1, 100); for (int i = 0; i < k; i++) m.luego(1 + i * 2, () -> m.tnt(techo(6), by, U.ri(45, 62), 3, "")); return; }
            case "tntdebil": { int k = U.lim(n, 1, 60); for (int i = 0; i < k; i++) m.luego(1 + i * 2, () -> m.tnt(techo(5), by, U.ri(40, 55), 1.2, "")); return; }
            case "tntfalsa": { int k = U.lim(n, 1, 60); for (int i = 0; i < k; i++) m.luego(1 + i * 2, () -> m.tnt(techo(5), by, U.ri(45, 62), 1, "falsa")); return; }
            case "tntcohete": { int k = U.lim(n, 1, 30); for (int i = 0; i < k; i++) m.luego(1 + i * 6, () -> { TNTPrimed t = m.tnt(suelo(o().blanco()).add(0, 1, 0), by, 62, 3.6, ""); t.setVelocity(new Vector(U.r(-.12, .12), 1.5, U.r(-.12, .12))); U.son(t.getLocation(), "entity.firework_rocket.launch", 1.4, .7); m.cada(1, 30, q -> { U.par(t.getLocation(), "firework", 4, .1, .03); return t.isValid(); }); }); return; }
            case "tntpasos": { int k = U.lim(n, 1, 60); for (int i = 0; i < k; i++) m.luego(1 + i * 7, () -> { Player j = m.jug(); if (j != null) m.tnt(j.getLocation().add(0, .3, 0), by, 32, 2.6, ""); }); return; }
            case "tntanillo": { for (int v = 0; v < U.lim(n, 1, 6); v++) { final int vv = v; for (int i = 0; i < 12; i++) { double a = i * Math.PI / 6; m.luego(1 + v * 24 + i * 2, () -> { Location c = p.getLocation().add(Math.cos(a) * (3 + vv), 4, Math.sin(a) * (3 + vv)); m.tnt(c, by, 48, 2.8, ""); }); } } return; }
            case "supertnt": granTnt(1.5 + U.lim(n, 1, 40) * .08, 2.5 + U.lim(n, 1, 40) * .3, by); return;
            case "megatnt": for (int i = 0; i < U.lim(n, 1, 5); i++) m.luego(1 + i * 25, () -> granTnt(3.6, 6.5, by)); return;
            case "bombardero": for (int i = 0; i < U.lim(n, 1, 5); i++) m.luego(1 + i * 60, () -> bombardero(by)); return;
            case "meteorito": for (int i = 0; i < U.lim(n, 1, 25); i++) m.luego(1 + i * 9, () -> meteoro(1.1, 3.4, by, Mo.METEORO)); return;
            case "megameteorito": for (int i = 0; i < U.lim(n, 1, 5); i++) m.luego(1 + i * 45, () -> meteoro(3.4, 7, by, Mo.METEORO)); return;
            case "cometas": m.cada(7, U.lim(n, 1, 40) * 20, t -> { meteoro(.8, 2.2, t == 0 ? by : "", Mo.COMETA); return true; }); return;
            case "rayo": for (int i = 0; i < U.lim(n, 1, 40); i++) m.luego(1 + i * 7, () -> rayo(suelo(o().blanco()), 2.4, by)); return;
            case "zeus": for (int i = 0; i < U.lim(n, 1, 5); i++) m.luego(1 + i * 70, () -> zeus(by)); return;
            case "nuke": for (int i = 0; i < U.lim(n, 1, 3); i++) m.luego(1 + i * 130, () -> nuke(by)); return;
            case "megacreeper": for (int i = 0; i < U.lim(n, 1, 5); i++) m.luego(1 + i * 40, () -> creeper(by)); return;
            case "agujero": agujero(U.lim(n, 2, 30), by); return;
            case "tornado": tornado(U.lim(n, 2, 40), by); return;
            case "tsunami": for (int i = 0; i < U.lim(n, 1, 4); i++) m.luego(1 + i * 70, () -> tsunami(by)); return;
            case "terremoto": terremoto(U.lim(n, 2, 40), by); return;
            case "tormenta": tormenta(U.lim(n, 2, 60), by); return;
            case "volcan": volcan(U.lim(n, 2, 40), by); return;
            case "ovni": ovni(U.lim(n, 4, 30), by); return;
            case "laser": for (int i = 0; i < U.lim(n, 1, 5); i++) m.luego(1 + i * 60, () -> laser(by)); return;
            case "gusano": for (int i = 0; i < U.lim(n, 1, 6); i++) m.luego(1 + i * 40, () -> gusano(by)); return;
            case "tiburon": for (int i = 0; i < U.lim(n, 1, 8); i++) m.luego(1 + i * 26, () -> tiburon(by)); return;
            case "kraken": kraken(U.lim(n, 1, 8), by); return;
            case "dragon": for (int i = 0; i < U.lim(n, 1, 5); i++) m.luego(1 + i * 80, () -> dragon(by)); return;
            case "gato": gato(U.lim(n, 3, 30), by); return;
            case "pisoton": for (int i = 0; i < U.lim(n, 1, 12); i++) { final int q = i; m.luego(1 + i * 26, () -> cae(Mo.BOTA, 1.6, 4, q == 0 ? by : "", "entity.iron_golem.step", null)); } return;
            case "pala": for (int i = 0; i < U.lim(n, 1, 12); i++) { final int q = i; m.luego(1 + i * 28, () -> pala(q == 0 ? by : "")); } return;
            case "prensa": prensa(U.lim(n, 1, 8), by); return;
            case "garra": for (int i = 0; i < U.lim(n, 1, 12); i++) { final int q = i; m.luego(1 + i * 46, () -> garra(q == 0 ? by : "")); } return;
            case "bola": bola(U.lim(n, 1, 12), by); return;
            case "yunques": for (int i = 0; i < U.lim(n, 1, 60); i++) { final int q = i; m.luego(1 + i * 4, () -> cae("damaged_anvil 0 .75 0 1.5 1.5 1.5", 1, 1.7, q == 0 ? by : "", "block.anvil.land", null)); } return;
            case "guante": for (int i = 0; i < U.lim(n, 1, 10); i++) m.luego(1 + i * 22, () -> guante(by)); return;
            case "pelota": for (int i = 0; i < U.lim(n, 1, 10); i++) m.luego(1 + i * 18, () -> rueda(Mo.PELOTA, 1.8, by, "entity.slime.squish", false)); return;
            case "murcielago": for (int i = 0; i < U.lim(n, 1, 5); i++) m.luego(1 + i * 75, () -> murcielago(by)); return;
            case "flechas": flechas(U.lim(n, 1, 200), by, false); return;
            case "enderman": for (int i = 0; i < U.lim(n, 1, 10); i++) m.luego(1 + i * 10, () -> enderman(by)); return;
            case "prision": prision(U.lim(n, 1, 60), by); return;
            case "ciego": pocion("blindness", n, 1, "entity.elder_guardian.curse"); return;
            case "oscuridad": pocion("darkness", n, 1, "entity.warden.sonic_charge"); return;
            case "mareo": pocion("nausea", n + 2, 1, "entity.puffer_fish.blow_up"); return;
            case "lento": pocion("slowness", n, 3, "block.beacon.deactivate"); return;
            case "rapido": pocion("speed", n, 3, "block.beacon.power_select"); return;
            case "salto": pocion("jump_boost", n, 3, "entity.rabbit.jump"); return;
            case "luna": pocion("slow_falling", n, 1, "block.amethyst_block.resonate"); pocion("jump_boost", n, 5, "block.beacon.ambient"); return;
            case "congelar": congelar(U.lim(n, 1, 30)); return;
            case "calabaza": calabaza(U.lim(n, 1, 60)); return;
            case "telarana": telarana(U.lim(n, 1, 60)); return;
            case "empujon": for (int i = 0; i < U.lim(n, 1, 20); i++) m.luego(1 + i * 10, () -> { for (Player j : m.jugs()) if (!m.protegido(j)) { U.vel(j, azar().multiply(.95 * o().empuje()).setY(.42)); U.par(j.getLocation().add(0, 1, 0), "cloud", 14, .3, .1); U.sonP(j, "entity.player.attack.knockback", 1, .8); } }); return;
            case "lanzar": for (int i = 0; i < U.lim(n, 1, 10); i++) m.luego(1 + i * 30, () -> { for (Player j : m.jugs()) if (!m.protegido(j)) { U.vel(j, new Vector(U.r(-.2, .2), 1.5, U.r(-.2, .2))); U.par(j.getLocation(), "cloud", 30, .5, .15); U.sonP(j, "entity.breeze.wind_burst", 1, 1); } }); return;
            case "cohete": cohete(U.lim(n, 1, 5), by); return;
            case "burbuja": for (Player j : m.jugs()) { m.burbuja.put(j.getUniqueId(), Math.max(m.tick, m.burbuja.getOrDefault(j.getUniqueId(), 0)) + U.lim(n, 1, 300) * 20); U.sonP(j, "block.beacon.activate", 1, 1.6); U.par(j.getLocation().add(0, 1, 0), "end_rod", 40, .8, .05); } return;
            case "curar": for (Player j : m.jugs()) { j.setHealth(20); j.setFireTicks(0); j.setFreezeTicks(0); for (String q : new String[] { "slowness", "blindness", "darkness", "nausea", "poison", "wither", "weakness", "levitation", "mining_fatigue" }) U.sinPoc(j, q); j.setWalkSpeed(.2f); U.par(j.getLocation().add(0, 1.2, 0), "heart", 14, .6, .1); U.sonP(j, "entity.player.levelup", 1, 1.5); } return;
            case "tiempo": m.extra += n; if (m.cuenta >= 0) { m.num += n; m.cuentaTotal = Math.max(m.cuentaTotal, m.num); } num("+" + n + " s", "#ff6b6b"); U.sonP(p, "block.note_block.bass", 1, .7); return;
            case "menostiempo": m.extra -= n; if (m.cuenta >= 0) m.num = Math.max(1, m.num - n); num("-" + n + " s", "#7dff8a"); U.sonP(p, "block.note_block.chime", 1, 1.4); return;
            case "victoria": m.victorias += n; num("+" + n, "#ffd84d"); U.sonP(p, "ui.toast.challenge_complete", .8, 1.2); celebra(p.getLocation(), 2); return;
            case "menosvictoria": m.victorias = Math.max(0, m.victorias - n); num("-" + n, "#ff6b6b"); U.sonP(p, "entity.villager.no", 1, .8); return;
            case "vida": if (m.op("vidas") > 0) m.vidas += n; num("+" + n + " ❤", "#ff8fb8"); U.sonP(p, "entity.player.levelup", 1, 1.6); U.par(p.getLocation().add(0, 1, 0), "heart", 10, .5, .1); return;
            case "menosvida": for (int i = 0; i < n && m.estado == Motor.E.JUGANDO; i++) if (m.pierdeVida("una vida menos")) break; return;
            case "misterio": misterio(U.R.nextBoolean(), by); return;
            case "misteriobueno": misterio(true, by); return;
            case "misteriomalo": misterio(false, by); return;
            case "fuegos": celebra(p.getLocation(), U.lim(n, 1, 40)); return;
            case "fiesta": fiesta(U.lim(n, 1, 60)); return;
            case "lanzaestelar": case "fenix": case "anillos": case "espadaestelar": case "prisma": case "supernova": case "controlestelar": estelar.lanza(e, U.lim(n, 1, 10), by, null); return;
            default:
        }
    }

    /** Número 3D que sube junto al jugador. */
    void num(String s, String c) { Player p = m.jug(); if (p == null) return; var v = p.getEyeLocation().getDirection().setY(0); Location l = p.getEyeLocation().add(v.lengthSquared() < .01 ? new Vector(0, 0, 2) : v.normalize().multiply(2.6)); var e = m.cartel(l, "<" + c + "><bold>" + s + "</bold>", 2.4); m.cada(1, 30, t -> { e.teleport(l.clone().add(0, t * .035, 0)); if (t > 26) e.remove(); return t <= 26; }); }
    void pocion(String q, int s, int nivel, String son) { for (Player j : m.jugs()) { if (m.protegido(j) && !q.equals("speed") && !q.equals("jump_boost") && !q.equals("slow_falling")) continue; U.poc(j, q, U.lim(s, 1, 600), nivel); U.sonP(j, son, .8, 1.1); U.par(j.getLocation().add(0, 1, 0), "witch", 20, .4, .1); } }

    // ---------- cosas que caen ----------
    void granTnt(double esc, double r, String by) {
        Location l = techo(14), s = suelo(l); Modelo x = new Modelo(m, l, (float) esc, "tnt 0 .5 0 1 1 1;b:white_concrete 0 .5 0 1.03 1.03 1.03").llama(by); x.g("b").s = .01f; x.pose(0);
        U.son(l, "entity.tnt.primed", 2, .5); double[] v = { 0, l.getY() }; int fin = 74;
        m.cada(1, fin + 2, t -> {
            if (v[1] > s.getY()) { v[0] += .06; v[1] = Math.max(s.getY(), v[1] - v[0]); if (v[1] == s.getY()) { U.son(s, "block.anvil.land", .8, .5); tiembla(s, 12, 1); if (v[0] > .3) { v[0] = -.25; v[1] += .3; } } l.setY(v[1]); x.va(l); }
            U.par(l.clone().add(0, esc + .2, 0), "smoke", 3, .1, .02); int per = t > 50 ? 4 : t > 25 ? 8 : 14;
            if (t % per == 0) { boolean b = t / per % 2 == 0; x.g("b").s = b ? 1 : .01f; x.esc = (float) (esc * (b ? 1.08 + t * .002 : 1)); x.pose(2); U.son(l, "block.note_block.hat", 1, .8 + t * .012); }
            if (t >= fin) { x.quitar(); m.boom(l.clone().add(0, esc / 2, 0), r, by, ""); onda(l, r); return false; } return true;
        });
    }
    /** Onda expansiva en el suelo. */
    void onda(Location c, double r) { Red.onda(c, r * 1.6, 18, "#ffffff"); m.cada(1, 12, t -> { double q = r * (.3 + t / 9.0); for (int i = 0; i < 26; i++) { double a = i * Math.PI / 13; U.par(c.clone().add(Math.cos(a) * q, .3, Math.sin(a) * q), "cloud", 1, 0, 0); } return true; }); tiembla(c, r * 3, 1); }
    void meteoro(double esc, double r, String by, String def) {
        Location f = suelo(o().blanco()); Vector d = azar().multiply(U.r(16, 26)); Location a = f.clone().add(d).add(0, 30, 0); int tk = esc > 2 ? 34 : 22;
        Modelo x = new Modelo(m, a, (float) esc, def).llama(by); boolean hielo = def == Mo.COMETA; U.son(f, esc > 2 ? "entity.ender_dragon.growl" : "entity.blaze.shoot", 1.6, .6);
        marca(f, r, tk, hielo ? "#5ef2ff" : "#ff3b3b");
        vuela(x, a, f, tk, 0, (t, l) -> { if (t % 2 == 0) { x.gira("a", t * 17, t * 11, 0).pose(2); } U.par(l, hielo ? "end_rod" : "flame", (int) (8 * esc), .4 * esc, .04); U.par(l, hielo ? "snowflake" : "large_smoke", (int) (4 * esc), .4 * esc, .02); if (!hielo && esc > 2) U.par(l, "lava", 5, 1, 0); }, () -> { x.quitar(); m.boom(f.clone().add(0, .5, 0), r, by, ""); if (esc > 2) { onda(f, r); Red.esfera(f, r * 2.2, 18, "#ff8a2e"); } });
    }
    /** Objeto grande que cae, golpea y se levanta. */
    void cae(String def, double esc, double r, String by, String son, Runnable fin) {
        Location f = suelo(o().blanco()), a = f.clone().add(0, 18, 0); Modelo x = new Modelo(m, a, (float) esc, def).llama(by); x.yaw = U.ri(0, 3) * 90; x.pose(0);
        marca(f, r, 12, "#ff9d2e");
        m.cada(1, 40, t -> {
            if (t <= 10) { double q = t / 10.0; x.va(f.clone().add(0, 18 * (1 - q * q), 0)); if (t == 10) { U.son(f, son, 1.6, .6); U.son(f, "entity.generic.explode", .8, 1.4); U.par(f, "poof", 40, r * .4, .08); o().impacto(f.clone().add(0, .4, 0), r, by); onda(f, r); if (fin != null) fin.run(); } return true; }
            if (t < 18) return true; double q = (t - 18) / 10.0; x.va(f.clone().add(0, 22 * q * q, 0)); if (t >= 28) { x.quitar(); return false; } return true;
        });
    }
    void rayo(Location l, double r, String by) { l.getWorld().strikeLightningEffect(l); U.par(l, "electric_spark", 40, .6, .5); U.par(l, "flash", 1, 0, 0); o().impacto(l.clone().add(0, .3, 0), r, by); }

    void zeus(String by) {
        Location c = suelo(o().centro()), n = c.clone().add(0, 15, 0); double r = o().radioArena(); Modelo nube = new Modelo(m, n, 2.6f, Mo.NUBE).llama(by); U.son(c, "entity.lightning_bolt.thunder", 2, .6);
        m.cada(2, 66, t -> { nube.gira("a", 0, t * 2, Math.sin(t * .2) * 4).pose(2); U.par(n, "falling_water", 14, 4, 0);
            if (t >= 14 && t % 6 == 0 && t < 60) { Location f = suelo(c.clone().add(U.r(-r, r) * .8, 0, U.r(-r, r) * .8)); Red.haz(n.clone().subtract(0, 1.5, 0), f, .3, 9, "#ffe45e"); Modelo b = new Modelo(m, n, 1.6f, Mo.RAYO); vuela(b, n.clone().subtract(0, 4, 0), f, 5, 0, null, () -> { rayo(f, 2.8, by); m.luego(3, b::quitar); }); b.pitch = 0; b.pose(0); }
            if (t >= 64) { nube.quitar(); return false; } return true; });
    }
    void nuke(String by) {
        Location f = suelo(o().centro()), a = f.clone().add(0, 38, 0); double r = Math.max(7, Math.min(12, o().radioArena())); Modelo x = new Modelo(m, a, 1.5f, Mo.BOMBA).llama(by); x.pose(0);
        for (int i = 0; i < 6; i++) { int q = i; m.luego(1 + i * 9, () -> { U.son(f, "block.note_block.bit", 2, q % 2 == 0 ? 1.6 : 1.1); for (Player p : m.jugs()) m.titulo(p, "<#ff3b3b><bold>☢</bold>", "", 0, 6, 3); }); }
        m.cada(1, 60, t -> { double q = Math.min(1, t / 56.0); x.va(f.clone().add(0, 38 * (1 - q * q), 0)); if (t % 2 == 0) { x.yaw = t * 6; x.pose(2); } U.par(x.pos.clone().add(0, 8, 0), "smoke", 5, .3, .02);
            if (t < 56) return true; x.quitar(); hongo(f, r, by); return false; });
    }
    void hongo(Location f, double r, String by) {
        for (Player p : m.jugs()) U.poc(p, "blindness", .6, 1); U.par(f, "flash", 4, 1, 0); Red.esfera(f, r * 3, 26, "#ffd9a0"); Red.brillo(f.clone().add(0, 2, 0), r * 1.6, 18, "#ff8a2e", false); U.son(f, "entity.generic.explode", 3, .5); U.son(f, "entity.warden.sonic_boom", 2, .5); onda(f, r * 1.4);
        Modelo h = new Modelo(m, f, .2f, Mo.HONGO); m.luego(1, () -> { h.esc = (float) (r / 6.5); h.pose(22); });
        for (int i = 0; i < 4; i++) { int q = i; m.luego(1 + i * 4, () -> { o().impacto(f.clone().add(0, .4, 0), r * (q + 1) / 4, by); U.par(f.clone().add(0, 2, 0), "explosion_emitter", 2, r * .25 * (q + 1), 0); }); }
        m.cada(4, 80, t -> { h.gira("s", 0, t * 2, 0); if (t == 56) h.esc = .05f; h.pose(t == 56 ? 20 : 4); U.par(f.clone().add(0, r, 0), "campfire_cosy_smoke", 6, r * .4, .02); if (t >= 76) { h.quitar(); return false; } return true; });
    }
    void creeper(String by) {
        Player p = m.jug(); if (p == null) return; Vector d = azar(); Location f = suelo(p.getLocation()), a = f.clone().add(d.clone().multiply(Math.min(13, o().radioArena() + 4))); a.setY(f.getY());
        Modelo x = new Modelo(m, a, 2.2f, Mo.CREEPER + ";z:white_concrete 0 1.7 0 1.3 3 1.2").llama(by); x.g("z").s = .01f; x.hacia(d.clone().multiply(-1)); x.pose(0);
        m.cada(1, 90, t -> {
            Player j = m.jug(); if (j == null) { x.quitar(); return false; }
            if (t < 46) { Vector v = U.plano(j.getLocation().toVector().subtract(x.pos.toVector())); if (x.pos.distance(j.getLocation()) > 2.5) x.va(x.pos.clone().add(v.clone().multiply(.26))); if (t % 3 == 0) { x.hacia(v); double g = Math.sin(t * .5) * 28; x.gira("p1", g, 0, 0).gira("p2", -g, 0, 0).gira("c", 0, Math.sin(t * .2) * 10, 0).pose(3); } if (t % 8 == 0) { U.son(x.pos, "entity.iron_golem.step", 1.4, .6); tiembla(x.pos, 8, 1); } return true; }
            if (t == 46) U.son(x.pos, "entity.creeper.primed", 2, .5); int q = t - 46; if (q % 4 == 0) { x.esc = 2.2f * (1 + q * .012f); x.g("z").s = q / 4 % 2 == 0 ? 1 : .01f; x.pose(3); }
            if (q >= 34) { x.quitar(); m.boom(x.pos.clone().add(0, 1.5, 0), 6.5, by, ""); onda(x.pos, 7); for (int i = 0; i < 40; i++) m.escombro(x.pos.clone().add(U.r(-1, 1), U.r(1, 5), U.r(-1, 1)), U.b(i % 3 == 0 ? "green_concrete_powder" : "lime_concrete_powder"), x.pos); return false; } return true;
        });
    }

    // ---------- desastres ----------
    void agujero(int s, String by) {
        Location c = suelo(o().centro()).add(0, 6, 0);
        Modelo x = new Modelo(m, c, .1f, Mo.AGUJERO).llama(by); m.luego(1, () -> { x.esc = 1.7f; x.pose(12); }); U.son(c, "block.portal.trigger", 1.4, .5); int fin = s * 20;
        m.cada(2, fin + 14, t -> {
            x.gira("a", 14, t * 9, 8).gira("b", -10, t * 6, -6); x.pose(2); U.par(c, "portal", 24, 2, 1); if (t % 20 == 0) { U.son(c, "entity.warden.heartbeat", 1.6, .5); if (t < fin - 20) Red.aspira(c, 12, 30, "#b45cff"); }
            for (Player p : m.jugs()) if (!m.protegido(p) && p.getWorld() == c.getWorld()) { double q = p.getLocation().distance(c); if (q < 18) U.vel(p, p.getVelocity().multiply(.8).add(U.dir(p.getLocation(), c).multiply(.11 + .5 / Math.max(2, q)))); }
            if (t % 6 == 0) { Location f = suelo(c.clone().add(U.r(-7, 7), -3, U.r(-7, 7))).add(0, -.5, 0); Block b = f.getBlock(); BlockData bd = b.getBlockData(); if (!bd.getMaterial().isAir()) absorbe(f, bd, c); o().impacto(f, 1.7, ""); }
            if (t == fin) { x.esc = .05f; x.pose(8); } if (t >= fin + 10) { x.quitar(); U.par(c, "explosion_emitter", 1, 0, 0); Red.esfera(c, 13, 20, "#b45cff"); Red.brillo(c, 6, 14, "#b45cff", false); U.son(c, "entity.warden.sonic_boom", 1.5, .7); o().empujar(c, 14, 1.3, by); return false; } return true;
        });
    }
    void absorbe(Location f, BlockData b, Location c) { Modelo x = new Modelo(m, f, .9f, "a:stone 0 0 0 1 1 1"); x.bloque(b); m.cada(1, 16, t -> { double q = t / 14.0; x.va(f.clone().add(c.toVector().subtract(f.toVector()).multiply(q * q))); x.gira("a", t * 20, t * 15, 0); x.esc = (float) (.9 * (1 - q * .8)); x.pose(1); if (t >= 14) { x.quitar(); return false; } return true; }); }
    void tornado(int s, String by) {
        Location c = suelo(o().blanco()); 
        Modelo x = new Modelo(m, c, 1.15f, Mo.TORNADO).llama(by); double[] an = { U.r(0, 6) }; int fin = s * 20; double lim = o().radioArena(); Location cen = suelo(o().centro());
        m.cada(1, fin + 2, t -> {
            an[0] += U.r(-.22, .22); Vector v = new Vector(Math.cos(an[0]), 0, Math.sin(an[0])).multiply(.2); Location n = x.pos.clone().add(v); if (n.toVector().setY(0).distance(cen.toVector().setY(0)) > lim) { an[0] = Math.atan2(cen.getZ() - n.getZ(), cen.getX() - n.getX()); } else { if (t % 6 == 0) n.setY(suelo(n).getY()); x.va(n); }
            if (t % 2 == 0) { for (int h = 0; h < 9; h++) x.gira("n" + h, 0, t * (26 - h * 1.4), 0).mueve("n" + h, Math.sin(t * .12 + h * .5) * h * .07, 0, Math.cos(t * .1 + h * .5) * h * .07); x.pose(2); U.par(x.pos.clone().add(0, 1, 0), "cloud", 6, .8, .12); }
            if (t % 10 == 0) { o().impacto(x.pos.clone().add(0, .2, 0), 2.3, ""); U.son(x.pos, "item.elytra.flying", .5, 1.4); }
            for (Player p : m.jugs()) if (!m.protegido(p) && p.getWorld() == x.pos.getWorld()) { double q = p.getLocation().distance(x.pos.clone().add(0, 3, 0)); if (q < 4.5) { Vector r = U.plano(p.getLocation().toVector().subtract(x.pos.toVector())); U.vel(p, new Vector(-r.getZ(), .55, r.getX()).multiply(.75)); } else if (q < 10) U.vel(p, p.getVelocity().add(U.plano(x.pos.toVector().subtract(p.getLocation().toVector())).multiply(.045))); }
            if (t >= fin) { x.quitar(); return false; } return true;
        });
    }
    void tsunami(String by) {
        Location c = suelo(o().centro()); double r = o().radioArena() + 4; int ej = U.R.nextInt(4); Vector d = new Vector(ej == 0 ? 1 : ej == 1 ? -1 : 0, 0, ej == 2 ? 1 : ej == 3 ? -1 : 0), lado = new Vector(-d.getZ(), 0, d.getX()); int nc = (int) Math.min(14, r / 1.2);
        Location a = c.clone().subtract(d.clone().multiply(r + 8)); Modelo x = new Modelo(m, a, 1, Mo.ola(nc, r)).llama(by); x.hacia(d); x.pose(0); U.son(c, "entity.player.splash.high_speed", 2, .5); U.son(c, "ambient.underwater.enter", 2, .6); int tk = (int) ((2 * r + 16) / .45);
        m.cada(1, tk + 2, t -> {
            x.va(a.clone().add(d.clone().multiply(t * .45))); if (t % 3 == 0) { for (int i = 0; i < nc; i++) x.mueve("g" + i, 0, Math.sin(t * .2 + i * .7) * .5 - .2, 0); x.pose(3); }
            for (int i = 0; i < 4; i++) U.par(x.pos.clone().add(lado.clone().multiply(U.r(-r, r))).add(0, U.r(0, 5), 0), "splash", 14, .8, .2); if (t % 10 == 0) U.son(x.pos, "weather.rain", 2, .5);
            if (t % 4 == 0) for (double k = -r; k <= r; k += 3) o().impacto(x.pos.clone().add(lado.clone().multiply(k)).add(0, .8, 0), 2, "");
            for (Player p : m.jugs()) if (!m.protegido(p)) { Vector v = p.getLocation().toVector().subtract(x.pos.toVector()); double ad = v.dot(d); if (Math.abs(ad) < 1.6 && v.getY() < 5 && v.getY() > -2) U.vel(p, d.clone().multiply(.95 * o().empuje()).setY(.35)); }
            if (t >= tk) { x.quitar(); return false; } return true;
        });
    }
    void terremoto(int s, String by) {
        Location c = suelo(o().centro()); double r = o().radioArena(); U.son(c, "entity.warden.dig", 2, .5);
        m.cada(3, s * 20, t -> {
            for (Player p : m.jugs()) { if (m.protegido(p)) continue; if (o().pisa(p)) U.vel(p, new Vector(U.r(-.16, .16), U.r(0, .16), U.r(-.16, .16))); if (t % 6 == 0) tiembla(p.getLocation(), 2, 1); }
            for (int i = 0; i < 3; i++) { Location f = suelo(c.clone().add(U.r(-r, r), 0, U.r(-r, r))); BlockData b = f.clone().subtract(0, 1, 0).getBlock().getBlockData(); if (b.getMaterial().isAir()) continue; Modelo x = new Modelo(m, f, 1, "a:stone 0 -.5 0 1 1 1"); x.bloque(b); m.cada(1, 14, q -> { x.va(f.clone().add(0, Math.sin(q / 12.0 * Math.PI) * 1.3, 0)); x.gira("a", q * 6, 0, q * 5).pose(1); if (q >= 12) x.quitar(); return q < 12; }); U.trozos(f, b, 10, .4); }
            if (t % 12 == 0) { o().impacto(suelo(c.clone().add(U.r(-r, r), 0, U.r(-r, r))), 2.2, by); U.son(c, "entity.generic.explode", .7, .5); U.son(c, "block.stone.break", 2, .5); } return true;
        });
    }
    void tormenta(int s, String by) {
        Location c = suelo(o().centro()); double r = o().radioArena(); List<Modelo> ns = new ArrayList<>(); for (int i = 0; i < 4; i++) ns.add(new Modelo(m, c.clone().add(U.r(-r, r), 14 + i * 1.5, U.r(-r, r)), 2.2f, Mo.NUBE)); ns.get(0).llama(by);
        for (Player p : m.jugs()) p.setPlayerWeather(io.livetok.mc.WeatherType.DOWNFALL); int fin = s * 20;
        m.cada(4, fin + 4, t -> { for (int i = 0; i < 4; i++) ns.get(i).va(ns.get(i).pos.clone().add(Math.sin(t * .02 + i) * .2, 0, Math.cos(t * .02 + i) * .2)); for (int i = 0; i < 4; i++) U.par(ns.get(i).pos, "falling_water", 20, 3, 0); if (t % 20 == 0) rayo(suelo(c.clone().add(U.r(-r, r), 0, U.r(-r, r))), 2.4, by); if (t % 8 == 0) for (Player p : m.jugs()) if (!m.protegido(p)) U.vel(p, p.getVelocity().add(new Vector(Math.sin(t * .03) * .1, 0, Math.cos(t * .03) * .1)));
            if (t >= fin) { ns.forEach(Modelo::quitar); for (Player p : m.jugs()) p.resetPlayerWeather(); return false; } return true; });
    }
    void volcan(int s, String by) {
        Location c = suelo(o().centro()); double r = o().radioArena(); Location f = c.clone().add(azar().multiply(r + 7)); f.setY(c.getY() - 5); Modelo x = new Modelo(m, f, 1.5f, Mo.VOLCAN).llama(by); U.son(c, "entity.warden.emerge", 2, .5); int fin = 30 + s * 20;
        m.cada(1, fin + 24, t -> {
            if (t <= 30) { x.va(f.clone().add(0, t / 30.0 * 5, 0)); U.par(x.pos, "large_smoke", 10, 3, .05); return true; }
            Location b = x.pos.clone().add(0, 6.6, 0); if (t < fin) { U.par(b, "lava", 6, .8, 0); U.par(b, "flame", 14, .6, .12); U.par(b, "large_smoke", 6, .6, .06); if (t % 9 == 0) { Location d = suelo(o().blanco()); Modelo q = new Modelo(m, b, .8f, Mo.METEORO); U.son(b, "entity.generic.explode", 1, .7); vuela(q, b, d, 26, 9, (k, l) -> { U.par(l, "flame", 5, .2, .02); if (k % 3 == 0) q.gira("a", k * 20, k * 9, 0).pose(3); }, () -> { q.quitar(); m.boom(d, 2.6, by, ""); }); } return true; }
            x.va(f.clone().add(0, 5 - (t - fin) * .3, 0)); if (t >= fin + 20) { x.quitar(); return false; } return true;
        });
    }
    void ovni(int s, String by) {
        Player p = m.jug(); if (p == null) return; Location a = p.getLocation().add(24, 22, 24); Modelo x = new Modelo(m, a, 1.3f, Mo.OVNI).llama(by); x.g("r").s = .001f; x.pose(0); int fin = s * 20; boolean[] rapto = { false }; U.son(p.getLocation(), "block.beacon.ambient", 2, 1.8);
        m.cada(1, fin + 30, t -> {
            Player j = m.jug(); if (j == null) { x.quitar(); return false; } Location d = j.getLocation().add(0, rapto[0] ? 5.5 : 9, 0); if (t >= fin) d = x.pos.clone().add(3, 4, 3); if (rapto[0] && t < fin) d = x.pos.clone().add(Math.sin(t * .05) * .25, .02, Math.cos(t * .05) * .25);
            x.va(x.pos.clone().add(d.toVector().subtract(x.pos.toVector()).multiply(t < 25 ? .14 : .1))); if (t % 2 == 0) { x.gira("a", 0, t * 7, 0); x.roll = (float) Math.sin(t * .1) * 6; x.pose(2); }
            if (t == 34) { rapto[0] = !m.protegido(j); x.g("r").s = 1; x.pose(6); U.son(j.getLocation(), "block.portal.trigger", 1, 1.6); }
            if (rapto[0] && t > 34 && t < fin) { Location q = x.pos.clone().subtract(0, 4.2, 0); U.vel(j, q.toVector().subtract(j.getLocation().toVector()).multiply(.25)); j.setFallDistance(0); U.par(j.getLocation(), "end_rod", 4, .5, .02); if (t % 14 == 0) U.sonP(j, "block.note_block.bit", 1, 1.2 + (t / 14 % 5) * .15); }
            if (t == fin) { x.g("r").s = .001f; x.pose(5); if (rapto[0]) { U.vel(j, azar().multiply(1.1).setY(.4)); U.sonP(j, "entity.enderman.teleport", 1, .6); } } if (t >= fin + 28) { x.quitar(); return false; } return true;
        });
    }
    void laser(String by) {
        Location c = suelo(o().centro()); double r = o().radioArena(); Vector d = azar(); Location a = c.clone().subtract(d.clone().multiply(r)); Modelo x = new Modelo(m, a.clone(), 1, Mo.LASER).llama(by); x.g("a").s = .001f; x.g("b").s = .001f; x.pose(0); U.son(c, "block.beacon.activate", 2, 1.8);
        if (x.nombre != null) x.nombre.teleport(a.clone().add(0, 6, 0));
        m.cada(1, 80, t -> { if (t == 1) Red.aspira(a.clone().add(0, 3, 0), 9, 20, "#ff4a4a"); if (t == 20) { x.g("a").s = 1; x.g("b").s = 1; x.pose(3); Red.esfera(a, 8, 14, "#ff4a4a"); U.son(c, "entity.warden.sonic_boom", 2, 1.2); } if (t > 20) { x.va(a.clone().add(d.clone().multiply(2 * r * (t - 20) / 54.0))); if (x.nombre != null) x.nombre.teleport(x.pos.clone().add(2, 5, 0)); Location f = suelo(x.pos.clone().add(0, 2, 0)); U.par(f, "lava", 5, .6, 0); U.par(f, "flame", 12, .7, .08); if (t % 3 == 0) { o().impacto(f.clone().add(0, -.4, 0), 2.6, by); U.son(f, "block.fire.extinguish", 1, .5); x.gira("a", 0, t * 14, 0).pose(3); } } if (t >= 76) { x.quitar(); return false; } return true; });
    }

    // ---------- bichos gigantes ----------
    /** Cadena de segmentos que sigue un arco (gusano). */
    void gusano(String by) {
        Location f = suelo(o().blanco()); Vector d = azar(); double r = 9; int n = 11; Modelo x = new Modelo(m, f, 1.25f, Mo.gusano(n)).llama(by); for (int i = 0; i < n; i++) x.mueve("s" + i, 0, -30, 0); x.pose(0); U.son(f, "entity.warden.emerge", 2, .7); boolean[] g = { false, false };
        m.cada(1, 95, t -> {
            for (int i = 0; i < n; i++) { double a = (t - i * 3.2) / 46.0 * Math.PI; double h = Math.sin(a) * r * .9 - 1.5, z = -Math.cos(a) * r; if (a < 0) { h = -8; z = -r; } if (a > Math.PI) { h = -10; z = r; } x.mueve("s" + i, d.getX() * z / 1.25, h / 1.25, d.getZ() * z / 1.25); double pit = -Math.toDegrees(Math.atan2(Math.cos(a) * .9, Math.sin(a))); x.gira("s" + i, pit, Math.toDegrees(Math.atan2(d.getX(), d.getZ())), 0); }
            x.pose(2); if (x.nombre != null) { double a = Math.min(Math.PI, t / 46.0 * Math.PI); x.nombre.teleport(f.clone().add(d.clone().multiply(-Math.cos(a) * r)).add(0, Math.max(2, Math.sin(a) * r * .9 + 1.5), 0)); }
            if (t >= 5 && !g[0]) { g[0] = true; Location q = suelo(f.clone().subtract(d.clone().multiply(r))); m.boom(q, 3.2, by, ""); } if (t >= 46 && !g[1]) { g[1] = true; Location q = suelo(f.clone().add(d.clone().multiply(r))); m.boom(q, 3.8, by, ""); }
            if (t < 50) { double a = t / 46.0 * Math.PI; Location q = f.clone().add(d.clone().multiply(-Math.cos(a) * r)).add(0, Math.sin(a) * r * .9 - 1.5, 0); o().empujar(q, 3.5, .9, by); if (t % 5 == 0) U.son(q, "entity.ravager.step", 2, .5); }
            if (t >= 92) { x.quitar(); return false; } return true;
        });
    }
    void tiburon(String by) {
        Player p = m.jug(); if (p == null) return; Location f = suelo(p.getLocation()); Vector d = azar(); Location a = f.clone().subtract(d.clone().multiply(9)).subtract(0, 2, 0), b = f.clone().add(d.clone().multiply(9)).subtract(0, 2, 0); Modelo x = new Modelo(m, a, 1.7f, Mo.TIBURON).llama(by); x.pose(0); U.son(f, "entity.dolphin.jump", 2, .5);
        m.cada(1, 34, t -> { double q = Math.min(1, t / 30.0); Location l = a.clone().add(b.toVector().subtract(a.toVector()).multiply(q)).add(0, Math.sin(q * Math.PI) * 6.5, 0); x.va(l); if (t % 2 == 0) { x.hacia(d.clone().multiply(1).setY(Math.cos(q * Math.PI) * 1.1)); x.gira("b", q < .5 ? 34 : 0, 0, 0).gira("t", 0, Math.sin(t * .9) * 26, 0).pose(2); } U.par(l, "splash", 16, .8, .2); if (t == 2 || t == 28) { Location s = suelo(l.clone().add(0, 2, 0)); U.par(s, "splash", 120, 1.4, .4); U.son(s, "entity.generic.splash", 2, .6); o().impacto(s, 2.8, by); } if (t == 15) { U.son(f, "entity.evoker_fangs.attack", 2, .6); o().impacto(f.clone().add(0, .5, 0), 3.2, by); o().empujar(l, 5, 1.1, by); } if (t >= 30) { x.quitar(); return false; } return true; });
    }
    void kraken(int k, String by) {
        Location c = suelo(m.jug().getLocation()); U.son(c, "entity.elder_guardian.curse", 1.4, .5); int n = 8;
        for (int i = 0; i < k; i++) { double an = i * Math.PI * 2 / k + U.r(-.2, .2); int idx = i; m.luego(1 + i * 8, () -> {
            Location b = c.clone().add(Math.cos(an) * 6.5, -1, Math.sin(an) * 6.5); Vector d = U.plano(c.toVector().subtract(b.toVector())); Modelo x = new Modelo(m, b, 1.25f, Mo.tentaculo(n)); if (idx == 0) x.llama(by); double yw = Math.toDegrees(Math.atan2(d.getX(), d.getZ())); boolean[] g = { false };
            m.cada(2, 100, t -> { double sube = Math.min(1, t / 16.0), baja = t > 76 ? 1 - (t - 76) / 18.0 : 1, golpe = t > 44 && t < 54 ? (t - 44) / 10.0 : t >= 54 ? Math.max(0, 1 - (t - 54) / 14.0) : 0; double px = 0, py = -9 * (1 - sube * Math.max(0, baja)), ang = 90;
                for (int s = 0; s < n; s++) { ang -= golpe * 21 + Math.sin(t * .16 + s * .7) * (1 - golpe) * 9; double rad = Math.toRadians(ang); double nx = px + Math.cos(rad) * 1.1, ny = py + Math.sin(rad) * 1.1; x.mueve("s" + s, d.getX() * (px + nx) / 2, (py + ny) / 2, d.getZ() * (px + nx) / 2); x.gira("s" + s, -ang, yw, 0); px = nx; py = ny; } x.pose(2);
                if (t >= 54 && !g[0]) { g[0] = true; Location q = suelo(b.clone().add(d.clone().multiply(6)).add(0, 2, 0)); U.son(q, "entity.generic.splash", 2, .5); U.par(q, "splash", 80, 1.4, .4); m.boom(q, 2.8, by, ""); } if (t >= 94) { x.quitar(); return false; } return true; }); }); }
    }
    void dragon(String by) { dragonDe(suelo(o().centro()), azar(), o().radioArena(), by, (q, t) -> { if (t % 4 == 0) { U.par(q, "flame", 30, 1, .06); U.par(q, "dragon_breath", 24, 1, .05); o().impacto(q, 3, by); U.son(q, "entity.generic.explode", .7, .8); } }); }
    interface Q { void en(Location suelo, int t); }
    /** Dragón propio que cruza la arena echando fuego. */
    void dragonDe(Location c, Vector d, double r, String by, Q q) {
        Location a = c.clone().subtract(d.clone().multiply(r + 22)).add(0, 16, 0); Modelo x = new Modelo(m, a, 1.35f, Mo.DRAGON).llama(by); x.hacia(d); x.pose(0); U.son(c, "entity.ender_dragon.growl", 2, .9); double largo = 2 * r + 44; int tk = (int) (largo / .62);
        m.cada(1, tk + 2, t -> {
            double s = t * .62, h = 7 + 9 * Math.pow(Math.abs(s - largo / 2) / (largo / 2), 2); Location l = a.clone().add(d.clone().multiply(s)); l.setY(c.getY() + h); x.va(l);
            if (t % 3 == 0) { double g = Math.sin(t * .3) * 34; x.gira("i", 0, 0, g).gira("d", 0, 0, -g).gira("i2", 0, 0, g * .6 - 8).gira("d2", 0, 0, -g * .6 + 8).gira("c", Math.sin(t * .15) * 6 + 8, 0, 0).gira("m", 22, 0, 0).gira("t1", 0, Math.sin(t * .2) * 14, 0).gira("t2", 0, Math.sin(t * .2 - .6) * 22, 0); x.pitch = (float) ((s < largo / 2 ? 1 : -1) * Math.min(22, Math.abs(s - largo / 2) * .9)); x.pose(3); } if (t % 20 == 0) U.son(l, "entity.ender_dragon.flap", 2, .8);
            double fz = s + 5 - largo / 2; if (Math.abs(fz) <= r) { Location f = suelo(c.clone().add(d.clone().multiply(fz)).add(0, 1, 0)), boca = l.clone().add(d.clone().multiply(6)); for (int i = 0; i < 9; i++) { Location z = boca.clone().add(f.toVector().subtract(boca.toVector()).multiply(i / 8.0)); U.par(z, "flame", 3, .1 + i * .07, .02); U.par(z, "dragon_breath", 2, .1 + i * .06, .01); } q.en(f, t); }
            if (t >= tk) { x.quitar(); return false; } return true;
        });
    }
    void gato(int s, String by) {
        Location c = suelo(o().centro()); double r = o().radioArena() * .75; Modelo x = new Modelo(m, c.clone().add(r, 0, 0), 1.7f, Mo.GATO).llama(by); x.pose(0); Location[] d = { suelo(o().blanco()) }; int fin = s * 20; U.son(c, "entity.cat.ambient", 2, .5);
        m.cada(1, fin + 2, t -> {
            Vector v = d[0].toVector().subtract(x.pos.toVector()).setY(0); if (v.length() < 1) { d[0] = suelo(o().blanco()); if (U.R.nextInt(3) == 0) U.son(x.pos, "entity.cat.purreow", 2, .5); } else { Location n = x.pos.clone().add(v.normalize().multiply(.2)); if (t % 5 == 0) n.setY(suelo(n.clone().add(0, 1, 0)).getY()); x.va(n); }
            if (t % 3 == 0) { x.hacia(v); double g = Math.sin(t * .35) * 32; x.gira("p1", g, 0, 0).gira("p4", g, 0, 0).gira("p2", -g, 0, 0).gira("p3", -g, 0, 0).gira("c", Math.sin(t * .1) * 8, Math.sin(t * .07) * 18, 0).gira("t", 0, 0, Math.sin(t * .13) * 26).pose(3); }
            if (t % 9 == 0) { o().impacto(x.pos.clone().add(v.clone().multiply(1.5)).add(0, .2, 0), 2.6, ""); U.son(x.pos, "block.sand.break", 1.4, .6); } if (t % 40 == 20) { Player p = o().cerca(x.pos, 5); if (p != null) { U.son(x.pos, "entity.cat.hiss", 2, .6); o().empujar(x.pos, 6, 1.2, by); } } if (t >= fin) { U.son(x.pos, "entity.cat.stray_ambient", 2, .5); x.quitar(); return false; } return true;
        });
    }
    void murcielago(String by) {
        Player p = m.jug(); if (p == null) return; Location a = p.getLocation().add(azar().multiply(16)).add(0, 12, 0); Modelo x = new Modelo(m, a, 1.7f, Mo.MURCIELAGO).llama(by); x.pose(0); Vector d = azar(); boolean[] g = { false }; U.son(p.getLocation(), "entity.bat.takeoff", 2, .5);
        m.cada(1, 74, t -> { Player j = m.jug(); if (j == null) { x.quitar(); return false; } if (t % 2 == 0) { double k = Math.sin(t * .75) * 42; x.gira("i", 0, 0, k).gira("d", 0, 0, -k).gira("i2", 0, 0, k * .7).gira("d2", 0, 0, -k * .7).pose(2); }
            if (t < 18) { Location q = j.getLocation().add(0, 3.6, 0); x.va(x.pos.clone().add(q.toVector().subtract(x.pos.toVector()).multiply(.24))); return true; } if (t == 18) { g[0] = !m.protegido(j) && j.getLocation().distance(x.pos) < 7; U.son(x.pos, "entity.bat.hurt", 2, .5); }
            x.va(x.pos.clone().add(d.clone().multiply(t < 54 ? .3 : .7)).add(0, t < 30 ? .16 : t < 54 ? .02 : .3, 0)); if (g[0] && t < 54) { U.vel(j, x.pos.clone().subtract(0, 3.6, 0).toVector().subtract(j.getLocation().toVector()).multiply(.35)); j.setFallDistance(0); } if (t >= 72) { x.quitar(); return false; } return true; });
    }
    void enderman(String by) {
        Location f = suelo(o().blanco()); LivingEntity e = o().mob("enderman", f, by); if (e == null) return; e.setInvulnerable(true); try { ((io.livetok.mc.entity.Mob) e).setAware(false); } catch (Throwable x) { /* nada */ } U.son(f, "entity.enderman.teleport", 1, 1);
        m.cada(12, 100, t -> { if (!e.isValid()) return false; Location q = suelo(o().blanco()); U.par(e.getLocation().add(0, 1, 0), "portal", 30, .4, .6); e.teleport(q); U.son(q, "entity.enderman.teleport", 1, 1); Block b = q.clone().subtract(0, 1, 0).getBlock(); if (o().rompible(b)) { ((io.livetok.mc.entity.Enderman) e).setCarriedBlock(b.getBlockData()); o().impacto(b.getLocation().add(.5, .5, .5), 1.05, by); } if (t >= 84) { e.remove(); return false; } return true; });
    }

    // ---------- máquinas ----------
    void bombardero(String by) {
        Location c = suelo(o().centro()); double r = o().radioArena(); Vector d = azar(); Location a = c.clone().subtract(d.clone().multiply(r + 26)).add(0, 17, 0), b = c.clone().add(d.clone().multiply(r + 26)).add(0, 17, 0); Modelo x = new Modelo(m, a, 1.3f, Mo.AVION).llama(by); int tk = (int) (a.distance(b) / .75); x.hacia(d); x.pose(0);
        vuela(x, a, b, tk, 0, (t, l) -> { if (t % 2 == 0) { x.gira("h", 0, 0, t * 53); x.roll = (float) Math.sin(t * .08) * 7; x.pose(2); } if (t % 8 == 0) U.son(l, "entity.minecart.riding", 1, 1.6); Vector q = l.toVector().subtract(c.toVector()).setY(0); if (t % 5 == 0 && q.length() < r + 3) { TNTPrimed e = m.tnt(l.clone().subtract(0, 1.5, 0), t % 10 == 0 ? by : "", 46, 3, ""); e.setVelocity(d.clone().multiply(.2).setY(-.2)); U.son(l, "entity.tnt.primed", 1.4, 1.2); } }, x::quitar);
    }
    void pala(String by) {
        Location f = suelo(o().blanco()); Modelo x = new Modelo(m, f.clone().add(0, 12, 0), 1.7f, Mo.PALA).llama(by); x.yaw = U.ri(0, 7) * 45; x.gira("a", 25, 0, 0).pose(0); Vector d = new Vector(Math.sin(Math.toRadians(x.yaw)), 0, Math.cos(Math.toRadians(x.yaw))); BlockData[] b = { f.clone().subtract(0, 1, 0).getBlock().getBlockData() };
        m.cada(1, 30, t -> { if (t <= 8) { x.va(f.clone().add(0, 12 * (1 - t / 8.0) - 1.2, 0)); if (t == 8) { o().impacto(f, 3.4, ""); U.son(f, "item.shovel.flatten", 2, .5); U.trozos(f, b[0], 80, 1.2); } return true; } if (t == 9) x.gira("a", -55, 0, 0).pose(8); if (t < 18) { x.va(f.clone().add(d.clone().multiply((t - 9) * .2)).add(0, -1 + (t - 9) * .1, 0)); if (t == 14) o().impacto(f.clone().add(d.clone().multiply(1.6)), 3, ""); return true; } x.va(x.pos.clone().add(0, .9, 0)); U.trozos(x.pos.clone().add(0, 1, 0), b[0], 10, .8); if (t >= 28) { x.quitar(); return false; } return true; });
    }
    void prensa(int n, String by) {
        Location c = suelo(o().centro()); double r = Math.max(4, o().radioArena()); float e = (float) (r / 2.6); Modelo x = new Modelo(m, c.clone().add(0, 20, 0), e, Mo.PRENSA).llama(by); x.pose(0); double h = 12;
        m.cada(1, n * 40 + 20, t -> { int q = t % 40, v = t / 40; if (v >= n) { x.va(x.pos.clone().add(0, 1.2, 0)); if (q >= 16) { x.quitar(); return false; } return true; } double k = q < 16 ? h : q < 21 ? h * (1 - (q - 16) / 5.0) : q < 27 ? 0 : h * (q - 27) / 13.0; if (t < 16) k = 20 - (8 * t / 16.0); x.va(c.clone().add(0, k + .3, 0)); if (q == 6) U.son(c, "block.piston.extend", 2, .5); if (q == 21) { U.son(c, "block.anvil.land", 2, .5); U.son(c, "entity.generic.explode", 1, .6); tiembla(c, r * 2, 1); for (double g = -r + 1; g <= r; g += 3) for (double z = -r + 1; z <= r; z += 3) o().impacto(suelo(c.clone().add(g, 1, z)), 1.9, ""); onda(c, r); } return true; });
    }
    void garra(String by) {
        Player p = m.jug(); if (p == null) return; Location f = suelo(U.R.nextInt(3) == 0 ? p.getLocation() : o().blanco()); Modelo x = new Modelo(m, f.clone().add(0, 14, 0), 1.7f, Mo.GARRA).llama(by); abre(x, 30); x.pose(0); boolean[] j = { false }; Vector d = azar(); List<Modelo> q = new ArrayList<>();
        m.cada(1, 48, t -> { if (t <= 14) { x.va(f.clone().add(0, 14 * (1 - t / 14.0) + .2, 0)); return true; } if (t == 15) { abre(x, -14); x.pose(5); U.son(f, "block.piston.contract", 2, .6); return true; } if (t == 20) { BlockData b = f.clone().subtract(0, 1, 0).getBlock().getBlockData(); if (o().impacto(f, 2.8, "") > 0) { Modelo k = new Modelo(m, x.pos, 1, "stone 0 0 0 1.3 1.3 1.3"); k.bloque(b); q.add(k); } Player o = o().cerca(f, 2.6); j[0] = o != null && !m.protegido(o); U.son(f, "block.iron_door.close", 2, .6); }
            if (t > 20 && t < 40) { x.va(x.pos.clone().add(d.clone().multiply(.12)).add(0, .36, 0)); q.forEach(k -> k.va(x.pos)); if (j[0]) { Player o = m.jug(); if (o != null) { U.vel(o, x.pos.clone().subtract(0, 1.4, 0).toVector().subtract(o.getLocation().toVector()).multiply(.4)); o.setFallDistance(0); } } return true; } if (t == 40) { abre(x, 30); x.pose(4); q.forEach(Modelo::quitar); } if (t > 40) x.va(x.pos.clone().add(0, 1, 0)); if (t >= 48) { x.quitar(); return false; } return true; });
    }
    private void abre(Modelo x, double a) { x.gira("g1", 0, 0, a).gira("g2", 0, 0, -a).gira("g3", -a, 0, 0).gira("g4", a, 0, 0); }
    void bola(int n, String by) {
        Location c = suelo(o().centro()); double r = o().radioArena(), L = 10 * 1.6; Modelo x = new Modelo(m, c.clone().add(0, .2, 0), 1.6f, Mo.BOLA).llama(by); x.yaw = U.ri(0, 3) * 45; Vector d = new Vector(Math.cos(Math.toRadians(x.yaw)), 0, -Math.sin(Math.toRadians(x.yaw))); double am = Math.min(62, Math.toDegrees(Math.asin(Math.min(.95, (r + 3) / L)))); x.gira("a", 0, 0, am).pose(0); if (x.nombre != null) x.nombre.teleport(c.clone().add(0, L + 1, 0));
        m.cada(1, n * 26 + 12, t -> { double a = Math.cos(t * Math.PI / 26) * am; if (t % 2 == 0) x.gira("a", 0, 0, a).pose(2); Location b = c.clone().add(d.clone().multiply(Math.sin(Math.toRadians(a)) * L * .95)).add(0, L + .4 - Math.cos(Math.toRadians(a)) * (L - 1.6), 0); if (t % 3 == 0 && Math.abs(a) < am * .85) { o().impacto(b, 2.6, by); o().empujar(b, 3.6, 1.2, by); } if (t % 26 == 13) U.son(b, "item.trident.riptide_1", 1.6, .5); if (t >= n * 26) { x.quitar(); return false; } return true; });
    }
    void guante(String by) {
        Player p = m.jug(); if (p == null) return; Vector v = U.plano(p.getLocation().getDirection()); Location a = p.getLocation().add(v.clone().multiply(6)).add(0, 1.1, 0); Modelo x = new Modelo(m, a, 1.2f, Mo.GUANTE).llama(by); x.hacia(v.clone().multiply(-1)); x.pose(0); U.son(a, "block.piston.contract", 1.5, .7);
        m.cada(1, 34, t -> { Player j = m.jug(); if (j == null) { x.quitar(); return false; } if (t < 12) { x.va(j.getLocation().add(v.clone().multiply(6 + t * .1)).add(0, 1.1, 0)); return true; } if (t < 16) { x.va(j.getLocation().add(v.clone().multiply(7 - (t - 11) * 1.4)).add(0, 1.1, 0)); return true; } if (t == 16 && !m.protegido(j)) { U.vel(j, v.clone().multiply(-1.7 * o().empuje()).setY(.6)); U.son(j.getLocation(), "entity.player.attack.crit", 2, .5); U.son(j.getLocation(), "entity.generic.explode", .6, 1.8); U.par(j.getLocation().add(0, 1, 0), "crit", 40, .4, .5); } if (t > 20) { x.esc *= .85f; x.pose(1); } if (t >= 32) { x.quitar(); return false; } return true; });
    }
    /** Algo redondo que cruza rodando y arrolla. */
    void rueda(String def, double esc, String by, String son, boolean rompe) {
        Player p = m.jug(); if (p == null) return; Location f = suelo(p.getLocation()); Vector d = azar(); double r = Math.min(14, o().radioArena() + 3); Location a = f.clone().subtract(d.clone().multiply(r)); Modelo x = new Modelo(m, a.clone().add(0, esc, 0), (float) esc, def).llama(by); int tk = (int) (2 * r / .5);
        m.cada(1, tk + 2, t -> { Location l = a.clone().add(d.clone().multiply(t * .5)); double h = Math.abs(Math.sin(t * .22)) * 1.8; l.setY(f.getY() + esc + h); x.va(l); if (t % 2 == 0) { x.yaw = (float) Math.toDegrees(Math.atan2(d.getX(), d.getZ())); x.pitch = t * 22 / (float) esc; x.pose(2); } if (t % 14 == 0) U.son(l, son, 1.6, .7); if (t % 2 == 0) o().empujar(l, esc + 1.6, 1.15, by); if (rompe && t % 5 == 0) o().impacto(l.clone().subtract(0, esc, 0), 2, by); if (t >= tk) { x.quitar(); return false; } return true; });
    }
    void flechas(int n, String by, boolean debil) { for (int i = 0; i < n; i++) m.luego(1 + i / 3, () -> { Location l = techo(11); Arrow a = m.marca(l.getWorld().spawnArrow(l, new Vector(U.r(-.12, .12), -1, U.r(-.12, .12)), 1.5f, 3)); a.setPersistent(false); a.setDamage(debil ? 0 : 1); a.setPickupStatus(io.livetok.mc.entity.AbstractArrow.PickupStatus.DISALLOWED); m.luego(60, a::remove); }); U.son(m.jug().getLocation(), "entity.arrow.shoot", 1.4, .7); }

    // ---------- jugador ----------
    void prision(int s, String by) {
        for (Player p : m.jugs()) { if (m.protegido(p)) continue; Location c = p.getLocation().getBlock().getLocation().add(.5, 0, .5); if (!o().pisa(p)) { Location f = suelo(c); if (c.getY() - f.getY() < 4) c.setY(f.getY()); } m.lleva(p, c.clone().setDirection(p.getLocation().getDirection())); int tk = s * 20;
            for (int x = -1; x <= 1; x++) for (int z = -1; z <= 1; z++) for (int y = 0; y < 3; y++) if (x != 0 || z != 0 || y == 2) pon(c.clone().add(x, y, z).getBlock(), "barrier", tk); if (c.clone().subtract(0, 1, 0).getBlock().getType().isAir()) pon(c.clone().subtract(0, 1, 0).getBlock(), "barrier", tk);
            StringBuilder d = new StringBuilder("iron_block 0 .08 0 2.3 .16 2.3;iron_block 0 3 0 2.3 .2 2.3"); for (int i = 0; i < 16; i++) { double q = -1 + (i % 4) * .5; int k = i / 4; double x = k == 0 ? q : k == 1 ? 1 : k == 2 ? -q : -1, z = k == 0 ? 1 : k == 1 ? -q : k == 2 ? -1 : q; d.append(String.format(java.util.Locale.ROOT, ";gray_concrete %.2f 1.5 %.2f .12 3 .12", x, z)); } d.append(";gold_block 0 1.4 1.05 .4 .4 .16");
            Modelo x = new Modelo(m, c.clone().add(0, 12, 0), 1, d.toString()).llama(by); m.cada(1, tk + 2, t -> { if (t <= 8) { double q = t / 8.0; x.va(c.clone().add(0, 12 * (1 - q * q), 0)); if (t == 8) { U.son(c, "block.anvil.land", 1.4, .7); U.son(c, "block.iron_door.close", 1.6, .5); U.par(c, "poof", 20, .8, .05); } } if (t % 20 == 0) m.barraAccion(p, m.grad("<bold>" + (s - t / 20) + "</bold>")); if (t >= tk) { x.quitar(); U.son(c, "block.iron_door.open", 1.6, .8); return false; } return true; }); }
    }
    void congelar(int s) { for (Player p : m.jugs()) { if (m.protegido(p)) continue; Location c = p.getLocation(); Modelo x = new Modelo(m, c, 1, "ice 0 1 0 1.3 2.2 1.3;blue_ice .5 .3 .5 .5 .7 .5 0 30 10;packed_ice -.5 .4 -.4 .6 .9 .5 10 20 0"); p.setWalkSpeed(0); U.poc(p, "slowness", s, 7); U.sonP(p, "block.glass.place", 1, .5); int tk = s * 20; m.cada(1, tk + 1, t -> { p.setFreezeTicks(140); Location q = p.getLocation(); if (q.getX() != c.getX() || q.getZ() != c.getZ()) { if (o().pisa(p)) { p.setVelocity(new Vector(0, Math.min(0, p.getVelocity().getY()), 0)); } x.va(q); } if (t >= tk) { x.quitar(); p.setWalkSpeed(.2f); p.setFreezeTicks(0); U.sonP(p, "block.glass.break", 1, 1); U.trozos(q.add(0, 1, 0), U.b("ice"), 60, .5); return false; } return true; }); } }
    void calabaza(int s) { for (Player p : m.jugs()) { ItemStack a = p.getInventory().getHelmet(); if (a != null && a.getType() == Material.CARVED_PUMPKIN) continue; p.getInventory().setHelmet(U.it("carved_pumpkin", 1)); U.sonP(p, "entity.witch.celebrate", 1, .8); m.luego(s * 20, () -> { if (p.isOnline() && p.getInventory().getHelmet() != null && p.getInventory().getHelmet().getType() == Material.CARVED_PUMPKIN) p.getInventory().setHelmet(a); }); } }
    void telarana(int n) { Player p = m.jug(); Location c = p.getLocation(); U.sonP(p, "entity.spider.ambient", 1, .7); int k = 0; for (int i = 0; i < n * 8 && k < n; i++) { Block b = c.clone().add(U.r(-2.5, 2.5), U.ri(0, 1), U.r(-2.5, 2.5)).getBlock(); if (b.getType().isAir() && !temp.containsKey(b)) { pon(b, "cobweb", 240); k++; } } }
    void cohete(int n, String by) { for (Player p : m.jugs()) { if (m.protegido(p)) continue; Location c = p.getLocation(); Modelo x = new Modelo(m, c, 1, Mo.COHETE).llama(by); x.pose(0); m.cada(1, 34, t -> { if (t < 12) { U.par(x.pos, "smoke", 10, .3, .05); if (t % 4 == 0) U.sonP(p, "block.note_block.hat", 1, 1 + t * .05); return true; } if (t == 12) { U.vel(p, new Vector(0, 1.3 + n * .35, 0)); U.son(c, "entity.firework_rocket.launch", 2, .5); } x.va(p.getLocation().subtract(0, 1.4, 0)); U.par(x.pos, "flame", 14, .15, .06); U.par(x.pos, "large_smoke", 5, .2, .03); if (t >= 32) { x.quitar(); U.par(p.getLocation(), "firework", 40, .3, .2); return false; } return true; }); } }

    // ---------- fiesta ----------
    void misterio(boolean bueno, String by) {
        Player p = m.jug(); if (p == null) return; Location c = p.getLocation().add(U.plano(p.getLocation().getDirection()).multiply(3)); Modelo x = new Modelo(m, c.clone().add(0, 7, 0), 1.1f, Mo.REGALO).llama(by); x.pose(0);
        String[] b = { "curar", "burbuja", "rapido", "salto", "menostiempo", "fuegos", "luna" }, k = { "tnt", "guante", "prision", "telarana", "rayo", "yunques", "lanzar", "calabaza", "meteorito", "congelar" };
        m.cada(1, 60, t -> { x.va(c.clone().add(0, Math.max(0, 7 - t * .35) + Math.abs(Math.sin(t * .15)) * .25, 0)); if (t % 2 == 0) { x.yaw = t * t * .16f; if (t > 40) x.gira("t", -70 * (t - 40) / 12.0, 0, 0).mueve("t", 0, (t - 40) * .03, -(t - 40) * .03); x.pose(2); } if (t % 6 == 0) U.son(c, "block.note_block.pling", 1, .8 + t * .02); U.par(c.clone().add(0, 1, 0), "enchant", 6, .6, .4); if (t >= 52) { x.quitar(); U.par(c.clone().add(0, 1, 0), bueno ? "totem_of_undying" : "large_smoke", 60, .3, .3); U.son(c, bueno ? "entity.player.levelup" : "entity.witch.celebrate", 1, 1); String e = bueno ? U.uno(b) : U.uno(k); m.lanza(e, m.defecto(e), by); return false; } return true; });
    }
    void celebra(Location c, int n) { Color[] cs = { U.color(m.c1()), U.color(m.c2()), Color.WHITE, Color.YELLOW }; for (int i = 0; i < n; i++) m.luego(1 + i * 7, () -> { Location l = c.clone().add(U.r(-6, 6), U.r(0, 3), U.r(-6, 6)); Firework f = m.marca(l.getWorld().spawn(l, Firework.class)); var me = f.getFireworkMeta(); FireworkEffect.Type[] ts = FireworkEffect.Type.values(); me.addEffect(FireworkEffect.builder().with(ts[U.R.nextInt(ts.length)]).withColor(U.uno(cs), U.uno(cs)).withFade(U.uno(cs)).trail(true).flicker(U.R.nextBoolean()).build()); me.setPower(U.ri(0, 1)); f.setFireworkMeta(me); }); }
    void fiesta(int s) { Player p = m.jug(); String[] n = { "bit", "pling", "bell", "xylophone" }; double[] esc = { .5, .595, .667, .794, .891, 1, 1.189, 1.335 }; m.cada(3, s * 20, t -> { for (int i = 0; i < 5; i++) U.polvo(p.getLocation().add(U.r(-4, 4), U.r(1, 5), U.r(-4, 4)), Color.fromRGB(U.ri(60, 255), U.ri(60, 255), U.ri(60, 255)), 1.8, 3, .4); if (t % 6 == 0) U.sonP(p, "block.note_block." + n[t / 48 % 4], .8, esc[(t / 6 * 3) % 8] * (t / 6 % 4 == 0 ? 2 : 1)); if (t % 24 == 0) U.sonP(p, "block.note_block.basedrum", 1, 1); return true; }); }
}