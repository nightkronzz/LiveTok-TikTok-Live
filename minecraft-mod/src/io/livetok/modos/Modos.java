package io.livetok.modos;

import io.livetok.mod.*;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

import io.livetok.mc.DyeColor;
import io.livetok.mc.Location;
import io.livetok.mc.Material;
import io.livetok.mc.block.Block;
import io.livetok.mc.block.data.BlockData;
import io.livetok.mc.entity.Entity;
import io.livetok.mc.entity.FallingBlock;
import io.livetok.mc.entity.LivingEntity;
import io.livetok.mc.entity.Player;
import io.livetok.mc.entity.Projectile;
import io.livetok.mc.entity.Sheep;
import io.livetok.mc.event.block.Action;
import io.livetok.mc.event.entity.EntityDamageByEntityEvent;
import io.livetok.mc.event.entity.EntityDamageEvent;
import io.livetok.mc.event.entity.ProjectileHitEvent;
import io.livetok.mc.event.player.PlayerInteractEvent;
import io.livetok.mc.inventory.ItemStack;
import io.livetok.mc.util.Vector;

/** Fábrica de modos y primer grupo: caja, arenero, infinito, barbería, escudo, cielo, torre y muro. */
final class Modos {
    private Modos() {}
    static Modo crea(String id) {
        switch (id) {
            case "caja": return new Modos5.Caja(); case "caos": return new Modos5.Caos(); case "tntbox": return new Modos5.TntBox(); case "arenero": return new Arenero(); case "infinito": return new Infinito(); case "barberia": return new Barberia(); case "escudo": return new Escudo(); case "cielo": return new Cielo(); case "torre": return new Torre(); case "muro": return new Muro();
            case "granja": return new Modos2.Granja(); case "casa": return new Modos2.Casa(); case "ovejas": return new Modos2.Ovejas(); case "parkour": return new Modos2.Parkour(); case "pintura": return new Modos2.Pintura(); case "rey": return new Modos2.Rey(); case "acuatica": return new Modos2.Acuatica(); case "cuadros": return new Modos2.Cuadros();
            case "oneblock": return new Modos3.OneBlock(); case "caida": return new Modos3.Caida(); case "colores": return new Modos3.Colores(); case "plataformas": return new Modos3.Plataformas(); case "diamantes": return new Modos3.Diamantes(); case "extremo": return new Modos3.Extremo(); case "estatua": return new Modos3.Estatua(); case "hielo": return new Modos3.Hielo();
            case "supervivencia": return new Modos4.Supervivencia(); case "borde": return new Modos4.Borde(); case "rieles": return new Modos4.Rieles(); case "escalera": return new Modos4.Escalera(); case "tiro": return new Modos4.Tiro(); case "batalla": return new Modos4.Batalla(); case "vasijas": return new Modos4.Vasijas(); case "pvp": return new Modos4.Pvp(); case "carrera": return new Modos4.Carrera();
            default: throw new IllegalArgumentException("Modo sin programar: " + id);
        }
    }

    // ====================================================================== ARENERO
    static final class Arenero extends Modo {
        static final String[] AR = { "sand", "red_sand", "yellow_concrete_powder", "orange_concrete_powder", "lime_concrete_powder", "light_blue_concrete_powder", "pink_concrete_powder", "magenta_concrete_powder", "cyan_concrete_powder", "white_concrete_powder" };
        int r, n, max, pala, color;
        @Override void medidas() { r = op("radio"); ax = az = r + 2; ay = -6; }
        @Override void construir() {
            caja(-r, -1, -r, r, -1, r, "deepslate_bricks,deepslate_bricks,deepslate_tiles"); caja(-r - 1, -2, -r - 1, r + 1, -2, r + 1, "polished_deepslate"); hueca(-r - 1, -1, -r - 1, r + 1, -1, r + 1, "polished_deepslate"); caja(-2, -6, -2, 2, -3, 2, "deepslate_tiles");
            for (int[] e : new int[][] { { 1, 1 }, { 1, -1 }, { -1, 1 }, { -1, -1 } }) { pon(e[0] * (r + 1), 0, e[1] * (r + 1), "lantern"); caja(e[0] * r, -6, e[1] * r, e[0] * r, -3, e[1] * r, "deepslate_brick_wall"); }
            for (int y = 0; y < op("filas"); y++) for (int x = -r; x <= r; x++) for (int z = -r; z <= r; z++) pon(x, y, z, AR[y % AR.length]);
        }
        int tope(int x, int z) { for (int y = 60; y > 0; y--) if (!aire(bl(x, y - 1, z))) return y; return 0; }
        @Override Location inicio() { return loc(.5, tope(0, 0) + .1, .5); }
        @Override int limite() { return Y - 4; }
        @Override void equipar(Player p) { rellena(p, 0, U.it("netherite_shovel", 1, m.grad("<bold>Pala</bold>"), "EFFICIENCY/DIG_SPEED:10")); U.poc(p, "haste", 99999, 3); }
        boolean en(Block b) { return Math.abs(b.getX() - X) <= r && Math.abs(b.getZ() - Z) <= r && b.getY() >= Y; }
        @Override boolean rompible(Block b) { return en(b) && !aire(b); }
        @Override boolean aterriza(FallingBlock f, Block b) { return en(b) && b.getY() < Y + 60; }
        @Override void roto(Player p, Block b) { int w = pala > 0 ? 3 : op("pala"), a = w / 2; if (w > 1) for (int i = -a; i < w - a; i++) for (int j = -a; j < w - a; j++) for (int k = 0; k < (w > 2 ? 2 : 1); k++) { Block q = b.getRelative(i, k, j); if (q != b && rompible(q)) { U.trozos(q.getLocation().add(.5, .5, .5), q.getBlockData(), 3, .2); q.setBlockData(U.AIRE, true); } } }
        @Override void tick() {
            if (pala > 0) pala--;
            if (t % 5 == 0) { n = 0; for (int x = -r; x <= r; x++) for (int z = -r; z <= r; z++) for (int y = 0; y < 60; y++) if (!aire(bl(x, y, z))) n++; max = Math.max(max, n); rotulo("n", loc(.5, 9 + Math.min(20, tope(0, 0)), .5), m.cuenta >= 0 ? "<#ff5a5a><bold>" + (m.num + 1) + "</bold>" : m.grad("<bold>" + n + "</bold>"), 5); }
            for (Player p : m.jugs()) { Block c = p.getEyeLocation().getBlock(); if (!aire(c) && en(c) && t % 10 == 0) { Location l = p.getLocation(); l.setY(Y + tope(c.getX() - X, c.getZ() - Z)); m.lleva(p, l); } }
        }
        @Override boolean listo() { return t > 20 && n == 0 && m.ents.stream().noneMatch(e -> e instanceof FallingBlock && e.isValid()); }
        @Override double progreso() { return max == 0 ? 0 : 1 - (double) n / max; }
        @Override String estado() { return n + " <gray>" + m.est("bloques de arena"); }
        @Override void lineas(List<String> l) { l.add(m.dato("arena", n)); }
        @Override Location blanco() { int x = U.ri(-r, r), z = U.ri(-r, r); return loc(x + .5, tope(x, z), z + .5); }
        @Override Location centro() { return loc(.5, tope(0, 0), .5); }
        @Override double radioArena() { return r; }
        void echa(int x, int z, double alto, String b) { m.cae(loc(x + .5, tope(x, z) + alto, z + .5), b); }
        void fila(int k) { String b = AR[(color++) % AR.length]; for (int x = -r; x <= r; x++) for (int z = -r; z <= r; z++) { if (k < 3) echa(x, z, 9 + (x + z + 2 * r) * .12, b); else { int y = tope(x, z); if (y < 55) bl(x, y, z).setBlockData(U.b(b), false); } } U.son(centro(), "block.sand.place", 2, .7); if (k >= 3) for (Player p : m.jugs()) { Location l = p.getLocation(); l.setY(Math.max(l.getY(), Y + tope(l.getBlockX() - X, l.getBlockZ() - Z))); if (l.getY() > p.getLocation().getY()) m.lleva(p, l); } }
        @Override boolean efecto(String e, int k, String by) {
            switch (e) {
                case "arena": { int q = Math.min(k, 600); m.cada(1, q, i -> { for (int j = 0; j < Math.max(1, q / 60); j++) echa(U.ri(-r, r), U.ri(-r, r), U.r(8, 13), U.uno(AR)); return i < Math.min(q, 60) - 1; }); return true; }
                case "fila": for (int i = 0; i < Math.min(k, 40); i++) { int q = i; m.luego(1 + (i < 3 ? i * 9 : 27 + i * 3), () -> fila(q)); } return true;
                case "quitarfila": m.cada(4, k * 4, q -> { if (q / 4 >= k) return false; boolean algo = false; for (int x = -r; x <= r; x++) for (int z = -r; z <= r; z++) { int y = tope(x, z) - 1; if (y >= 0) { Block b = bl(x, y, z); if (U.R.nextInt(8) == 0) m.escombro(b.getLocation().add(.5, .5, .5), b.getBlockData(), centro().subtract(0, 3, 0)); b.setBlockData(U.AIRE, false); algo = true; } } U.son(centro(), "block.sand.break", 2, .8); return algo; }); return true;
                case "palagrande": pala = k * 20; return true;
                case "reloj": { Location c = loc(.5, tope(0, 0) + 13, .5); Modelo x = new Modelo(m, c, 1.3f, "gold_block 0 3.2 0 3.4 .4 3.4;gold_block 0 -3.2 0 3.4 .4 3.4;light_blue_stained_glass 0 1.9 0 2.6 2.2 2.6;light_blue_stained_glass 0 -1.9 0 2.6 2.2 2.6;light_blue_stained_glass 0 0 0 .8 1.8 .8;s:sand 0 1.8 0 2.2 1.9 2.2;yellow_concrete 1.5 0 1.5 .25 6.2 .25;yellow_concrete -1.5 0 1.5 .25 6.2 .25;yellow_concrete 1.5 0 -1.5 .25 6.2 .25;yellow_concrete -1.5 0 -1.5 .25 6.2 .25").llama(by); int fin = Math.min(k, 60) * 20; m.cada(2, fin + 2, q -> { x.yaw = q * 1.5f; x.g("s").s = Math.max(.05f, 1 - (float) q / fin); x.pose(2); if (q % 4 == 0) m.cae(c.clone().add(U.r(-1.5, 1.5), -5, U.r(-1.5, 1.5)), U.uno(AR)).setVelocity(new Vector(U.r(-.2, .2), 0, U.r(-.2, .2))); if (q >= fin) { x.quitar(); return false; } return true; }); return true; }
                case "castillo": case "piramide": { for (int i = 0; i < Math.min(k, 6); i++) { int q = i; m.luego(1 + i * 30, () -> { int lado = Math.min(r, 4), cx = U.ri(-r + lado, r - lado), cz = U.ri(-r + lado, r - lado), base = tope(cx, cz); String c = U.uno(AR); for (int y = 0; y <= (e.equals("piramide") ? lado : 5); y++) { int yy = y; m.luego(1 + y * 3, () -> { for (int x = -lado; x <= lado; x++) for (int z = -lado; z <= lado; z++) { boolean s = e.equals("piramide") ? Math.abs(x) <= lado - yy && Math.abs(z) <= lado - yy : Math.abs(x) == lado && Math.abs(z) == lado ? yy < 5 : (Math.abs(x) == lado || Math.abs(z) == lado) ? yy < 3 && !(yy < 2 && x == 0) || yy == 3 && (x + z) % 2 == 0 : Math.abs(x) <= 1 && Math.abs(z) <= 1 && yy < 5; if (!s) continue; int ty = tope(cx + x, cz + z); if (ty < 55 && Math.abs(cx + x) <= r && Math.abs(cz + z) <= r) bl(cx + x, ty, cz + z).setBlockData(U.b(yy % 2 == 0 ? c : "sand"), false); } U.son(loc(cx, base + yy, cz), "block.sand.place", 2, .8 + yy * .1); }); } }); } return true; }
                default: return false;
            }
        }
        @Override void reiniciar() { super.reiniciar(); max = 0; pala = 0; for (int x = -r; x <= r; x++) for (int z = -r; z <= r; z++) for (int y = 60; y >= 0; y--) bl(x, y, z).setBlockData(y < op("filas") ? U.b(AR[y % AR.length]) : U.AIRE, false); }
    }

    // ====================================================================== BLOQUE INFINITO
    static final class Infinito extends Modo {
        static final String[] BQ = { "gold_block", "diamond_block", "redstone_block", "obsidian", "netherite_block", "emerald_block" };
        int r, crit, escudo, ultimo; long vida, max;
        @Override void medidas() { r = op("radio"); ax = az = r + 1; ay = -4; }
        @Override void construir() { disco(0, -1, 0, r, "stone_bricks,stone_bricks,stone_bricks,mossy_stone_bricks,cracked_stone_bricks"); disco(0, -2, 0, r - 1, "stone_bricks"); disco(0, -3, 0, r - 2, "deepslate_tiles"); disco(0, -1, 0, 2, "chiseled_stone_bricks"); for (int i = 0; i < 8; i++) { double a = i * Math.PI / 4; int x = (int) Math.round(Math.cos(a) * r), z = (int) Math.round(Math.sin(a) * r); caja(x, 0, z, x, 2, z, "stone_brick_wall"); pon(x, 3, z, "lantern"); } pon(0, 0, 0, BQ[op("bloque")]); }
        @Override Location inicio() { return loc(.5, 0, -2.5); }
        @Override int limite() { return Y - 3; }
        @Override void equipar(Player p) { rellena(p, 0, U.it("netherite_pickaxe", 1, m.grad("<bold>Pico</bold>"), "EFFICIENCY/DIG_SPEED:10")); rellena(p, 1, U.it("netherite_sword", 1, "<white>Espada", "SHARPNESS/DAMAGE_ALL:5")); U.poc(p, "haste", 99999, 3); }
        @Override void empezar() { vida = max = op("vida"); crit = escudo = 0; bl(0, 0, 0).setBlockData(U.b(BQ[op("bloque")]), false); pinta(); }
        void pinta() { rotulo("v", loc(.5, 2.6, .5), vida <= 0 ? "<#7dff8a><bold>0</bold>" : (escudo > 0 ? "<#8fd3ff>" : m.cuenta >= 0 ? "<#7dff8a>" : "") + m.grad("<bold>" + String.format("%,d", vida).replace(',', '.') + "</bold>"), 4); int n = 14, l = (int) Math.ceil(n * (double) Math.min(vida, max) / Math.max(1, max)); rotulo("b", loc(.5, 1.7, .5), m.grad("█".repeat(l)) + "<dark_gray>" + "█".repeat(n - l), 1.2); }
        @Override void tick() { if (crit > 0) crit--; if (escudo > 0) { escudo--; if (t % 5 == 0) for (int i = 0; i < 12; i++) { double a = i * Math.PI / 6 + t * .1; U.par(loc(.5 + Math.cos(a) * 1.2, .5 + Math.sin(t * .1 + i) * .6, .5 + Math.sin(a) * 1.2), "end_rod", 1, 0, 0); } } if (t % 4 == 0) pinta(); }
        @Override boolean listo() { return t > 10 && vida <= 0; }
        @Override double progreso() { return 1 - (double) vida / Math.max(1, max); }
        @Override String estado() { return vida + " <#ff5a5a>❤"; }
        @Override void lineas(List<String> l) { l.add(m.dato("vida", vida)); l.add(m.dato("máxima", max)); if (crit > 0) l.add(m.dato("golpes x5", crit / 20 + " s")); }
        boolean es(Block b) { return b.getX() == X && b.getY() == Y && b.getZ() == Z; }
        @Override boolean rompe(Player p, Block b) { if (es(b) && m.tick - ultimo >= 2) pica(p); return false; }
        @Override void clic(PlayerInteractEvent e) { if (e.getAction() == Action.LEFT_CLICK_BLOCK && es(e.getClickedBlock())) { pica(e.getPlayer()); ultimo = m.tick; } }
        void pica(Player p) {
            if (escudo > 0) { U.sonP(p, "item.shield.block", 1, 1.2); return; } if (vida <= 0) return; int q = crit > 0 ? 5 : 1; vida = Math.max(0, vida - q); Location c = loc(.5, .6, .5); BlockData b = bl(0, 0, 0).getBlockData(); U.trozos(c, b, 12, .4); U.sonP(p, "block.note_block.xylophone", .5, .6 + 1.2 * (1 - (double) vida / Math.max(1, max))); if (crit > 0) U.par(c, "crit", 10, .5, .2);
            Modelo x = new Modelo(m, c, 1.02f, "stone 0 0 0 1 1 1"); x.bloque(b); m.luego(1, () -> { x.esc = 1.16f; x.pose(2); }); m.luego(5, x::quitar); if (vida == 0) { U.son(c, "entity.generic.explode", 1, 1.2); U.par(c, "firework", 60, .5, .3); for (int i = 0; i < 20; i++) m.escombro(c, b, c.clone().add(U.r(-1, 1), -1, U.r(-1, 1))); }
        }
        void suma(long n) { long a = vida; vida = Math.max(0, vida + n); max = Math.max(max, vida); m.fx.num((n > 0 ? "+" : "") + (vida - a), n > 0 ? "#ff6b6b" : "#7dff8a"); U.son(loc(.5, .5, .5), n > 0 ? "block.respawn_anchor.charge" : "block.respawn_anchor.deplete", 1.4, 1); U.par(loc(.5, .8, .5), n > 0 ? "heart" : "crit", 14, .6, .1); pinta(); }
        @Override int impacto(Location c, double r, String by) { empujar(c, r + 2.5, .55 + r * .12, by); if (c.distance(loc(.5, .5, .5)) < r + 3) suma((long) (r * 2)); return 1; }
        @Override Location blanco() { double a = U.r(0, 6.28), q = U.r(1.5, r - 1); return loc(.5 + Math.cos(a) * q, 0, .5 + Math.sin(a) * q); }
        @Override Location centro() { return loc(.5, 1, .5); }
        @Override double radioArena() { return r; }
        @Override boolean efecto(String e, int n, String by) {
            switch (e) {
                case "mas": suma(n); return true; case "menos": suma(-n); return true; case "poner": suma(n - vida); return true; case "doble": suma(Math.max(vida, 10)); return true;
                case "critico": crit = n * 20; return true; case "escudo": escudo = n * 20; U.son(loc(0, 0, 0), "block.beacon.activate", 1.4, .7); return true;
                case "suelolava": { List<Block> q = new ArrayList<>(); for (int x = -r; x <= r; x++) for (int z = -r; z <= r; z++) if (x * x + z * z <= r * r + .5 && x * x + z * z > 5) q.add(bl(x, -1, z)); Map<Block, BlockData> old = new HashMap<>(); for (Block b : q) { old.put(b, b.getBlockData()); b.setBlockData(U.b("magma_block"), false); } lavas.putAll(old); m.cada(10, n * 20, k -> { for (Player p : m.jugs()) if (!m.protegido(p) && pisa(p) && p.getLocation().subtract(0, .3, 0).getBlock().getType() == Material.MAGMA_BLOCK) { U.vel(p, new Vector(0, .75, 0)); U.sonP(p, "entity.player.hurt_on_fire", 1, 1); U.par(p.getLocation(), "lava", 10, .3, 0); } if (k >= n * 20 - 10) { old.forEach((b, d) -> b.setBlockData(d, false)); lavas.keySet().removeAll(old.keySet()); return false; } return true; }); return true; }
                case "zombi": case "calabacin": for (int i = 0; i < Math.min(n, 30); i++) { LivingEntity z = viste(mob("zombie", blanco(), by), null, null); if (e.equals("calabacin")) { z.getEquipment().setHelmet(U.it("jack_o_lantern", 1)); U.atr(z, "KNOCKBACK_RESISTANCE", 1); } U.atr(z, "MOVEMENT_SPEED", .3); objetivo(z, m.jug()); } return true;
                default: return false;
            }
        }
        final Map<Block, BlockData> lavas = new HashMap<>();
        @Override void reiniciar() { super.reiniciar(); lavas.forEach((b, d) -> b.setBlockData(d, false)); lavas.clear(); }
    }

    // ====================================================================== BARBERÍA
    static final class Barberia extends Modo {
        static final String[][] TINTES = { { "red", "Rojo", "#ff4d4d" }, { "yellow", "Amarillo", "#ffe14d" }, { "lime", "Lima", "#7dff4d" }, { "light_blue", "Celeste", "#6ad5ff" }, { "purple", "Morado", "#b56bff" }, { "black", "Negro", "#8a8a8a" } };
        final Map<Entity, int[]> cl = new HashMap<>(); int hechos, total; boolean leche; LivingEntity gato; double tam = 1; long ultimo;
        @Override void medidas() { ax = 14; az = 12; }
        @Override void construir() {
            caja(-13, -1, -11, 13, -1, 11, "white_terracotta,smooth_quartz"); for (int x = -13; x <= 13; x++) for (int z = -11; z <= 11; z++) if ((x + z) % 2 == 0) pon(x, -1, z, "pink_terracotta"); caja(-12, -1, 0, 12, -1, 10, "grass_block"); hueca(-13, 0, -11, 13, 0, 11, "stripped_cherry_log"); hueca(-13, 1, -11, 13, 1, 11, "cherry_fence"); hueca(-13, 2, -11, 13, 5, 11, "barrier");
            caja(-13, 0, -11, 13, 5, -11, "stripped_cherry_wood"); for (int x = -11; x <= 11; x += 2) { String c = U.LANA[(x + 11) / 2 % 16]; pon(x, 1, -10, c + "_wool"); pon(x, 2, -10, c + "_wool"); pon(x, 3, -10, "cherry_trapdoor[facing=south,half=bottom,open=false]"); pon(x + 1 > 11 ? 11 : x + 1, 1, -10, "cherry_planks"); }
            for (int x = -13; x <= 13; x++) for (int z = -11; z <= -6; z++) { pon(x, 6, z, (x & 1) == 0 ? "pink_wool" : "white_wool"); } caja(-13, 0, -6, -13, 5, -6, "cherry_log"); caja(13, 0, -6, 13, 5, -6, "cherry_log"); for (int x = -10; x <= 10; x += 5) pon(x, 5, -8, "lantern[hanging=true]"); for (int[] f : new int[][] { { -9, 5 }, { 8, 7 }, { 0, 8 }, { -4, 3 }, { 6, 2 } }) pon(f[0], 0, f[1], U.uno("pink_tulip", "azure_bluet", "short_grass", "oxeye_daisy"));
        }
        @Override Location inicio() { Location l = loc(.5, 0, -3); l.setYaw(0); return l; }
        @Override void equipar(Player p) { rellena(p, 0, U.it("shears", 1, "<white>Tijeras")); rellena(p, 1, U.it("bucket", 1, "<white>Cubo para la leche")); rellena(p, 2, U.it("cooked_beef", 1, "<white>Comida")); for (int i = 0; i < 6; i++) rellena(p, 3 + i, U.it(TINTES[i][0] + "_dye", 1, "<" + TINTES[i][2] + ">Tinte " + TINTES[i][1].toLowerCase())); }
        @Override void empezar() { cl.clear(); hechos = 0; total = 0; leche = false; tam = 1; gato = mob("cat", loc(-10.5, 0, -7.5), ""); if (gato != null) { gato.setInvulnerable(true); ((io.livetok.mc.entity.Mob) gato).setAware(false); } for (int i = 0; i < op("clientes"); i++) entra(U.uno("oveja", "oveja", "corte", "vaca"), ""); }
        void entra(String q, String by) {
            if (cl.size() >= op("maximo")) return; Location l = loc(U.r(-11, 11), .1, U.r(2, 10)); LivingEntity e; int[] d = { 0, 0, 1 };
            switch (q) { case "corte": e = mob("sheep", l, ""); d[0] = 1; break; case "vaca": e = mob("cow", l, ""); d[0] = 2; break; case "enfermo": e = viste((LivingEntity) mob("zombie", l, ""), null, null); d[0] = 3; objetivo(e, m.jug()); break; case "creeper": e = mob("creeper", l, ""); d[0] = 3; d[2] = 2; break; case "warden": e = mob("warden", l, ""); d[0] = 3; d[2] = 12; break; default: e = mob("sheep", l, ""); d[1] = U.R.nextInt(6); }
            if (e == null) return; if (q.equals("creeper") || q.equals("warden")) ((io.livetok.mc.entity.Mob) e).setAware(false); e.setInvulnerable(true); cl.put(e, d); total++; pide(e, d, by); U.son(l, "block.note_block.bell", .8, 1.2); by(e, by);
        }
        final Map<Entity, String> de = new HashMap<>(); void by(Entity e, String by) { de.put(e, by); }
        void pide(Entity e, int[] d, String by) { String s = d[0] == 0 ? "<" + TINTES[d[1]][2] + "><bold>" + TINTES[d[1]][1].toUpperCase() + "</bold>" : d[0] == 1 ? "<white><bold>CORTE</bold>" : d[0] == 2 ? "<white><bold>LECHE</bold>" : "<#ffb36b><bold>COMIDA" + (d[2] > 1 ? " ×" + d[2] : "") + "</bold>"; e.customName(U.mm((by.isEmpty() ? "" : "<gray>" + by + " <dark_gray>│ ") + s)); e.setCustomNameVisible(true); }
        @Override boolean clicEntidad(Player p, Entity e, ItemStack it) {
            if (m.tick - ultimo < 3) return true; ultimo = m.tick; String i = it.getType().name();
            if (e == gato) { if (leche && i.equals("MILK_BUCKET")) { leche = false; rellena(p, p.getInventory().getHeldItemSlot(), U.it("bucket", 1, "<white>Cubo para la leche")); tam = Math.min(6, tam + .25); U.atr(gato, "SCALE", tam); U.son(e.getLocation(), "entity.cat.eat", 1.4, 1); U.par(e.getLocation().add(0, 1, 0), "heart", 10, .5, .1); } return true; }
            int[] d = cl.get(e); if (d == null) return true; boolean ok = d[0] == 0 ? i.equals(TINTES[d[1]][0].toUpperCase() + "_DYE") : d[0] == 1 ? i.equals("SHEARS") : d[0] == 2 ? i.equals("BUCKET") && !leche : i.equals("COOKED_BEEF");
            if (!ok) { U.sonP(p, "entity.villager.no", 1, 1); m.barraAccion(p, d[0] == 2 && leche ? "<#ffd84d>" + m.est("dale primero la leche al gato") : "<#ff6b6b>" + m.est("eso no es lo que pidió")); return true; }
            if (--d[2] > 0) { pide(e, d, de.getOrDefault(e, "")); U.son(e.getLocation(), "entity.generic.eat", 1, 1); return true; } atiende(e, d); if (d[0] == 2) { leche = true; rellena(p, p.getInventory().getHeldItemSlot(), U.it("milk_bucket", 1, "<white>Leche para el gato")); m.barraAccion(p, "<white>" + m.est("llévale la leche al gato")); } return true;
        }
        void atiende(Entity e, int[] d) {
            cl.remove(e); de.remove(e); hechos++; Location l = e.getLocation(); if (e instanceof Sheep s) { if (d[0] == 0) { s.setColor(DyeColor.valueOf(TINTES[d[1]][0].toUpperCase())); U.polvo(l.clone().add(0, 1, 0), U.color(TINTES[d[1]][2]), 2, 30, .5); U.son(l, "item.dye.use", 1.4, 1); } else { s.setSheared(true); U.son(l, "entity.sheep.shear", 1.4, 1); U.trozos(l.clone().add(0, 1, 0), U.b("white_wool"), 40, .4); } } else U.son(l, d[0] == 2 ? "entity.cow.milk" : "entity.player.burp", 1.2, 1);
            U.par(l.clone().add(0, 1.4, 0), "happy_villager", 14, .5, .1); U.sonP(m.jug(), "entity.experience_orb.pickup", 1, .8 + (hechos % 10) * .1); e.customName(U.mm("<#7dff8a>✔")); U.vel(e, new Vector(0, .5, 0)); m.luego(14, () -> { U.par(e.getLocation(), "poof", 16, .4, .05); e.remove(); });
        }
        @Override void segundo() { cl.keySet().removeIf(e -> !e.isValid()); for (Entity e : cl.keySet()) if (e.getLocation().getY() < Y - 2 || !dentro(e.getLocation().getBlock())) e.teleport(loc(0, .2, 5)); rotulo("n", loc(.5, 7.6, -8), m.grad("<bold>" + (cl.size() + (leche ? 1 : 0)) + "</bold>"), 5); }
        @Override boolean listo() { return t > 20 && cl.isEmpty() && !leche && m.cola.isEmpty(); }
        @Override double progreso() { return total == 0 ? 0 : (double) hechos / total; }
        @Override String estado() { return cl.size() + " <gray>" + m.est("clientes esperando"); }
        @Override void lineas(List<String> l) { l.add(m.dato("esperando", cl.size())); l.add(m.dato("atendidos", hechos)); }
        @Override Location blanco() { return loc(U.r(-9, 9), 0, U.r(-4, 9)); }
        @Override Location centro() { return loc(.5, 0, 2); }
        @Override boolean efecto(String e, int n, String by) {
            switch (e) {
                case "oveja": case "corte": case "vaca": case "enfermo": for (int i = 0; i < Math.min(n, 60); i++) entra(e, by); return true;
                case "creeperhambre": for (int i = 0; i < Math.min(n, 20); i++) entra("creeper", by); return true; case "wardenhambre": for (int i = 0; i < Math.min(n, 5); i++) entra("warden", by); return true;
                case "manada": for (int i = 0; i < Math.min(n, 100); i++) m.luego(1 + i, () -> entra(U.uno("oveja", "oveja", "corte", "vaca", "enfermo"), by)); return true;
                case "revolver": for (Player p : m.jugs()) { List<ItemStack> q = new ArrayList<>(); for (int i = 0; i < 9; i++) q.add(p.getInventory().getItem(i)); java.util.Collections.shuffle(q); for (int i = 0; i < 9; i++) p.getInventory().setItem(i, q.get(i)); U.sonP(p, "item.armor.equip_generic", 1, .6); } return true;
                case "ayudante": m.cada(8, n * 8, q -> { if (cl.isEmpty()) return false; Entity x = cl.keySet().iterator().next(); int[] d = cl.get(x); U.par(x.getLocation().add(0, 1, 0), "end_rod", 20, .5, .1); atiende(x, d); return q / 8 < n - 1; }); return true;
                case "gatopequeno": tam = 1; if (gato != null) U.atr(gato, "SCALE", 1); return true; default: return false;
            }
        }
        @Override void reiniciar() { super.reiniciar(); cl.clear(); de.clear(); }
    }

    // ====================================================================== CARRERA DEL ESCUDO
    static final class Escudo extends Modo {
        static final int L = 24, W = 4; static final String[][] TE = {
            { "dirt_path,grass_block,dirt_path", "oak_leaves,azalea_leaves,oak_log", "oak_fence", "zombie,skeleton,pillager" }, { "sandstone,smooth_sandstone,sand", "cut_sandstone,chiseled_sandstone,sandstone", "dead_bush", "husk,husk,skeleton" },
            { "netherrack,crimson_nylium,netherrack", "nether_bricks,red_nether_bricks,blackstone", "crimson_fungus", "zombified_piglin,wither_skeleton,piglin" }, { "sculk,deepslate_tiles,sculk", "deepslate_tiles,polished_deepslate,sculk", "soul_lantern", "zombie,skeleton,cave_spider" },
            { "snow_block,packed_ice,snow_block", "blue_ice,packed_ice,snow_block", "sea_lantern", "stray,zombie,stray" }, { "end_stone,end_stone_bricks", "purpur_block,purpur_pillar,end_stone_bricks", "end_rod", "enderman,skeleton,zombie" }, { "stone_bricks,mossy_stone_bricks,cracked_stone_bricks", "stone_bricks,iron_bars,mossy_stone_bricks", "lantern", "vindicator,zombie,spider" } };
        int gen, borra, meta, mejor, dist, record; LivingEntity gig; final List<double[]> minas = new ArrayList<>();
        @Override void medidas() { ax = 12; az = 40; acz = 30; ay = -8; }
        boolean inf() { return op("infinito") > 0; }
        @Override void construir() { gen = borra = 0; meta = op("distancia"); caja(-W - 1, -1, -6, W + 1, -1, -1, "gold_block,yellow_concrete"); hueca(-W - 1, 0, -6, W + 1, 4, -1, "barrier"); caja(-W, 0, -1, W, 3, -1, "air"); for (int i = 0; i < 4; i++) tramo(gen++); }
        void tramo(int k) {
            int z0 = k * L; if (!inf() && z0 > meta + 8) return; String[] q = TE[k % TE.length];
            for (int z = z0; z < z0 + L; z++) { if (!inf() && z > meta + 8) break; for (int x = -W; x <= W; x++) mez(x, -1, z, z >= meta && !inf() ? "gold_block,yellow_concrete" : q[0]); for (int s = -1; s <= 1; s += 2) { for (int y = 0; y < 4 + ((z / 3) & 1); y++) mez(s * (W + 1), y, z, q[1]); pon(s * (W + 1), -1, z, U.b(q[1].split(",")[0])); caja(s * (W + 1), 5, z, s * (W + 1), 9, z, "barrier"); if (z % 6 == 3) pon(s * W, 0, z, U.b(q[2])); } if (z % 12 == 0 && z > 0) { for (int x = -W; x <= W; x++) mez(x, 5, z, q[1]); } }
            if (!inf() && meta >= z0 && meta < z0 + L) { for (int s = -1; s <= 1; s += 2) caja(s * W, 0, meta, s * W, 5, meta, "gold_block"); caja(-W, 6, meta, W, 7, meta, "black_concrete,white_concrete"); }
        }
        void bichos(int k) { if (k == 0) return; String[] q = TE[k % TE.length][3].split(","); for (int i = 0; i < op("densidad"); i++) { int z = k * L + U.ri(2, L - 3); if (!inf() && z > meta - 3) continue; suelta(q[U.R.nextInt(q.length)], z, ""); } }
        LivingEntity suelta(String q, double z, String by) { LivingEntity e = mob(q, loc(U.r(-W + 1, W), .1, z), by); if (e != null) { U.atr(e, "FOLLOW_RANGE", 24); objetivo(e, m.jug()); } return e; }
        @Override Location inicio() { return loc(.5, 0, -3.5); }
        @Override void equipar(Player p) { p.getInventory().setItemInOffHand(U.it("shield", 1, m.grad("<bold>Escudo</bold>"))); rellena(p, 0, U.it("iron_sword", 1, "<white>Espada", "KNOCKBACK:1", "SHARPNESS/DAMAGE_ALL:3")); rellena(p, 1, U.it("cooked_beef", 32)); p.getInventory().setChestplate(U.it("iron_chestplate", 1)); p.getInventory().setLeggings(U.it("iron_leggings", 1)); p.getInventory().setBoots(U.it("iron_boots", 1)); U.poc(p, "speed", 99999, 1); U.poc(p, "regeneration", 99999, 1); }
        @Override void empezar() { mejor = 0; for (int i = 1; i < gen; i++) bichos(i); if (op("gigante") > 0) { gig = mob("zombie", loc(.5, 0, -5), "Gigante"); U.atr(gig, "SCALE", 4); ((io.livetok.mc.entity.Mob) gig).setAware(false); gig.setInvulnerable(true); } }
        @Override void tick() {
            Player p = m.jug(); dist = Math.max(0, (int) (p.getLocation().getZ() - Z)); if (dist > mejor) mejor = dist; record = Math.max(record, mejor);
            while (gen * L < dist + 80 && (inf() || gen * L <= meta + 8)) { tramo(gen); bichos(gen); gen++; } while ((borra + 1) * L < dist - 45) { limpiaTramo(borra++); }
            for (double[] q : new ArrayList<>(minas)) for (Player j : m.jugs()) if (Math.abs(j.getLocation().getX() - q[0]) < .8 && Math.abs(j.getLocation().getZ() - q[1]) < .8) { minas.remove(q); Location l = new Location(w, q[0], Y, q[1]); l.getBlock().setBlockData(U.AIRE, false); m.boom(l.add(0, .3, 0), 2.5, "", ""); j.damage(4); }
            if (gig != null && gig.isValid()) { Location l = gig.getLocation(); double v = .19 + Math.min(.06, dist * .0002); l.setZ(l.getZ() + v); if (l.getZ() < p.getLocation().getZ() - 26) l.setZ(p.getLocation().getZ() - 26); l.setX(X + .5); l.setYaw(0); gig.teleport(l); if (t % 10 == 0) { U.son(l, "entity.iron_golem.step", 2, .5); m.fx.tiembla(l, 12, 1); } if (p.getLocation().getZ() - l.getZ() < 1.8 && !m.protegido(p)) morir(p); }
        }
        void limpiaTramo(int k) { for (int z = k * L; z < (k + 1) * L; z++) for (int x = -W - 1; x <= W + 1; x++) for (int y = -1; y <= 9; y++) bl(x, y, z).setBlockData(U.AIRE, false); for (Entity e : new ArrayList<>(m.ents)) if (e instanceof LivingEntity && e.getLocation().getZ() < Z + (k + 1) * L && e != gig) e.remove(); }
        @Override boolean listo() { return !inf() && t > 20 && dist >= meta; }
        @Override double progreso() { return inf() ? (record == 0 ? 0 : (double) dist / record) : (double) dist / Math.max(1, meta); }
        @Override String estado() { return dist + (inf() ? " m <gray>" + m.est("récord ") + record : "<gray>/" + meta + " m"); }
        @Override void lineas(List<String> l) { l.add(m.dato("distancia", dist + " m")); l.add(m.dato("récord", record + " m")); if (!inf()) l.add(m.dato("meta", meta + " m")); }
        @Override boolean danio(Player p, EntityDamageEvent e) { return !e.getCause().name().matches("FALL|SUFFOCATION"); }
        @Override void caer(Player p) { morir(p); }
        @Override Location blanco() { Player p = m.jug(); return loc(U.r(-W + 1, W), 0, (p == null ? 0 : p.getLocation().getZ() - Z) + U.r(2, 9)); }
        @Override Location centro() { Player p = m.jug(); return loc(.5, 0, (p == null ? 0 : p.getLocation().getZ() - Z) + 5); }
        @Override double radioArena() { return 9; }
        Location ante(double d) { return loc(.5, 0, dist + d); }
        void mueve(int n) { Player p = m.jug(); int z = U.lim(dist + n, 0, inf() ? 999999 : meta); while (gen * L < z + 60 && (inf() || gen * L <= meta + 8)) { tramo(gen); bichos(gen); gen++; } if (z < borra * L) { for (int k = z / L; k < borra; k++) tramo(k); borra = z / L; } m.lleva(p, loc(.5, 0, z + .5)); }
        void monta(String q, int n, String by) { Player p = m.jug(); double a = p.getLocation().getZ() - Z; LivingEntity e = mob(q, p.getLocation(), by); if (e == null) return; ((io.livetok.mc.entity.Mob) e).setAware(false); e.setInvulnerable(true); e.addPassenger(p); double fin = U.lim(a + n, 0, inf() ? 999999 : meta); double[] z = { a }; m.cada(1, 400, k -> { z[0] += Math.signum(fin - a) * .55; boolean ya = fin > a ? z[0] >= fin : z[0] <= fin; e.eject(); Location l = loc(.5, 0, z[0]); l.setYaw(n > 0 ? 0 : 180); e.teleport(l); e.addPassenger(p); U.par(l, "cloud", 4, .3, .02); if (k % 5 == 0) U.son(l, "entity.horse.gallop", 1, 1); if ((int) z[0] / L < borra) mueveSuelo((int) z[0]); if (ya || !p.isOnline()) { p.leaveVehicle(); e.remove(); return false; } return true; }); }
        void mueveSuelo(int z) { while (borra > 0 && borra * L > z - 24) tramo(--borra); }
        @Override boolean efecto(String e, int n, String by) {
            int k = Math.min(n, 30);
            switch (e) {
                case "zombis": for (int i = 0; i < k; i++) { LivingEntity z = suelta("zombie", dist + U.r(9, 20), by); U.atr(z, "MOVEMENT_SPEED", .33); } return true;
                case "piglins": for (int i = 0; i < k; i++) viste(suelta("piglin", dist + U.r(9, 18), by), "golden", "golden_sword"); return true; case "creepers": for (int i = 0; i < k; i++) suelta("creeper", dist + U.r(8, 16), by); return true; case "toro": for (int i = 0; i < Math.min(k, 6); i++) suelta("ravager", dist + U.r(12, 20), by); return true;
                case "slime": case "magma": for (int i = 0; i < Math.min(k, 6); i++) { LivingEntity s = suelta(e.equals("slime") ? "slime" : "magma_cube", dist + 11 + i * 4, by); if (s instanceof io.livetok.mc.entity.Slime q) q.setSize(e.equals("slime") ? 5 : 7); } return true;
                case "muro": for (int i = 0; i < Math.min(k, 8); i++) for (int x = -W; x <= W; x++) for (int y = 0; y < 3; y++) m.fx.pon(bl(x, y, dist + 7 + i * 3), "cobweb", 500); return true;
                case "minas": for (int i = 0; i < Math.min(12 * k, 80); i++) { int x = U.ri(-W, W), z = dist + U.ri(6, 24); Block b = bl(x, 0, z); if (aire(b)) { b.setBlockData(U.b("light_weighted_pressure_plate"), false); minas.add(new double[] { X + x + .5, Z + z + .5 }); } } U.son(ante(6), "block.stone_pressure_plate.click_on", 2, 1); return true;
                case "laseres": for (int i = 0; i < Math.min(k, 12); i++) { int q = i; Location c = ante(8 + i * 4); Modelo x = new Modelo(m, c, 1, "a:red_stained_glass 0 0 0 9 .35 .35;a:shroomlight 0 0 0 9 .14 .14"); if (i == 0) x.llama(by); m.cada(2, 260, u -> { double y = 1 + Math.sin(u * .09 + q) * 1.0; x.va(c.clone().add(0, y, 0)); for (Player p : m.jugs()) { double dy = c.getY() + y - p.getLocation().getY(); if (Math.abs(p.getLocation().getZ() - c.getZ()) < .5 && dy > 0 && dy < 1.8 && !m.protegido(p)) { p.damage(4); p.setFireTicks(40); U.vel(p, new Vector(0, .3, -.8)); } } if (u >= 258) { x.quitar(); return false; } return true; }); } return true;
                case "wardens": for (int i = 0; i < Math.min(4 * k, 12); i++) { LivingEntity q = mob("warden", loc(i % 2 == 0 ? -W + .7 : W + .3, 0, dist + 8 + (i / 2) * 5), by); if (q == null) continue; ((io.livetok.mc.entity.Mob) q).setAware(false); Location l = q.getLocation(); l.setYaw(i % 2 == 0 ? -90 : 90); q.teleport(l); m.cada(20, 400, u -> { Player p = cerca(q.getLocation(), 2.8); if (p != null && !m.protegido(p)) { p.damage(9, q); U.son(l, "entity.warden.attack_impact", 1, 1); } if (u >= 380) q.remove(); return q.isValid(); }); } return true;
                case "flechazos": m.cada(4, k * 12, u -> { for (int i = 0; i < 3; i++) { Location l = loc(U.r(-W, W + 1), U.r(.6, 1.8), dist + 20); var a = m.marca(w.spawnArrow(l, new Vector(0, .06, -1), 1.9f, 2)); a.setDamage(1.5); a.setPersistent(false); m.luego(50, a::remove); } U.son(ante(12), "entity.arrow.shoot", 1, 1); return true; }); return true;
                case "atras": mueve(-n); U.sonP(m.jug(), "entity.enderman.teleport", 1, .6); return true; case "cerdo": monta("pig", n, by); return true; case "caballoatras": monta("horse", -n, by); return true;
                case "botin": for (Player p : m.jugs()) { p.getInventory().addItem(U.uno(U.it("golden_apple", 2), U.it("diamond_sword", 1, "<aqua>Espada de diamante", "SHARPNESS/DAMAGE_ALL:4", "KNOCKBACK:2"), U.it("bow", 1, "<white>Arco", "INFINITY/ARROW_INFINITE:1", "POWER/ARROW_DAMAGE:3"), U.it("totem_of_undying", 1))); p.getInventory().addItem(U.it("arrow", 1)); U.sonP(p, "block.chest.open", 1, 1); } return true;
                case "alargar": if (!inf()) cambia(n); return true; case "acortar": if (!inf()) cambia(-n); return true; default: return false;
            }
        }
        void cambia(int n) { int a = meta; meta = Math.max(dist + 5, meta + n); m.forzados.put("distancia", U.lim(meta, 30, 2000)); for (int k = Math.max(borra, Math.min(a, meta) / L); k <= Math.max(a, meta) / L + 1; k++) { limpiaBloques(k); if (k < gen) tramo(k); } }
        void limpiaBloques(int k) { for (int z = k * L; z < (k + 1) * L; z++) for (int x = -W - 1; x <= W + 1; x++) for (int y = -1; y <= 9; y++) bl(x, y, z).setBlockData(U.AIRE, false); }
        @Override void reiniciar() { super.reiniciar(); m.forzados.remove("distancia"); minas.clear(); for (int k = borra; k <= gen; k++) limpiaBloques(k); construir(); gig = null; }
    }

    // ====================================================================== CAMINO DEL CIELO
    static final class Cielo extends Modo {
        final List<int[]> cam = new ArrayList<>(); final List<String> mat = new ArrayList<>(); int dx, dz, control, largo0, red; int[] fin; static final String[] SU = { "bricks", "polished_granite", "smooth_red_sandstone", "bricks", "waxed_cut_copper" };
        @Override void medidas() { ax = 26; az = 30; acz = 18; ay = -14; }
        @Override int limite() { return Y - 9; }
        @Override void construir() { cam.clear(); mat.clear(); dx = 0; dz = 1; control = 0; fin = new int[] { 0, 0, 0 }; disco(0, -1, 0, 2, "gold_block"); disco(0, -2, 0, 1, "gold_block"); avanza(2, "gold_block"); for (int i = 0; i < op("largo");) { int k = Math.min(op("largo") - i, U.ri(3, 7)); avanza(k, null); i += k; if (i < op("largo")) gira(U.R.nextBoolean()); } largo0 = cam.size(); meta(true); }
        void avanza(int n, String b) { for (int i = 0; i < n; i++) { fin = new int[] { fin[0] + dx, fin[1], fin[2] + dz }; String q = b == null ? SU[(cam.size() / 3) % SU.length] : b; cam.add(fin); mat.add(q); if (!q.equals("air")) pon(fin[0], fin[1] - 1, fin[2], q); if (!q.equals("air") && cam.size() % 9 == 0) pon(fin[0], fin[1] - 2, fin[2], "waxed_oxidized_copper"); } }
        /** Los giros nunca vuelven atrás, así el camino no se cruza consigo mismo. */
        void gira(boolean der) { if (dz == 1) { boolean d = fin[0] > 90 ? false : fin[0] < -90 || der; dx = d ? 1 : -1; dz = 0; } else { dx = 0; dz = 1; } }
        void meta(boolean si) { for (int x = -1; x <= 1; x++) for (int z = -1; z <= 1; z++) { int a = fin[0] + dx * 2 + x, c = fin[2] + dz * 2 + z; pon(a, fin[1] - 1, c, si ? "red_concrete" : "air"); } }
        Location en(int i) { i = U.lim(i, 0, cam.size() - 1); while (i > 0 && mat.get(i).equals("air")) i--; int[] c = cam.get(i); Location l = loc(c[0] + .5, c[1], c[2] + .5); if (i + 1 < cam.size()) { int[] q = cam.get(i + 1); l.setDirection(new Vector(q[0] - c[0], 0, q[2] - c[2])); } return l; }
        int indice(Player p) { int o = 0; double d = 1e9; for (int i = 0; i < cam.size(); i++) { int[] c = cam.get(i); double q = Math.pow(p.getLocation().getX() - X - c[0] - .5, 2) + Math.pow(p.getLocation().getZ() - Z - c[2] - .5, 2); if (q < d) { d = q; o = i; } } return o; }
        @Override Location inicio() { return control > 0 ? en(control) : loc(.5, 0, .5); }
        @Override void equipar(Player p) { U.poc(p, "speed", 99999, 1); rellena(p, 0, U.it("netherite_sword", 1, "<white>Espada", "KNOCKBACK:3", "SHARPNESS/DAMAGE_ALL:5")); }
        @Override void empezar() { rotulo("i", loc(.5, 3, .5), m.grad("<bold>" + m.est("salida") + "</bold>"), 2); }
        @Override void tick() {
            if (t % 10 == 0) rotulo("m", loc(fin[0] + dx * 2 + .5, fin[1] + 3.4, fin[2] + dz * 2 + .5), m.cuenta >= 0 ? "<#ff5a5a><bold>" + (m.num + 1) : "<#ff5a5a><bold>" + m.est("meta"), 3.4); if (t % 5 == 0) U.par(loc(fin[0] + dx * 2 + .5, fin[1] + .3, fin[2] + dz * 2 + .5), "end_rod", 2, 1, .02);
            if (red > 0) { red--; int f = red % 100; boolean rojo = f < 45; if (f == 99 || f == 44) for (Player p : m.jugs()) { m.titulo(p, rojo || f == 44 ? "<#ff3b3b><bold>⬤</bold>" : "<#4dff6a><bold>⬤</bold>", "<white>" + m.est(f == 44 ? "quieto" : "corre"), 0, 40, 4); U.sonP(p, "block.note_block." + (f == 44 ? "bass" : "bell"), 1, 1); } if (rojo && f < 36) for (Player p : m.jugs()) if (p.getVelocity().setY(0).lengthSquared() > .006 || p.isSprinting()) { U.par(p.getLocation(), "explosion", 1, 0, 0); caer(p); } }
        }
        boolean enMeta(Player p) { double x = p.getLocation().getX() - X - .5 - fin[0] - dx * 2, z = p.getLocation().getZ() - Z - .5 - fin[2] - dz * 2, y = p.getLocation().getY() - Y - fin[1]; return Math.abs(x) < 1.8 && Math.abs(z) < 1.8 && y > -.6 && y < 3; }
        @Override boolean listo() { for (Player p : m.jugs()) if (enMeta(p)) return true; return false; }
        @Override double progreso() { Player p = m.jug(); return p == null ? 0 : (double) indice(p) / Math.max(1, cam.size()); }
        @Override String estado() { Player p = m.jug(); return (p == null ? 0 : cam.size() - indice(p)) + " <gray>" + m.est("bloques para la meta"); }
        @Override void lineas(List<String> l) { l.add(m.dato("camino", cam.size())); if (control > 0) l.add(m.dato("control", control)); }
        void anade(Runnable r) { meta(false); r.run(); meta(true); U.son(loc(fin[0], 0, fin[2]), "block.amethyst_block.place", 2, 1.2); Player p = m.jug(); if (p != null) U.sonP(p, "block.amethyst_block.place", 1, 1.3); }
        void quita(int n) { meta(false); for (int i = 0; i < n && cam.size() > 6; i++) { int[] c = cam.remove(cam.size() - 1); mat.remove(mat.size() - 1); for (int k = -1; k <= 1; k++) for (int j = -1; j <= 1; j++) for (int y = -2; y < 4; y++) if (k == 0 && j == 0 || y > -1) pon(c[0] + k, c[1] + y, c[2] + j, "air"); fin = cam.get(cam.size() - 1); int[] a = cam.get(cam.size() - 2); dx = fin[0] - a[0]; dz = fin[2] - a[2]; } meta(true); if (control >= cam.size()) control = cam.size() - 1; }
        @Override Location blanco() { Player p = m.jug(); Location l = en(indice(p) + U.ri(1, 5)); return l; }
        @Override Location centro() { return en(indice(m.jug()) + 3); }
        @Override double radioArena() { return 8; }
        @Override void caer(Player p) { super.caer(p); m.barraAccion(p, "<#ff6b6b>" + m.est("te has caído")); }
        @Override boolean efecto(String e, int n, String by) {
            int k = Math.min(300, n * op("tramo"));
            switch (e) {
                case "recto": anade(() -> avanza(k, null)); return true; case "derecha": anade(() -> { gira(true); avanza(k, null); }); return true; case "izquierda": anade(() -> { gira(false); avanza(k, null); }); return true;
                case "puntos": anade(() -> { for (int i = 0; i < k; i++) { avanza(2, "air"); avanza(1, U.uno("lime_concrete", "yellow_concrete", "light_blue_concrete", "pink_concrete")); } avanza(1, null); }); return true; case "hueco": anade(() -> { for (int i = 0; i < k; i++) { avanza(3, "air"); avanza(3, null); } }); return true;
                case "hielo": anade(() -> avanza(k, "packed_ice")); return true; case "almas": anade(() -> avanza(k, "soul_sand")); return true; case "invisible": anade(() -> { avanza(k, "barrier"); avanza(1, null); }); return true;
                case "tunel": anade(() -> { for (int i = 0; i < k; i++) { avanza(1, "purple_concrete"); for (int s = -1; s <= 1; s++) for (int y = 0; y < 4; y++) if (s != 0 || y == 3) pon(fin[0] + dz * s, fin[1] + y, fin[2] + dx * s, i % 4 == 0 ? "purple_concrete" : "magenta_stained_glass"); } }); return true;
                case "barrotes": anade(() -> { for (int i = 0; i < k; i++) { avanza(1, null); pon(fin[0], fin[1], fin[2], "iron_bars"); avanza(3, null); } }); return true;
                case "plataforma": anade(() -> { for (int i = 0; i < Math.min(k, 8); i++) { avanza(5, "cherry_planks"); int[] c = cam.get(cam.size() - 3); for (int x = -2; x <= 2; x++) for (int z = -2; z <= 2; z++) pon(c[0] + x, c[1] - 1, c[2] + z, (x + z) % 2 == 0 ? "cherry_planks" : "stripped_cherry_wood"); } }); return true;
                case "acortar": quita(k); U.sonP(m.jug(), "block.note_block.chime", 1, 1.4); return true; case "control": control = Math.max(control, indice(m.jug())); { Location l = en(control); l.clone().subtract(0, 1, 0).getBlock().setBlockData(U.b("emerald_block"), false); U.par(l, "totem_of_undying", 40, .4, .3); U.son(l, "block.beacon.activate", 1.4, 1.5); } return true;
                case "dragonfuego": { int a = indice(m.jug()) + 2; Location c = en(a + n / 2); int[] q = { 0 }; Map<Integer, BlockData> old = new HashMap<>(); m.fx.dragonDe(c, U.plano(en(Math.min(cam.size() - 1, a + n)).toVector().subtract(en(a).toVector())), Math.min(18, n / 2.0 + 2), by, (f, u) -> { if (q[0] < n && a + q[0] < cam.size() - 1) { int i = a + q[0]++; int[] z = cam.get(i); Block b = bl(z[0], z[1] - 1, z[2]); if (!aire(b) && !old.containsKey(i)) { old.put(i, b.getBlockData()); U.par(b.getLocation().add(.5, 1, .5), "flame", 20, .4, .05); b.setBlockData(U.b("magma_block"), false); m.luego(12, () -> { m.escombro(b.getLocation().add(.5, .5, .5), b.getBlockData(), b.getLocation().add(.5, 2, .5)); b.setBlockData(U.AIRE, false); }); m.luego(130, () -> { if (i < cam.size()) b.setBlockData(old.get(i), false); }); } } }); return true; }
                case "rival": for (int v = 0; v < Math.min(n, 5); v++) { int q = v; LivingEntity z = viste(mob("zombie", loc(.5, 0, .5), by.isEmpty() ? "Rival" : by), "golden", null); ((io.livetok.mc.entity.Mob) z).setAware(false); z.setInvulnerable(true); double[] s = { -v * 2 }; m.cada(1, 4000, u -> { s[0] += .16 + q * .02; if (!z.isValid()) return false; if (s[0] < 0) return true; if (s[0] >= cam.size() - 1) { z.remove(); for (Player p : m.jugs()) if (!enMeta(p)) { m.titulo(p, "<#ff6b6b><bold>" + m.est("te ganó el rival"), "", 0, 40, 8); control = 0; caer(p); } return false; } int i = (int) s[0]; int[] a = cam.get(i), b = cam.get(i + 1); double f = s[0] - i; Location l = loc(a[0] + (b[0] - a[0]) * f + .5, a[1] + (mat.get(i).equals("air") ? .6 : 0), a[2] + (b[2] - a[2]) * f + .5); l.setDirection(new Vector(b[0] - a[0], 0, b[2] - a[2])); z.teleport(l); return true; }); } return true;
                case "semaforo": red = Math.max(red, 0) + n * 20; return true;
                case "medusas": for (int i = 0; i < Math.min(n, 12); i++) { Location c = en(indice(m.jug()) + 4 + i * 4).add(0, 1.4, 0); Modelo x = new Modelo(m, c, 1.1f, Mo.MEDUSA); if (i == 0) x.llama(by); int q = i; m.cada(1, 500, u -> { Location l = c.clone().add(Math.sin(u * .05 + q) * 2.6, Math.sin(u * .1) * .4, Math.cos(u * .05 + q) * 2.6 * .6); x.va(l); if (u % 6 == 0) { x.esc = 1.1f + (float) Math.sin(u * .2) * .12f; x.gira("b", Math.sin(u * .15) * 14, 0, 0).pose(6); } Player p = cerca(l, 1.9); if (p != null && !m.protegido(p)) { empujar(l, 2.2, .9, by); U.son(l, "entity.squid.squirt", 1, 1); } if (u >= 498) { x.quitar(); return false; } return true; }); } return true;
                case "arcoiris": { int a = indice(m.jug()); m.cada(2, n * 2 + 200, u -> { int i = u / 2; if (i < n && a + i < cam.size() - 1) { int[] c = cam.get(a + i), d = cam.get(a + i + 1); int px = d[2] - c[2], pz = d[0] - c[0]; String[] co = { "red", "orange", "yellow", "lime", "light_blue", "purple" }; for (int s = -1; s <= 1; s++) m.fx.pon(bl(c[0] + px * s, c[1] - 1, c[2] + pz * s), co[(a + i) % 6] + "_concrete", 400); U.son(loc(c[0], 0, c[2]), "block.note_block.chime", 1, .6 + (i % 12) * .1); return true; } return false; }); return true; }
                case "ghasts": for (int i = 0; i < Math.min(n, 6); i++) { LivingEntity g = mob("ghast", en(indice(m.jug())).add(U.r(-14, 14), 9, U.r(10, 18)), by); objetivo(g, m.jug()); m.luego(600, g::remove); } return true;
                case "alinicio": control = 0; for (Player p : m.jugs()) caer(p); return true; case "alameta": for (Player p : m.jugs()) { m.lleva(p, loc(fin[0] + dx * 2 + .5, fin[1], fin[2] + dz * 2 + .5)); U.sonP(p, "item.chorus_fruit.teleport", 1, 1); } return true; default: return false;
            }
        }
        void borraTodo() { for (int[] c : cam) for (int x = -3; x <= 3; x++) for (int z = -3; z <= 3; z++) for (int y = -2; y < 4; y++) { Block b = bl(c[0] + x, c[1] + y, c[2] + z); if (!aire(b)) b.setBlockData(U.AIRE, false); } meta(false); }
        @Override void reiniciar() { super.reiniciar(); borraTodo(); red = 0; construir(); }
        @Override void terminar() { borraTodo(); }
    }

    // ====================================================================== DEFENSA DE LA TORRE
    static final class Torre extends Modo {
        static final int[][][] MAPAS = { { { 0, 30 }, { 0, 20 }, { -10, 20 }, { -10, 8 }, { 8, 8 }, { 8, -4 }, { 0, -4 }, { 0, -14 } }, { { -14, 28 }, { -14, 16 }, { 12, 16 }, { 12, 4 }, { -12, 4 }, { -12, -6 }, { 0, -6 }, { 0, -14 } }, { { 14, 30 }, { 14, -2 }, { -12, -2 }, { -12, 22 }, { 2, 22 }, { 2, 8 }, { 0, 8 }, { 0, -14 } } };
        static final class En { LivingEntity e; double s, v; int n; String t, by; boolean aliado; }
        final List<En> en = new ArrayList<>(); final List<int[]> hu = new ArrayList<>(); int dianas, max, vel, frio, sup, pasan, bajas; int[][] ruta; double largo; final List<Entity> nieves = new ArrayList<>();
        @Override void medidas() { ax = 20; az = 26; acz = 8; ruta = MAPAS[op("mapa") - 1]; }
        @Override void construir() {
            for (int x = -18; x <= 18; x++) for (int z = -17; z <= 33; z++) mez(x, -1, z, "grass_block,grass_block,grass_block,moss_block"); largo = 0;
            for (int i = 0; i + 1 < ruta.length; i++) { int[] a = ruta[i], b = ruta[i + 1]; largo += Math.abs(a[0] - b[0]) + Math.abs(a[1] - b[1]); for (int x = Math.min(a[0], b[0]) - 1; x <= Math.max(a[0], b[0]) + 1; x++) for (int z = Math.min(a[1], b[1]) - 1; z <= Math.max(a[1], b[1]) + 1; z++) mez(x, -1, z, "dirt_path,dirt_path,gravel,coarse_dirt"); }
            int[] g = ruta[0]; for (int s = -1; s <= 1; s += 2) caja(g[0] + s * 3, 0, g[1] + 1, g[0] + s * 3, 5, g[1] + 1, "blackstone,polished_blackstone_bricks"); caja(g[0] - 3, 6, g[1] + 1, g[0] + 3, 6, g[1] + 1, "gilded_blackstone,polished_blackstone_bricks"); caja(g[0] - 2, 0, g[1] + 2, g[0] + 2, 5, g[1] + 2, "purple_stained_glass,magenta_stained_glass");
            caja(-7, 0, -16, 7, 9, -16, "stone_bricks,mossy_stone_bricks,stone_bricks"); caja(-2, 0, -16, 2, 4, -16, "obsidian"); caja(-1, 0, -16, 1, 3, -16, "nether_portal[axis=x]"); for (int x = -7; x <= 7; x += 2) pon(x, 10, -16, "stone_bricks"); pon(-3, 5, -15, "lantern"); pon(3, 5, -15, "lantern");
            hu.clear(); for (int y = 5; y <= 9; y++) for (int x = -6; x <= 6; x++) hu.add(new int[] { x, y }); hu.sort((p, q) -> (p[1] * 20 + Math.abs(p[0])) - (q[1] * 20 + Math.abs(q[0])));
            for (int s = -1; s <= 1; s += 2) for (int q = -1; q <= 1; q += 2) caja(s * 2, 0, 12 + q * 2, s * 2, 7, 12 + q * 2, "spruce_log"); caja(-3, 8, 9, 3, 8, 15, "spruce_planks"); caja(-2, 0, 12, -2, 7, 12, "spruce_fence"); hueca(-3, 9, 9, 3, 9, 15, "spruce_fence"); hueca(-3, 10, 9, 3, 12, 15, "barrier"); for (int s = -1; s <= 1; s += 2) for (int q = -1; q <= 1; q += 2) pon(s * 3, 10, 12 + q * 3, "lantern");
        }
        @Override Location inicio() { Location l = loc(.5, 9, 12.5); l.setYaw(180); return l; }
        @Override int limite() { return Y - 6; }
        @Override void equipar(Player p) { rellena(p, 0, U.it("bow", 1, m.grad("<bold>Arco infinito</bold>"), "INFINITY/ARROW_INFINITE:1", "POWER/ARROW_DAMAGE:5")); ItemStack c = U.it("crossbow", 1, "<white>Ballesta rápida", "QUICK_CHARGE:5", "MULTISHOT:1", "INFINITY/ARROW_INFINITE:1"); rellena(p, 1, c); rellena(p, 9, U.it("arrow", 64)); rellena(p, 10, U.it("arrow", 64)); }
        @Override void empezar() { en.clear(); dianas = 0; bajas = pasan = 0; vel = frio = sup = 0; max = 1; masDianas(op("dianas")); }
        void masDianas(int n) { for (int[] h : hu) { if (n <= 0) break; Block b = bl(h[0], h[1], -15); if (aire(b)) { b.setBlockData(U.b("target"), false); U.par(b.getLocation().add(.5, .5, 1), "crit", 6, .3, .1); n--; dianas++; } } dianas += n; if (n > 0) extra += n; max = Math.max(max, dianas); U.son(loc(0, 7, -15), "block.respawn_anchor.charge", 2, .8); }
        int extra;
        Location pos(double s) { for (int i = 0; i + 1 < ruta.length; i++) { int[] a = ruta[i], b = ruta[i + 1]; double l = Math.abs(a[0] - b[0]) + Math.abs(a[1] - b[1]); if (s <= l || i + 2 == ruta.length) { double f = Math.min(1, s / l); Location q = loc(a[0] + (b[0] - a[0]) * f + .5, 0, a[1] + (b[1] - a[1]) * f + .5); q.setDirection(new Vector(b[0] - a[0], 0, b[1] - a[1])); return q; } s -= l; } return loc(0, 0, 0); }
        void mete(String q, int vida, String mat, double v, double esc, int n, String by) { for (int i = 0; i < Math.min(n, 60); i++) m.luego(1 + i * 9, () -> { if (en.size() > 120) return; LivingEntity e = mob(q, pos(0), by); if (e == null) return; ((io.livetok.mc.entity.Mob) e).setAware(false); viste(e, mat, null); if (esc != 1) U.atr(e, "SCALE", esc); En z = new En(); z.e = e; z.n = vida; z.v = v * U.r(.92, 1.08); z.t = mat; z.by = by; en.add(z); U.son(pos(0), "block.portal.travel", .15, 2); }); }
        @Override void tick() {
            if (vel > 0) vel--; if (frio > 0) frio--; if (sup > 0) sup--; double k = op("velocidad") / 10.0 * (vel > 0 ? 1.8 : 1) * (frio > 0 ? .3 : 1);
            for (En z : new ArrayList<>(en)) { if (!z.e.isValid()) { en.remove(z); continue; } z.s += (z.aliado ? -1.5 : k) * z.v * .11; z.e.teleport(z.aliado ? gira(pos(Math.max(0, z.s))) : pos(z.s)); if (frio > 0 && t % 10 == 0) U.par(z.e.getLocation().add(0, 1, 0), "snowflake", 3, .3, .01);
                if (z.aliado) { boolean b = z.s <= 0; for (En o : en) if (!o.aliado && Math.abs(o.s - z.s) < 2.2) b = true; if (b) { Location l = z.e.getLocation(); en.remove(z); z.e.remove(); U.par(l, "explosion_emitter", 1, 0, 0); U.son(l, "entity.generic.explode", 1.6, 1); for (En o : new ArrayList<>(en)) if (o.e.getLocation().distance(l) < 5) hiere(o, 4); } }
                else if (z.s >= largo) { en.remove(z); z.e.remove(); pasan++; masDianas(z.n > 9 ? 5 : z.n > 4 ? 3 : 1); U.son(loc(0, 2, -15), "block.portal.travel", .4, 1.4); if (op("limite") > 0 && dianas >= op("limite")) { m.perder(); return; } } }
            nieves.removeIf(e -> !e.isValid()); if (t % 14 == 0) for (Entity g : nieves) { En o = null; double d = 13; for (En z : en) if (!z.aliado && z.e.getLocation().distance(g.getLocation()) < d) { d = z.e.getLocation().distance(g.getLocation()); o = z; } if (o != null) { Location a = g.getLocation().add(0, 1.6, 0), b = o.e.getLocation().add(0, 1, 0); Vector v = b.toVector().subtract(a.toVector()); for (int i = 0; i < 10; i++) U.par(a.clone().add(v.clone().multiply(i / 10.0)), "item_snowball", 1, 0, 0); U.son(a, "entity.snow_golem.shoot", 1, 1); hiere(o, 1); } }
        }
        static Location gira(Location l) { l.setYaw(l.getYaw() + 180); return l; }
        void hiere(En z, int n) { z.n -= n; Location l = z.e.getLocation().add(0, 1, 0); z.e.playEffect(io.livetok.mc.EntityEffect.HURT); if (z.n <= 0) { en.remove(z); bajas++; U.par(l, "poof", 20, .3, .06); U.son(l, "entity.experience_orb.pickup", 1, 1.4); z.e.remove(); } else { U.par(l, "crit", 10, .3, .2); U.son(l, "item.armor.equip_chain", 1, 1); String[] g = { "leather", "iron", "diamond", "netherite" }; if (z.t != null && !z.t.equals("golden")) viste(z.e, z.n >= 6 ? g[3] : z.n >= 4 ? g[2] : z.n >= 3 ? g[1] : z.n >= 2 ? g[0] : null, null); if (z.n == 1 && z.t != null && z.e.getEquipment() != null) z.e.getEquipment().clear(); } }
        @Override void golpe(Entity e, Player p, EntityDamageByEntityEvent ev) { ev.setCancelled(true); if (p == null) return; for (En z : new ArrayList<>(en)) if (z.e == e && !z.aliado) hiere(z, 1); if (ev.getDamager() instanceof Projectile a) { if (sup > 0) estalla(a.getLocation()); a.remove(); } }
        void estalla(Location l) { U.par(l, "explosion", 2, .3, 0); U.son(l, "entity.generic.explode", .8, 1.4); for (En z : new ArrayList<>(en)) if (!z.aliado && z.e.getLocation().distance(l) < 3.6) hiere(z, 2); }
        @Override void proyectil(ProjectileHitEvent e) { Block b = e.getHitBlock(); if (b == null || !(e.getEntity().getShooter() instanceof Player)) return; if (sup > 0) estalla(e.getEntity().getLocation()); if (b.getType() == Material.TARGET) { quitaDiana(b); if (sup > 0) for (int x = -1; x <= 1; x++) for (int y = -1; y <= 1; y++) { Block q = b.getRelative(x, y, 0); if (q.getType() == Material.TARGET) quitaDiana(q); } e.getEntity().remove(); } }
        void quitaDiana(Block b) { U.trozos(b.getLocation().add(.5, .5, .5), b.getBlockData(), 20, .3); U.son(b.getLocation(), "block.note_block.bell", 2, 1.6); dianas--; if (extra > 0) { extra--; } else b.setBlockData(U.AIRE, false); }
        @Override boolean listo() { return t > 20 && dianas <= 0; }
        @Override double progreso() { return 1 - (double) dianas / Math.max(1, max); }
        @Override String estado() { return dianas + " <gray>" + m.est("dianas · ") + "<white>" + en.size() + " <gray>" + m.est("criaturas"); }
        @Override void lineas(List<String> l) { l.add(m.dato("dianas", dianas + (op("limite") > 0 ? "<gray>/" + op("limite") : ""))); l.add(m.dato("criaturas", en.size())); l.add(m.dato("eliminadas", bajas)); }
        @Override Location blanco() { return en.isEmpty() ? m.jug().getLocation() : U.R.nextBoolean() ? m.jug().getLocation() : en.get(U.R.nextInt(en.size())).e.getLocation(); }
        @Override Location centro() { return loc(.5, 0, 8); }
        @Override int impacto(Location c, double r, String by) { for (En z : new ArrayList<>(en)) if (z.e.getLocation().distance(c) < r + 1) hiere(z, 3); empujar(c, r + 2, .4, by); return 1; }
        @Override boolean efecto(String e, int n, String by) {
            switch (e) {
                case "zombi": mete("zombie", 1, null, 1, 1, n, by); return true; case "zombicuero": mete("zombie", 2, "leather", 1, 1, n, by); return true; case "zombihierro": mete("zombie", 3, "iron", 1, 1, n, by); return true; case "zombidiamante": mete("zombie", 5, "diamond", .95, 1, n, by); return true; case "zombinetherite": mete("zombie", 7, "netherite", .9, 1, n, by); return true;
                case "gigante": mete("zombie", 12, "netherite", .7, 2.4, n, by); return true; case "esqueletos": mete("skeleton", 1, null, 1.35, 1, n, by); return true; case "piglin": mete("piglin_brute", 3, null, 1.5, 1, n, by); return true; case "warden": mete("warden", 20, null, .6, 1, n, by); return true; case "devastador": mete("ravager", 14, null, .8, 1, n, by); return true; case "bruja": mete("witch", 3, null, .9, 1, n, by); m.fx.pocion("blindness", 4, 1, "entity.witch.throw"); return true;
                case "dianas": masDianas(Math.min(n, 2000)); return true; case "blindar": for (En z : en) if (!z.aliado) { z.n = Math.min(12, z.n + 2); z.t = "x"; if (z.e instanceof io.livetok.mc.entity.Zombie) viste(z.e, z.n >= 6 ? "netherite" : z.n >= 4 ? "diamond" : "iron", null); } U.son(m.jug().getLocation(), "item.armor.equip_netherite", 2, 1); return true; case "desblindar": for (En z : new ArrayList<>(en)) if (z.n > 1 && !z.aliado) hiere(z, z.n - 1); return true;
                case "congelarlos": frio = n * 20; U.son(m.jug().getLocation(), "block.glass.break", 1, .6); return true; case "acelerarlos": vel = n * 20; return true; case "superarco": sup = n * 20; U.sonP(m.jug(), "item.trident.thunder", .6, 1.4); return true; case "matar": for (En z : new ArrayList<>(en)) if (!z.aliado) hiere(z, 99); return true;
                case "nieve": for (int i = 0; i < Math.min(n, 12); i++) { LivingEntity g = mob("snow_golem", pos(U.r(largo * .2, largo * .9)).add(U.uno(-2.4, 2.4), 0, U.uno(-2.4, 2.4)), by); if (g != null) { ((io.livetok.mc.entity.Mob) g).setAware(false); g.setInvulnerable(true); nieves.add(g); } } return true;
                case "creeperaliado": for (int i = 0; i < Math.min(n, 20); i++) m.luego(1 + i * 12, () -> { LivingEntity c = mob("creeper", pos(largo), by); if (c == null) return; ((io.livetok.mc.entity.Mob) c).setAware(false); c.setGlowing(true); En z = new En(); z.e = c; z.s = largo; z.v = 1; z.n = 1; z.aliado = true; en.add(z); }); return true;
                default: return false;
            }
        }
        @Override void reiniciar() { super.reiniciar(); en.clear(); nieves.clear(); extra = 0; for (int[] h : hu) bl(h[0], h[1], -15).setBlockData(U.AIRE, false); }
    }

    // ====================================================================== MURO DE ARENA
    static final class Muro extends Modo {
        int a, h, L, quedan, max, pala; static final String[] CO = { "red", "orange", "yellow", "lime", "light_blue", "blue", "purple", "pink" };
        @Override void medidas() { a = op("ancho") / 2; h = op("alto"); L = Math.max(24, op("filas") + 14); ax = a + 3; az = L / 2 + 6; acz = L / 2; ay = -3; }
        @Override void construir() {
            for (int z = -5; z <= L + 1; z++) { for (int x = -a - 1; x <= a + 1; x++) pon(x, -1, z, z < 1 ? "smooth_quartz" : (z / 2) % 2 == 0 ? "white_concrete" : "light_gray_concrete"); for (int s = -1; s <= 1; s += 2) { caja(s * (a + 1), 0, z, s * (a + 1), h - 1, z, z % 6 == 0 ? "quartz_pillar" : "white_stained_glass"); pon(s * (a + 1), h, z, z % 6 == 0 ? "sea_lantern" : "smooth_quartz"); caja(s * (a + 1), h + 1, z, s * (a + 1), h + 9, z, "barrier"); } }
            caja(-a - 1, 0, L + 1, a + 1, h, L + 1, "quartz_bricks"); caja(-a, 1, L + 1, a, h - 1, L + 1, "emerald_block"); caja(-a - 1, 0, -6, a + 1, h + 9, -6, "barrier"); for (int i = 0; i < op("filas"); i++) plano(L - i, false);
        }
        void plano(int z, boolean cae) { String c = CO[Math.floorMod(z, CO.length)] + "_concrete_powder"; for (int x = -a; x <= a; x++) for (int y = 0; y < h; y++) { if (cae) { if (y < 3) { int yy = y; m.cae(loc(x + .5, h + 4 + yy * 1.2, z + .5), c); } else { int xx = x, yy = y; m.luego(22, () -> { Block b = bl(xx, yy, z); if (aire(b)) b.setBlockData(U.b(c), false); }); } } else pon(x, y, z, c); } }
        @Override Location inicio() { return loc(.5, 0, -2.5); }
        @Override void equipar(Player p) { rellena(p, 0, U.it("netherite_shovel", 1, m.grad("<bold>Pala</bold>"), "EFFICIENCY/DIG_SPEED:10")); rellena(p, 1, U.it("netherite_pickaxe", 1, "<white>Pico para el hormigón", "EFFICIENCY/DIG_SPEED:5")); U.poc(p, "haste", 99999, 2); }
        boolean en(Block b) { int x = b.getX() - X, y = b.getY() - Y, z = b.getZ() - Z; return Math.abs(x) <= a && y >= 0 && y < h + 6 && z >= 1 && z <= L; }
        @Override boolean rompible(Block b) { return en(b) && !aire(b) && b.getType() != Material.BARRIER; }
        @Override boolean aterriza(FallingBlock f, Block b) { return en(b) && b.getY() < Y + h; }
        @Override void roto(Player p, Block b) { int k = pala > 0 ? 3 : op("pala"), q = k / 2; if (k > 1) for (int i = -q; i < k - q; i++) for (int j = -q; j < k - q; j++) for (int z = 0; z < (pala > 0 ? 2 : 1); z++) { Block o = b.getRelative(i, j, z); if (!o.equals(b) && rompible(o) && es(o, "POWDER")) { U.trozos(o.getLocation().add(.5, .5, .5), o.getBlockData(), 3, .2); o.setBlockData(U.AIRE, true); } } }
        int cuenta(int z) { int n = 0; for (int x = -a; x <= a; x++) for (int y = 0; y < h + 2; y++) if (!aire(bl(x, y, z))) n++; return n; }
        @Override void tick() { if (pala > 0) pala--; if (t % 6 == 0) { quedan = 0; for (int z = 1; z <= L; z++) quedan += cuenta(z); max = Math.max(max, quedan); rotulo("n", loc(.5, h + 3, L + .5), m.cuenta >= 0 ? "<#ff5a5a><bold>" + (m.num + 1) : m.grad("<bold>" + quedan + "</bold>"), 6); } for (Player p : m.jugs()) { Block c = p.getEyeLocation().getBlock(); if (t % 10 == 0 && rompible(c)) { Location l = p.getLocation(); while (l.getZ() > Z - 2 && rompible(l.clone().add(0, 1, 0).getBlock())) l.subtract(0, 0, 1); m.lleva(p, l); } } }
        @Override boolean listo() { return t > 20 && quedan == 0 && m.ents.stream().noneMatch(e -> e instanceof FallingBlock && e.isValid()); }
        @Override double progreso() { return max == 0 ? 0 : 1 - (double) quedan / max; }
        @Override String estado() { return quedan + " <gray>" + m.est("bloques"); }
        @Override void lineas(List<String> l) { l.add(m.dato("bloques", quedan)); l.add(m.dato("filas", (int) Math.ceil(quedan / (double) ((2 * a + 1) * h)))); }
        /** Primera fila vacía contando desde el jugador hacia el fondo. */
        int hueco() { for (int z = L; z >= 1; z--) if (cuenta(z) == 0) return z; return -1; }
        int primera() { for (int z = 1; z <= L; z++) if (cuenta(z) > 0) return z; return -1; }
        @Override Location blanco() { int z = primera(); return loc(U.r(-a, a + 1), 1, (z < 0 ? L / 2 : z) + U.r(0, 3)); }
        @Override Location centro() { int z = primera(); return loc(.5, 0, z < 0 ? L / 2.0 : Math.min(L - 3, z + 3)); }
        @Override double radioArena() { return Math.max(a, 4); }
        void echate(int z) { for (Player p : m.jugs()) if (p.getLocation().getZ() > Z + z - .4) { Location l = loc(p.getLocation().getX() - X, 0, z - 1.5); l.setDirection(p.getLocation().getDirection()); m.lleva(p, l); } }
        @Override boolean efecto(String e, int n, String by) {
            switch (e) {
                case "fila": m.cada(14, Math.min(n, 50) * 14, q -> { if (q / 14 >= n) return false; int z = hueco(); if (z < 0) return false; echate(z); plano(z, true); U.son(loc(0, h, z), "block.sand.place", 2, .7); return true; }); return true;
                case "arena": for (int i = 0; i < Math.min(n, 300); i++) m.luego(1 + i / 3, () -> m.cae(loc(U.ri(-a, a) + .5, h + 7, U.ri(1, L) + .5), U.uno(CO) + "_concrete_powder")); return true;
                case "hormigon": m.cada(8, Math.min(n, 20) * 8, q -> { if (q / 8 >= n) return false; int z = hueco(); if (z < 0) return false; echate(z); for (int x = -a; x <= a; x++) for (int y = 0; y < h; y++) bl(x, y, z).setBlockData(U.b(CO[Math.floorMod(z, 8)] + "_concrete"), false); U.son(loc(0, 0, z), "block.stone.place", 2, .5); return true; }); return true;
                case "quitarfila": m.cada(5, n * 5, q -> { if (q / 5 >= n) return false; int z = primera(); if (z < 0) return false; vuela(z); return true; }); return true; case "palagrande": pala = n * 20; return true;
                case "ola": for (int i = 0; i < Math.min(n, 5); i++) m.luego(1 + i * 40, () -> { int z0 = primera(); if (z0 < 0) return; for (int k = 0; k < 3; k++) { int z = z0 + k; m.luego(1 + k * 8, () -> { for (int x = -a; x <= a; x++) for (int y = 0; y < h; y++) { Block b = bl(x, y, z); if (es(b, "POWDER")) b.setBlockData(U.b(b.getType().name().toLowerCase().replace("_powder", "")), false); U.par(loc(x + .5, y + .5, z), "splash", 4, .4, .1); } U.son(loc(0, 1, z), "entity.generic.splash", 2, .6); }); } }); return true;
                case "dragonfilas": { int z = primera(); m.fx.dragonDe(loc(.5, h, (z < 0 ? 1 : z) + n / 2.0), new Vector(0, 0, 1), n / 2.0 + 2, by, (f, u) -> { int q = f.getBlockZ() - Z; for (int k = -1; k <= 0; k++) if (q + k >= (z < 0 ? 1 : z) && q + k < z + n && cuenta(q + k) > 0) vuela(q + k); }); return true; }
                case "withers": { LivingEntity q = mob("wither", loc(.5, h + 4, L / 2.0), by); if (q == null) return true; ((io.livetok.mc.entity.Mob) q).setAware(false); q.setInvulnerable(true); if (q instanceof io.livetok.mc.entity.Boss b && b.getBossBar() != null) b.getBossBar().setVisible(false); m.cada(8, n * 24, u -> { Location d = loc(U.ri(-a, a) + .5, U.ri(0, h - 1) + .5, U.ri(1, L) + .5), o = q.getLocation().add(0, 2, 0); Vector v = d.toVector().subtract(o.toVector()); for (int i = 0; i < 14; i++) U.par(o.clone().add(v.clone().multiply(i / 14.0)), "smoke", 2, .05, 0); U.son(o, "entity.wither.shoot", .7, 1); U.par(d, "explosion", 1, 0, 0); String c = U.uno(CO); boolean con = U.R.nextInt(3) == 0; for (int i = 0; i < 6; i++) { Block b = d.clone().add(U.ri(-1, 1), U.ri(-1, 1), U.ri(-1, 1)).getBlock(); if (en(b) && b.getY() < Y + h && aire(b) && cerca(b.getLocation().add(.5, 0, .5), 1.6) == null) b.setBlockData(U.b(c + (con ? "_concrete" : "_concrete_powder")), true); } if (u >= n * 24 - 8) { q.remove(); return false; } return true; }); return true; }
                case "alinicio": for (Player p : m.jugs()) caer(p); return true; default: return false;
            }
        }
        void vuela(int z) { for (int x = -a; x <= a; x++) for (int y = 0; y < h + 2; y++) { Block b = bl(x, y, z); if (aire(b)) continue; if (U.R.nextInt(5) == 0) m.escombro(b.getLocation().add(.5, .5, .5), b.getBlockData(), loc(.5, h / 2.0, z - 1)); b.setBlockData(U.AIRE, false); } U.son(loc(0, 1, z), "block.sand.break", 2, .7); U.par(loc(.5, h / 2.0, z + .5), "explosion", 4, a * .4, 0); }
        @Override void reiniciar() { super.reiniciar(); max = 0; pala = 0; for (int z = 1; z <= L; z++) for (int x = -a; x <= a; x++) for (int y = 0; y < h + 3; y++) bl(x, y, z).setBlockData(U.AIRE, false); for (int i = 0; i < op("filas"); i++) plano(L - i, false); }
    }
}
