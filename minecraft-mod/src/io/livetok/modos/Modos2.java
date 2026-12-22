package io.livetok.modos;

import io.livetok.mod.*;
import java.util.ArrayList;
import java.util.Collections;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

import io.livetok.mc.Art;
import io.livetok.mc.DyeColor;
import io.livetok.mc.Location;
import io.livetok.mc.Material;
import io.livetok.mc.block.Block;
import io.livetok.mc.block.BlockFace;
import io.livetok.mc.block.data.BlockData;
import io.livetok.mc.entity.Entity;
import io.livetok.mc.entity.LivingEntity;
import io.livetok.mc.entity.Mob;
import io.livetok.mc.entity.Painting;
import io.livetok.mc.entity.Player;
import io.livetok.mc.entity.Projectile;
import io.livetok.mc.entity.Sheep;
import io.livetok.mc.entity.Snowball;
import io.livetok.mc.event.block.Action;
import io.livetok.mc.event.entity.EntityDamageByEntityEvent;
import io.livetok.mc.event.entity.ProjectileHitEvent;
import io.livetok.mc.event.player.PlayerInteractEvent;
import io.livetok.mc.util.Vector;

/** Segundo grupo: granja, casa, ovejas, parkour, pintura, rey, acuática y cuadros. */
final class Modos2 {
    private Modos2() {}
    static void sinIA(LivingEntity e) { if (e instanceof Mob x) x.setAware(false); }
    /** Mueve hacia un punto a una criatura que no se mueve sola; true si ha llegado. */
    static boolean paso(LivingEntity e, Location d, double v) { Location l = e.getLocation(); Vector q = d.toVector().subtract(l.toVector()).setY(0); double k = q.length(); if (k < v) { return true; } q.multiply(v / k); l.add(q); l.setY(l.getY() + U.lim(d.getY() - l.getY(), -.25, .25)); l.setDirection(q); e.teleport(l); return false; }

    // ====================================================================== GRANJA
    static final class Granja extends Modo {
        static final String[] CU = { "wheat", "carrots", "potatoes", "beetroots" }; static final class An { LivingEntity e; int hp; double v, r; boolean tierra, bueno, lobo; Location d; }
        final List<An> an = new ArrayList<>(); int r, maduras, total, tope;
        @Override void medidas() { r = op("radio"); ax = az = r + 2; tope = op("cultivo") == 3 ? 3 : 7; }
        String c(int e) { return CU[op("cultivo")] + "[age=" + U.lim(e, 0, tope) + "]"; }
        @Override void construir() {
            caja(-r, -1, -r, r, -1, r, "farmland[moisture=7]"); caja(-r, -2, -r, r, -2, r, "dirt"); hueca(-r - 1, -1, -r - 1, r + 1, -1, r + 1, "stripped_oak_log"); hueca(-r - 2, 0, -r - 2, r + 2, 0, r + 2, "oak_fence"); hueca(-r - 2, 1, -r - 2, r + 2, 4, r + 2, "barrier"); hueca(-r - 2, -1, -r - 2, r + 2, -1, r + 2, "dirt_path");
            for (int x = -r; x <= r; x++) for (int z = -r; z <= r; z++) pon(x, 0, z, c(0)); for (int[] e : new int[][] { { 1, 1 }, { 1, -1 }, { -1, 1 }, { -1, -1 } }) { pon(e[0] * (r + 2), 1, e[1] * (r + 2), "lantern"); }
            int k = r + 6; caja(-3, 0, k, 3, 4, k + 5, "red_terracotta,red_concrete"); caja(-2, 0, k + 1, 2, 3, k + 4, "air"); for (int i = 0; i <= 4; i++) caja(-4 + i, 5 + i, k - 1, 4 - i, 5 + i, k + 6, "spruce_planks"); caja(-1, 0, k, 1, 2, k, "white_concrete"); caja(0, 0, k, 0, 1, k, "air"); pon(-6, 0, k, "hay_block"); pon(-6, 1, k, "hay_block"); pon(-7, 0, k, "hay_block"); pon(6, 0, k, "carved_pumpkin[facing=north]");
            int q = -r - 6; pon(q, 0, 0, "oak_fence"); pon(q, 1, 0, "hay_block"); pon(q, 2, 0, "carved_pumpkin[facing=east]"); pon(q, 1, 1, "oak_fence"); pon(q, 1, -1, "oak_fence");
        }
        @Override Location inicio() { return loc(.5, 0, .5); }
        @Override void equipar(Player p) { nieve(p); U.poc(p, "speed", 99999, 1); }
        static void nieve(Player p) { rellena(p, 0, U.it("snowball", 16)); rellena(p, 1, U.it("snowball", 16)); }
        @Override void empezar() { an.clear(); total = (2 * r + 1) * (2 * r + 1); }
        boolean en(int x, int z) { return Math.abs(x) <= r && Math.abs(z) <= r; }
        int edad(int x, int z) { Block b = bl(x, 0, z); return b.getBlockData() instanceof io.livetok.mc.block.data.Ageable a ? a.getAge() : -1; }
        void crece(int cx, int cz, int k, int cuanto) { for (int x = -k; x <= k; x++) for (int z = -k; z <= k; z++) if (x * x + z * z <= k * k + 1 && en(cx + x, cz + z)) { int e = edad(cx + x, cz + z); bl(cx + x, 0, cz + z).setBlockData(U.b(c(e < 0 ? 0 : e + cuanto)), false); if (U.R.nextInt(3) == 0) U.par(loc(cx + x + .5, .5, cz + z + .5), "happy_villager", 2, .3, 0); } }
        void come(double cx, double cz, double k, boolean tierra) { int q = (int) Math.ceil(k); int bx = (int) Math.floor(cx - X), bz = (int) Math.floor(cz - Z); for (int x = -q; x <= q; x++) for (int z = -q; z <= q; z++) if (x * x + z * z <= k * k + .3 && en(bx + x, bz + z)) { int e = edad(bx + x, bz + z); if (e > 0 || tierra && e == 0) { U.trozos(loc(bx + x + .5, .4, bz + z + .5), U.b("hay_block"), 5, .2); bl(bx + x, 0, bz + z).setBlockData(tierra ? U.AIRE : U.b(c(0)), false); } } }
        void mete(String q, int n, int hp, double v, double rr, boolean tierra, String by) { for (int i = 0; i < Math.min(n, 40); i++) { double a = U.r(0, 6.28); LivingEntity e = mob(q, loc(.5 + Math.cos(a) * r, 0, .5 + Math.sin(a) * r), by); if (e == null) return; sinIA(e); An x = new An(); x.e = e; x.hp = hp; x.v = v; x.r = rr; x.tierra = tierra; x.bueno = q.equals("villager"); x.lobo = q.equals("wolf"); if (e instanceof io.livetok.mc.entity.Slime s) s.setSize(q.equals("slime") ? 4 : 6); an.add(x); if (x.bueno || x.lobo) m.luego(x.lobo ? 700 : 500, () -> { an.remove(x); U.par(e.getLocation(), "poof", 14, .3, .03); e.remove(); }); } }
        @Override void tick() {
            for (An x : new ArrayList<>(an)) {
                if (!x.e.isValid()) { an.remove(x); continue; }
                if (x.lobo) { An o = null; double d = 1e9; for (An y : an) if (!y.bueno && !y.lobo && y.e.getLocation().distanceSquared(x.e.getLocation()) < d) { d = y.e.getLocation().distanceSquared(x.e.getLocation()); o = y; } if (o != null && paso(x.e, o.e.getLocation(), .32)) { U.son(x.e.getLocation(), "entity.wolf.growl", 1, 1.2); hiere(o, 3, x.e.getLocation()); } continue; }
                if (x.d == null || paso(x.e, x.d, x.v)) { if (x.d != null) { if (x.bueno) crece((int) Math.floor(x.d.getX() - X), (int) Math.floor(x.d.getZ() - Z), 1, 7); else { come(x.d.getX(), x.d.getZ(), x.r, x.tierra); U.son(x.d, x.r > 1.5 ? "entity.slime.jump" : "entity.generic.eat", .6, 1); } } x.d = busca(x.bueno, x.e.getLocation()); }
                else if (!x.bueno && x.r > 1.5 && t % 6 == 0) come(x.e.getLocation().getX(), x.e.getLocation().getZ(), x.r - .6, x.tierra);
            }
            if (t % 8 == 0) { maduras = 0; for (int x = -r; x <= r; x++) for (int z = -r; z <= r; z++) if (edad(x, z) >= tope) maduras++; rotulo("n", loc(.5, 6, .5), m.cuenta >= 0 ? "<#ff5a5a><bold>" + (m.num + 1) : m.grad("<bold>" + maduras * 100 / total + "%</bold>"), 5); }
            if (t % 20 == 0) for (Player p : m.jugs()) nieve(p);
        }
        Location busca(boolean verde, Location a) { Location o = null; double d = 1e9; for (int i = 0; i < 14; i++) { int x = U.ri(-r, r), z = U.ri(-r, r); boolean ok = verde ? edad(x, z) < tope : edad(x, z) > 0; Location l = loc(x + .5, 0, z + .5); double q = l.distanceSquared(a) + (ok ? 0 : 5000); if (q < d) { d = q; o = l; } } return o; }
        void hiere(An x, int n, Location de) { if (x.bueno || x.lobo) return; x.hp -= n; x.e.playEffect(io.livetok.mc.EntityEffect.HURT); Location l = x.e.getLocation(); U.par(l.clone().add(0, .8, 0), "item_snowball", 10, .3, .1); if (x.hp <= 0) { an.remove(x); U.par(l.clone().add(0, .5, 0), "poof", 18, .3, .05); U.son(l, "entity.experience_orb.pickup", 1, 1.3); x.e.remove(); } else { l.add(U.plano(l.toVector().subtract(de.toVector())).multiply(1.4)); l.setX(U.lim(l.getX(), X - r, X + r + 1)); l.setZ(U.lim(l.getZ(), Z - r, Z + r + 1)); x.e.teleport(l); U.son(l, "entity.player.attack.knockback", .8, 1.2); } }
        @Override void golpe(Entity e, Player p, EntityDamageByEntityEvent ev) { ev.setCancelled(true); if (p != null) for (An x : new ArrayList<>(an)) if (x.e == e) hiere(x, 1, p.getLocation()); }
        @Override void proyectil(ProjectileHitEvent e) { if (!(e.getEntity() instanceof Snowball)) return; Location l = e.getEntity().getLocation(); if (e.getHitEntity() != null) { for (An x : new ArrayList<>(an)) if (x.e == e.getHitEntity()) hiere(x, 1, l.clone().subtract(e.getEntity().getVelocity())); return; } crece((int) Math.floor(l.getX() - X), (int) Math.floor(l.getZ() - Z), op("alcance"), 4); U.son(l, "item.bone_meal.use", 1, 1.2); }
        @Override boolean listo() { return t > 20 && maduras >= total; }
        @Override double progreso() { return (double) maduras / Math.max(1, total); }
        @Override String estado() { return maduras * 100 / Math.max(1, total) + "% <gray>" + m.est("del campo listo"); }
        @Override void lineas(List<String> l) { l.add(m.dato("maduras", maduras + "<gray>/" + total)); l.add(m.dato("animales", an.stream().filter(x -> !x.bueno && !x.lobo).count())); }
        @Override Location blanco() { return loc(U.r(-r, r + 1), 0, U.r(-r, r + 1)); }
        @Override Location centro() { return loc(.5, 0, .5); }
        @Override double radioArena() { return r; }
        @Override int impacto(Location c, double q, String by) { come(c.getX(), c.getZ(), q, true); empujar(c, q + 2, .4, by); for (An x : new ArrayList<>(an)) if (x.e.getLocation().distance(c) < q) hiere(x, 2, c); return 1; }
        @Override boolean efecto(String e, int n, String by) {
            switch (e) {
                case "oveja": mete("sheep", n, 2, .09, 1, false, by); return true; case "cerdo": mete("pig", n, 2, .13, 1, false, by); return true; case "vaca": mete("cow", n, 3, .07, 1, true, by); return true; case "gallina": mete("chicken", n, 1, .11, .5, false, by); return true; case "zorro": mete("fox", n, 2, .26, .5, false, by); return true;
                case "devastador": mete("ravager", n, 6, .19, 2, true, by); return true; case "slime": mete("slime", n, 5, .1, 2.2, false, by); return true; case "magma": mete("magma_cube", n, 7, .11, 3, true, by); return true; case "aldeano": mete("villager", n, 9, .12, 1, false, by); return true; case "aldeanolisto": mete("villager", n, 9, .3, 1, false, by); return true; case "lobo": mete("wolf", n, 9, .3, 1, false, by); return true;
                case "caballos": for (int v = 0; v < Math.min(n, 4); v++) for (int i = -2; i <= 2; i++) { LivingEntity h = mob("horse", loc(i * (r / 2.5) + .5, 0, -r - 1), i == 0 ? by : ""); sinIA(h); Location l = h.getLocation(); m.cada(1, 200, u -> { l.add(0, 0, .5); l.setYaw(0); h.teleport(l); if (u % 3 == 0) come(l.getX(), l.getZ(), 1.4, false); if (u % 6 == 0) U.son(l, "entity.horse.gallop", 1, 1); empujar(l, 1.8, .9, ""); if (l.getZ() > Z + r + 2) { h.remove(); return false; } return true; }); } return true;
                case "llenar": m.cada(1, r + 2, u -> { for (int i = -u; i <= u; i++) for (int s = -1; s <= 1; s += 2) { if (en(i, s * u)) crece(i, s * u, 0, 7); if (en(s * u, i)) crece(s * u, i, 0, 7); } U.son(centro(), "block.note_block.chime", 1, .7 + u * .08); return u <= r; }); return true;
                case "vaciar": m.cada(1, r + 2, u -> { for (int i = -u; i <= u; i++) for (int s = -1; s <= 1; s += 2) { if (en(i, s * u)) bl(i, 0, s * u).setBlockData(U.AIRE, false); if (en(s * u, i)) bl(s * u, 0, i).setBlockData(U.AIRE, false); } U.son(centro(), "block.crop.break", 2, .6); return u <= r; }); return true;
                case "dragonfuego": for (int i = 0; i < Math.min(n, 4); i++) m.luego(1 + i * 60, () -> m.fx.dragonDe(centro(), m.fx.azar(), r, by, (f, u) -> { if (u % 3 == 0) come(f.getX(), f.getZ(), 2.6, true); U.par(f, "flame", 20, 1, .05); })); return true;
                case "withervuelo": for (int i = 0; i < Math.min(n, 4); i++) { LivingEntity q = mob("wither", loc(U.r(-r, r), 7, U.r(-r, r)), by); sinIA(q); q.setInvulnerable(true); if (q instanceof io.livetok.mc.entity.Boss b && b.getBossBar() != null) b.getBossBar().setVisible(false); double f = U.r(0, 6); m.cada(1, 260, u -> { Location l = loc(.5 + Math.cos(f + u * .03) * r * .8, 7, .5 + Math.sin(f + u * .03) * r * .8); l.setYaw((float) Math.toDegrees(f + u * .03)); q.teleport(l); if (u % 16 == 0) { Location d = blanco(); Modelo c = new Modelo(m, l, .5f, "black_concrete 0 0 0 1 1 1;white_concrete .22 .1 .51 .25 .2 .05;white_concrete -.22 .1 .51 .25 .2 .05"); U.son(l, "entity.wither.shoot", 1, 1); m.fx.vuela(c, l, d, 14, 0, (k, z) -> U.par(z, "smoke", 3, .1, 0), () -> { c.quitar(); m.boom(d, 2.2, "", ""); }); } if (u >= 258) { q.remove(); return false; } return true; }); } return true;
                case "telaranas": for (int i = 0; i < Math.min(n, 8); i++) { int z = U.ri(-r, r); boolean q = U.R.nextBoolean(); for (int x = -r; x <= r; x++) m.fx.pon(q ? bl(x, 1, z) : bl(z, 1, x), "cobweb", 300); } return true;
                default: return false;
            }
        }
        @Override void reiniciar() { super.reiniciar(); an.clear(); maduras = 0; for (int x = -r; x <= r; x++) for (int z = -r; z <= r; z++) { bl(x, -1, z).setBlockData(U.b("farmland[moisture=7]"), false); bl(x, 0, z).setBlockData(U.b(c(0)), false); } }
    }

    // ====================================================================== CASA
    static final class Casa extends Modo {
        final List<Object[]> plan = new ArrayList<>(); final Map<Long, Integer> pos = new HashMap<>(); int hechos, manos; final Map<Block, Integer> fuego = new HashMap<>();
        static long q(int x, int y, int z) { return ((long) (x + 64) << 16) | ((long) (y + 64) << 8) | (z + 64); }
        void p(int x, int y, int z, String b) { Long k = q(x, y, z); if (b == null) { Integer i = pos.remove(k); if (i != null) plan.get(i)[3] = null; return; } if (pos.containsKey(k)) { plan.get(pos.get(k))[3] = b; return; } pos.put(k, plan.size()); plan.add(new Object[] { x, y, z, b }); }
        void c(int a, int b, int c, int x, int y, int z, String s) { for (int j = b; j <= y; j++) for (int i = a; i <= x; i++) for (int k = c; k <= z; k++) p(i, j, k, s); }
        void h(int a, int b, int c, int x, int y, int z, String s) { for (int j = b; j <= y; j++) for (int i = a; i <= x; i++) for (int k = c; k <= z; k++) if (i == a || i == x || k == c || k == z) p(i, j, k, s); }
        void disena() {
            plan.clear(); pos.clear();
            switch (op("diseno")) {
                case 2: c(-6, 0, -5, 6, 0, 5, "stone_bricks"); h(-6, 1, -5, 6, 5, 5, "stone_bricks"); for (int x = -6; x <= 6; x += 2) { p(x, 6, -5, "stone_bricks"); p(x, 6, 5, "stone_bricks"); } for (int z = -5; z <= 5; z += 2) { p(-6, 6, z, "stone_bricks"); p(6, 6, z, "stone_bricks"); } for (int sx = -1; sx <= 1; sx += 2) for (int sz = -1; sz <= 1; sz += 2) { int cx = sx * 6, cz = sz * 5; h(cx - 1, 0, cz - 1, cx + 1, 8, cz + 1, "deepslate_bricks"); c(cx - 1, 9, cz - 1, cx + 1, 9, cz + 1, "deepslate_tiles"); p(cx - 1, 10, cz - 1, "deepslate_tiles"); p(cx + 1, 10, cz + 1, "deepslate_tiles"); p(cx - 1, 10, cz + 1, "deepslate_tiles"); p(cx + 1, 10, cz - 1, "deepslate_tiles"); p(cx, 10, cz, "red_wool"); p(cx, 11, cz, "red_wool"); } c(-1, 1, -5, 1, 3, -5, null); p(-2, 3, -6, "red_wool"); p(2, 3, -6, "red_wool"); p(-2, 2, -6, "red_wool"); p(2, 2, -6, "red_wool"); break;
                case 3: h(-3, 0, -3, 3, 14, 3, "bricks"); for (int y = 4; y <= 12; y += 4) { h(-3, y, -3, 3, y, 3, "stone_bricks"); p(0, y - 2, -3, "yellow_stained_glass"); p(0, y - 2, 3, "yellow_stained_glass"); p(-3, y - 2, 0, "yellow_stained_glass"); p(3, y - 2, 0, "yellow_stained_glass"); } c(-4, 15, -4, 4, 15, 4, "stone_bricks"); h(-4, 16, -4, 4, 16, 4, "stone_brick_wall"); for (int i = 0; i < 4; i++) c(-3 + i, 17 + i, -3 + i, 3 - i, 17 + i, 3 - i, "blue_concrete"); for (int x = -3; x <= 3; x += 6) for (int z = -3; z <= 3; z += 6) p(x, 16, z, "stone_bricks"); c(0, 1, -3, 0, 2, -3, null); break;
                case 4: c(-7, 0, -5, 7, 0, 5, "smooth_quartz"); h(-7, 1, -5, 3, 4, 5, "white_concrete"); c(-6, 1, -5, -2, 3, -5, "light_blue_stained_glass"); c(-7, 2, -3, -7, 3, 3, "light_blue_stained_glass"); c(-7, 5, -5, 7, 5, 5, "gray_concrete"); c(7, 1, -5, 7, 4, -5, "gray_concrete"); c(7, 1, 5, 7, 4, 5, "gray_concrete"); h(-3, 6, -3, 7, 9, 5, "white_concrete"); c(-2, 7, -3, 6, 8, -3, "light_blue_stained_glass"); c(-4, 10, -4, 7, 10, 5, "gray_concrete"); c(4, 0, -4, 6, 0, 4, "light_blue_concrete"); c(1, 1, -5, 2, 2, -5, null); for (int z = -4; z <= 4; z += 4) p(-5, 6, z, "azalea_leaves"); break;
                default: c(-5, 0, -4, 5, 0, 4, "cobblestone"); h(-5, 1, -4, 5, 4, 4, "oak_planks"); for (int sx = -1; sx <= 1; sx += 2) for (int sz = -1; sz <= 1; sz += 2) c(sx * 5, 1, sz * 4, sx * 5, 4, sz * 4, "oak_log"); for (int s = -1; s <= 1; s += 2) { c(s * 3, 2, -4, s * 3, 3, -4, "glass"); c(s * 3, 2, 4, s * 3, 3, 4, "glass"); c(s * 5, 2, -1, s * 5, 3, 1, "glass"); } c(0, 1, -4, 0, 2, -4, null); for (int i = 0; i <= 4; i++) for (int x = -6; x <= 6; x++) { p(x, 5 + i, -5 + i, "dark_oak_planks"); p(x, 5 + i, 5 - i, "dark_oak_planks"); if (i < 4 && Math.abs(x) == 5) for (int z = -4 + i; z <= 4 - i; z++) p(x, 5 + i, z, "oak_planks"); } c(-6, 10, 0, 6, 10, 0, "dark_oak_slab"); c(3, 9, 2, 3, 11, 2, "bricks"); p(3, 12, 2, "campfire"); p(-1, 3, -5, "lantern[hanging=false]");
            }
            plan.removeIf(o -> o[3] == null); plan.sort((x, y) -> (Integer) x[1] - (Integer) y[1]); pos.clear(); for (int i = 0; i < plan.size(); i++) { Object[] o = plan.get(i); pos.put(q((Integer) o[0], (Integer) o[1], (Integer) o[2]), i); }
        }
        @Override void medidas() { ax = 14; az = 14; disena(); }
        @Override void construir() { for (int x = -12; x <= 12; x++) for (int z = -12; z <= 12; z++) mez(x, -1, z, Math.abs(x) <= 8 && Math.abs(z) <= 7 ? "coarse_dirt,dirt,packed_mud" : "grass_block,grass_block,moss_block"); caja(-1, -1, -12, 1, -1, -8, "dirt_path"); hueca(-13, 0, -13, 13, 0, 13, "spruce_fence"); hueca(-13, 1, -13, 13, 5, 13, "barrier"); for (int[] e : new int[][] { { -10, -9 }, { 10, -9 } }) { pon(e[0], 0, e[1], "crafting_table"); pon(e[0] + 1, 0, e[1], "oak_planks"); pon(e[0] + 1, 1, e[1], "oak_planks"); pon(e[0], 0, e[1] + 1, "bricks"); } pon(-13, 1, -13, "lantern"); pon(13, 1, -13, "lantern"); }
        @Override Location inicio() { return loc(.5, 0, -10); }
        @Override void equipar(Player p) { rellena(p, 0, U.it("oak_planks", 64, m.grad("<bold>Construir</bold> <gray>(clic derecho)"))); rellena(p, 1, U.it("water_bucket", 1, "<#5eb0ff>Apagar fuego")); rellena(p, 2, U.it("netherite_sword", 1, "<white>Espada", "SHARPNESS/DAMAGE_ALL:5", "KNOCKBACK:2")); U.poc(p, "speed", 99999, 1); U.poc(p, "jump_boost", 99999, 2); }
        Block b(int i) { Object[] o = plan.get(i); return bl((Integer) o[0], (Integer) o[1], (Integer) o[2]); }
        void cuenta() { hechos = 0; for (int i = 0; i < plan.size(); i++) if (!aire(b(i))) hechos++; }
        int falta() { for (int i = 0; i < plan.size(); i++) if (aire(b(i))) return i; return -1; }
        boolean coloca(boolean anima) { int i = falta(); if (i < 0) return false; Block b = b(i); BlockData d = U.b((String) plan.get(i)[3]); b.setBlockData(d, false); Location l = b.getLocation().add(.5, .5, .5); hechos++; if (anima) { Player p = m.jug(); Modelo x = new Modelo(m, p.getEyeLocation(), .4f, "stone 0 0 0 1 1 1"); x.bloque(d); m.luego(1, () -> { x.va(l); x.esc = 1.01f; x.pose(5); }); m.luego(8, x::quitar); } U.son(l, "block.wood.place", 1, .8 + .6 * i / plan.size()); U.par(l, "happy_villager", 3, .4, 0); for (Player p : m.jugs()) if (p.getEyeLocation().getBlock().equals(b) || p.getLocation().getBlock().equals(b)) { Location q = p.getLocation(); q.setY(b.getY() + 1); m.lleva(p, q); } return true; }
        @Override void clic(PlayerInteractEvent e) { if (e.getHand() != io.livetok.mc.inventory.EquipmentSlot.HAND) return; boolean der = e.getAction().name().startsWith("RIGHT"); if (!der) return; e.setCancelled(true); Material q = e.getPlayer().getInventory().getItemInMainHand().getType(); if (q == Material.OAK_PLANKS) { int n = manos > 0 ? Math.max(8, op("manos") * 4) : op("manos"); for (int i = 0; i < n; i++) if (!coloca(i < 6)) break; } else if (q == Material.WATER_BUCKET) { Location o = e.getPlayer().getEyeLocation(); Vector d = o.getDirection(); for (int i = 0; i < 14; i++) { U.par(o.clone().add(d.clone().multiply(i * .6)), "splash", 6, .15, .1); } U.son(o, "entity.generic.splash", .8, 1.3); for (Block f : new ArrayList<>(fuego.keySet())) { Vector v = f.getLocation().add(.5, .5, .5).toVector().subtract(o.toVector()); if (v.length() < 16 && v.normalize().dot(d) > .82) { fuego.remove(f); U.par(f.getLocation().add(.5, .7, .5), "large_smoke", 8, .2, .02); U.son(f.getLocation(), "block.fire.extinguish", 1, 1); } } } }
        @Override void tick() {
            if (manos > 0) manos--; if (t % 10 == 0) { cuenta(); rotulo("n", loc(.5, 15, .5), m.cuenta >= 0 ? "<#ff5a5a><bold>" + (m.num + 1) : m.grad("<bold>" + hechos * 100 / plan.size() + "%</bold>"), 5); int i = falta(); if (i >= 0) { Location l = b(i).getLocation().add(.5, .5, .5); U.polvo(l, U.color(m.c1()), 1.2, 6, .35); } }
            if (t % 4 == 0) for (Block f : new ArrayList<>(fuego.keySet())) { U.par(f.getLocation().add(.5, .9, .5), "flame", 5, .3, .02); if (aire(f)) { fuego.remove(f); continue; } int k = fuego.get(f) - 4; if (k <= 0) { fuego.remove(f); f.setBlockData(U.AIRE, false); U.par(f.getLocation().add(.5, .5, .5), "large_smoke", 12, .3, .03); U.son(f.getLocation(), "block.fire.extinguish", .6, .7); BlockFace[] c = { BlockFace.UP, BlockFace.EAST, BlockFace.WEST, BlockFace.NORTH, BlockFace.SOUTH }; Block o = f.getRelative(U.uno(c)); if (rompible(o) && fuego.size() < 30) fuego.put(o, 110); } else fuego.put(f, k); }
        }
        @Override boolean rompible(Block b) { return !aire(b) && pos.containsKey(q(b.getX() - X, b.getY() - Y, b.getZ() - Z)); }
        @Override boolean rompe(Player p, Block b) { return false; }
        @Override boolean listo() { return t > 20 && hechos >= plan.size(); }
        @Override double progreso() { return (double) hechos / Math.max(1, plan.size()); }
        @Override String estado() { return hechos * 100 / Math.max(1, plan.size()) + "% <gray>" + m.est("construido"); }
        @Override void lineas(List<String> l) { l.add(m.dato("bloques", hechos + "<gray>/" + plan.size())); if (!fuego.isEmpty()) l.add(m.dato("en llamas", "<#ff8a3d>" + fuego.size())); }
        @Override Location blanco() { if (hechos > 0 && U.R.nextInt(4) > 0) for (int i = 0; i < 20; i++) { Block b = b(U.R.nextInt(plan.size())); if (!aire(b)) return b.getLocation().add(.5, 1, .5); } return loc(U.r(-6, 6), 0, U.r(-5, 5)); }
        @Override Location centro() { return loc(.5, 0, .5); }
        @Override double radioArena() { return 8; }
        @Override boolean efecto(String e, int n, String by) {
            switch (e) {
                case "construir": m.cada(1, n * 2, u -> { boolean ok = coloca(n < 40); if (n >= 40) coloca(false); return ok && u < n - 1; }); return true; case "terminar": m.cada(1, 400, u -> { for (int i = 0; i < Math.max(2, plan.size() / 60); i++) if (!coloca(i == 0)) return false; return true; }); return true; case "manos": manos = n * 20; return true;
                case "creepers": for (int i = 0; i < Math.min(n, 20); i++) { LivingEntity c = mob("creeper", loc(U.uno(-11.5, 11.5), 0, U.r(-11, 11)), by); sinIA(c); Location d = loc(U.r(-3, 4), 0, U.r(-3, 4)); int[] me = { 0 }; m.cada(1, 600, u -> { if (!c.isValid()) return false; if (me[0] == 0 && (paso(c, d, .11) || Math.abs(c.getLocation().getX() - X) < 6.5 && Math.abs(c.getLocation().getZ() - Z) < 5.5)) { me[0] = u; U.son(c.getLocation(), "entity.creeper.primed", 1.4, 1); } if (me[0] > 0 && u - me[0] >= 26) { Location l = c.getLocation(); c.remove(); m.boom(l.add(0, 1, 0), 3.2, by, ""); return false; } return true; }); } return true;
                case "comeslime": for (int i = 0; i < Math.min(n, 10); i++) { LivingEntity s = mob("slime", loc(U.r(-10, 10), 0, U.uno(-10.0, 10.0)), by); ((io.livetok.mc.entity.Slime) s).setSize(4); sinIA(s); U.atr(s, "MAX_HEALTH", 16); int[] k = { 0 }; Location[] d = { blanco() }; m.cada(1, 800, u -> { if (!s.isValid()) return false; Location q = d[0].clone(); q.setY(Y); if (paso(s, q, .14) || u % 60 == 59) { Block o = null; for (int y = 0; y < 12 && o == null; y++) { Block z = bl(d[0].getBlockX() - X, y, d[0].getBlockZ() - Z); if (rompible(z)) o = z; } if (o != null) { U.trozos(o.getLocation().add(.5, .5, .5), o.getBlockData(), 25, .3); o.setBlockData(U.AIRE, false); U.son(o.getLocation(), "entity.generic.eat", 1.4, .6); k[0]++; } d[0] = blanco(); } if (k[0] >= 3) { U.par(s.getLocation(), "item_slime", 30, .5, .1); U.son(s.getLocation(), "entity.player.burp", 1, .6); s.remove(); return false; } return true; }); } return true;
                case "fuego": for (int i = 0; i < Math.min(n, 30); i++) for (int k = 0; k < 20; k++) { Block b = b(U.R.nextInt(plan.size())); if (!aire(b) && !fuego.containsKey(b)) { fuego.put(b, 160); U.son(b.getLocation(), "item.firecharge.use", 1, 1); break; } } return true;
                case "derribar": m.cada(1, 300, u -> { for (int k = 0; k < Math.max(3, plan.size() / 30); k++) { int i = -1; for (int j = plan.size() - 1; j >= 0; j--) if (!aire(b(j))) { i = j; break; } if (i < 0) return false; Block b = b(i); if (k % 4 == 0) m.escombro(b.getLocation().add(.5, .5, .5), b.getBlockData(), centro()); b.setBlockData(U.AIRE, false); } U.son(centro(), "block.wood.break", 1.5, .6); return true; }); return true;
                default: return false;
            }
        }
        @Override void reiniciar() { super.reiniciar(); fuego.clear(); manos = 0; for (int i = 0; i < plan.size(); i++) b(i).setBlockData(U.AIRE, false); hechos = 0; }
    }

    // ====================================================================== OVEJAS FUERA
    static final class Ovejas extends Modo {
        static final String[] NI = { "white", "blue", "lime", "purple", "yellow", "magenta", "orange", "cyan", "light_blue", "red", "brown", "gray", "pink", "green", "light_gray", "black" };
        static final class Ov { Sheep e; int n, c; double z; } final List<Ov> ov = new ArrayList<>(); int f, L, fuera, sup;
        @Override void medidas() { f = op("filas"); L = op("largo"); ax = f / 2 + 3; az = L / 2 + 8; acz = L / 2; }
        double cx(int c) { return c - f / 2 + .5; }
        @Override void construir() {
            int a = f / 2 + 1; for (int z = 0; z <= L; z++) for (int x = -a + 1; x < a; x++) mez(x, -1, z, (x & 1) == 0 ? "grass_block,moss_block" : "lime_terracotta,moss_block"); for (int s = -1; s <= 1; s += 2) for (int z = -1; z <= L + 1; z++) { pon(s * a, 0, z, "oak_log[axis=z]"); pon(s * a, 1, z, z % 4 == 0 ? "lantern" : "oak_fence"); }
            caja(-a, -1, -6, a, -1, -1, "spruce_planks"); hueca(-a, 0, -7, a, 0, -1, "oak_log"); caja(-a + 1, 0, -6, a - 1, 0, -2, "air"); hueca(-a, 1, -7, a, 5, -1, "barrier"); caja(-a, 0, L + 1, a, 5, L + 1, "oak_log,stripped_oak_log"); for (int c = 0; c < f; c++) caja(c - f / 2, 0, L + 1, c - f / 2, 1, L + 1, "black_concrete"); for (int x = -a; x <= a; x++) for (int k = 0; k < 3; k++) pon(x, 6 + (k > 1 ? 1 : 0), L + k, "red_wool");
        }
        @Override Location inicio() { return loc(.5, 0, -3.5); }
        @Override void equipar(Player p) { rellena(p, 0, U.it("bow", 1, m.grad("<bold>Arco</bold>"), "INFINITY/ARROW_INFINITE:1", "POWER/ARROW_DAMAGE:1")); rellena(p, 1, U.it("snowball", 16)); rellena(p, 2, U.it("snowball", 16)); rellena(p, 9, U.it("arrow", 64)); }
        @Override void empezar() { ov.clear(); fuera = 0; for (int i = 0; i < op("inicio"); i++) mete(U.ri(1, 4), U.R.nextInt(f), ""); }
        void mete(int n, int c, String by) { if (ov.size() > 220) return; Ov o = new Ov(); o.n = n; o.c = c; o.z = L + U.r(-.4, .4); o.e = (Sheep) mob("sheep", loc(cx(c), 0, o.z), by); sinIA(o.e); viste(o, by); ov.add(o); }
        void viste(Ov o, String by) { try { o.e.setColor(DyeColor.valueOf(NI[U.lim(o.n, 1, 16) - 1].toUpperCase())); } catch (Throwable x) { /* nada */ } if (by == null || by.isEmpty()) { if (o.n > 1) { o.e.customName(U.mm("<white><bold>" + o.n)); o.e.setCustomNameVisible(true); } else if (by != null) o.e.setCustomNameVisible(false); } }
        @Override void tick() { if (sup > 0) sup--; for (Ov o : new ArrayList<>(ov)) { if (!o.e.isValid()) { ov.remove(o); continue; } double tope = .2; for (Ov q : ov) if (q != o && q.c == o.c && q.z < o.z && q.z > o.z - 1.25) { tope = 99; break; } if (tope < 99 && o.z > tope) o.z -= .045 + o.n * .0012; Location l = loc(cx(o.c), 0, o.z); l.setYaw(180); if (t % 24 < 6 && o.z > .3) l.add(0, .12, 0); o.e.teleport(l); if (o.z <= .3 && t % 100 == 0 && o.n < 16) { o.n++; viste(o, null); U.son(l, "entity.sheep.ambient", 1, .7); } } if (t % 10 == 0) rotulo("n", loc(.5, 8.5, L), m.cuenta >= 0 ? "<#ff5a5a><bold>" + (m.num + 1) : m.grad("<bold>" + ov.size() + "</bold>"), 6); if (t % 20 == 0) for (Player p : m.jugs()) { rellena(p, 1, U.it("snowball", 16)); rellena(p, 2, U.it("snowball", 16)); } }
        void baja(Ov o, int n) { o.n -= n; Location l = o.e.getLocation().add(0, .8, 0); U.trozos(l, U.b(NI[U.lim(o.n, 1, 16) - 1] + "_wool"), 16, .3); if (o.n <= 0) { ov.remove(o); fuera++; U.son(l, "entity.sheep.death", .8, 1.5); U.son(l, "entity.experience_orb.pickup", 1, .8 + (fuera % 12) * .08); U.par(l, "poof", 12, .3, .05); o.e.remove(); } else { viste(o, null); o.z = Math.min(L, o.z + .5); U.son(l, "entity.sheep.shear", 1, 1); } }
        @Override void golpe(Entity e, Player p, EntityDamageByEntityEvent ev) { ev.setCancelled(true); if (p == null) return; for (Ov o : new ArrayList<>(ov)) if (o.e == e) { baja(o, 1); if (sup > 0) for (Ov q : new ArrayList<>(ov)) if (q != o && Math.abs(q.c - o.c) <= 1 && Math.abs(q.z - o.z) < 2.2) baja(q, 1); } if (ev.getDamager() instanceof Projectile a) a.remove(); }
        @Override void proyectil(ProjectileHitEvent e) { if (e.getEntity() instanceof Snowball && e.getHitEntity() != null) for (Ov o : new ArrayList<>(ov)) if (o.e == e.getHitEntity()) baja(o, 1); }
        @Override boolean listo() { return t > 20 && ov.isEmpty(); }
        @Override double progreso() { return ov.isEmpty() ? 1 : (double) fuera / (fuera + ov.size()); }
        @Override String estado() { return ov.size() + " <gray>" + m.est("ovejas dentro"); }
        @Override void lineas(List<String> l) { l.add(m.dato("ovejas", ov.size())); l.add(m.dato("fuera", fuera)); int k = 0; for (Ov o : ov) k += o.n; l.add(m.dato("niveles", k)); }
        @Override Location blanco() { return ov.isEmpty() || U.R.nextInt(4) == 0 ? loc(U.r(-f / 2.0, f / 2.0), 0, U.r(-5, 3)) : ov.get(U.R.nextInt(ov.size())).e.getLocation(); }
        @Override Location centro() { return loc(.5, 0, L / 2.0); }
        @Override int impacto(Location c, double r, String by) { for (Ov o : new ArrayList<>(ov)) if (o.e.getLocation().distance(c) < r + .6) { o.n = Math.min(16, o.n + 2); viste(o, null); U.par(o.e.getLocation().add(0, 1, 0), "angry_villager", 4, .3, 0); } empujar(c, r + 2, .5, by); return 1; }
        @Override boolean efecto(String e, int n, String by) {
            switch (e) {
                case "oveja": for (int i = 0; i < Math.min(n, 60); i++) m.luego(1 + i * 3, () -> mete(U.ri(1, 9), U.R.nextInt(f), by)); return true; case "blanca": for (int i = 0; i < Math.min(n, 60); i++) m.luego(1 + i * 3, () -> mete(1, U.R.nextInt(f), by)); return true; case "roja": for (int i = 0; i < Math.min(n, 40); i++) m.luego(1 + i * 3, () -> mete(10, U.R.nextInt(f), by)); return true; case "negra": for (int i = 0; i < Math.min(n, 40); i++) m.luego(1 + i * 3, () -> mete(16, U.R.nextInt(f), by)); return true;
                case "hilera": for (int i = 0; i < Math.min(n, 15); i++) { int q = i; m.luego(1 + i * 30, () -> { int k = U.ri(1, Math.min(16, 3 + q)); for (int c = 0; c < f; c++) mete(k, c, c == f / 2 ? by : ""); U.son(loc(0, 2, L), "entity.sheep.ambient", 2, .6); }); } return true;
                case "subir": Collections.shuffle(ov); for (int i = 0; i < Math.min(n, ov.size()); i++) { Ov o = ov.get(i); o.n = Math.min(16, o.n + 1); viste(o, null); U.par(o.e.getLocation().add(0, 1.4, 0), "witch", 8, .3, .1); } return true;
                case "invocador": for (int i = 0; i < Math.min(n, 4); i++) { LivingEntity q = mob("evoker", loc(U.r(-f / 2.0, f / 2.0), 0, L - 3), by); sinIA(q); m.cada(30, 320, u -> { if (!q.isValid()) return false; if (!ov.isEmpty()) { Ov o = ov.get(U.R.nextInt(ov.size())); Vector v = o.e.getLocation().toVector().subtract(q.getLocation().toVector()); for (int k = 0; k < 14; k++) U.par(q.getLocation().add(0, 1.6, 0).add(v.clone().multiply(k / 14.0)), "witch", 2, .1, 0); o.n = Math.min(16, Math.max(10, o.n + 2)); viste(o, null); U.son(q.getLocation(), "entity.evoker.cast_spell", 1.6, 1); } if (u >= 300) q.remove(); return q.isValid(); }); } return true;
                case "disparos": m.cada(3, Math.min(n, 200) * 3, u -> { if (ov.isEmpty()) return false; Ov o = ov.get(U.R.nextInt(ov.size())); Location b = o.e.getLocation().add(0, .8, 0), a = b.clone().add(U.r(-3, 3), 10, -8); Modelo x = new Modelo(m, a, .5f, Mo.FLECHA); m.fx.vuela(x, a, b, 5, 0, null, () -> { x.quitar(); if (o.e.isValid()) baja(o, 1); }); U.son(b, "entity.arrow.shoot", 1, 1.2); return u / 3 < n - 1; }); return true;
                case "fuera": for (Ov o : new ArrayList<>(ov)) m.luego(U.ri(1, 24), () -> { if (o.e.isValid()) baja(o, 99); }); return true; case "superarco": sup = n * 20; return true; default: return false;
            }
        }
        @Override void reiniciar() { super.reiniciar(); ov.clear(); sup = 0; }
    }

    // ====================================================================== TORRE DE PARKOUR
    static final class Parkour extends Modo {
        static final String[][] ES = { { "purpur_block", "purpur_pillar", "magenta_glazed_terracotta", "end_rod" }, { "oak_planks", "stripped_oak_log", "spruce_planks", "lantern" }, { "quartz_bricks", "quartz_pillar", "smooth_quartz", "sea_lantern" }, { "black_concrete", "cyan_concrete", "magenta_concrete", "sea_lantern" } };
        final List<int[]> ps = new ArrayList<>(); int h, control, rec; final Map<java.util.UUID, Integer> pend = new HashMap<>();
        @Override void medidas() { h = op("altura"); ax = az = 9; }
        @Override void construir() {
            ps.clear(); pend.clear(); String[] e = ES[op("bloque")]; disco(0, -1, 0, 8, e[0] + "," + e[0] + "," + e[2]); hueca(-8, 0, -8, 8, 4, 8, "air"); double an = 0; int df = op("dificil");
            for (int y = 0; y < h; y++) { for (int x = -2; x <= 2; x++) for (int z = -2; z <= 2; z++) if (Math.abs(x) + Math.abs(z) <= 3 && (Math.abs(x) == 2 || Math.abs(z) == 2 || Math.abs(x) + Math.abs(z) == 3)) pon(x, y, z, y % 8 == 7 ? e[2] : Math.abs(x) + Math.abs(z) == 3 ? e[1] : e[0]); an += .52 + df * .09 + U.r(-.03, .05); double r = 4.6 + Math.sin(y * .23) * .9; int px = (int) Math.round(Math.cos(an) * r), pz = (int) Math.round(Math.sin(an) * r); ps.add(new int[] { px, y, pz }); pon(px, y, pz, y % 10 == 9 ? "gold_block" : y % 2 == 0 ? e[0] : e[2]); if (y % 10 == 9) { pon(px + (px > 0 ? 1 : -1), y, pz, "gold_block"); pon(px, y, pz + (pz > 0 ? 1 : -1), "gold_block"); } if (df == 0) pon(px + (px > 0 ? 1 : -1), y, pz, e[1]); if (y % 12 == 5) { pon(3, y, 0, e[3]); pon(-3, y, 0, e[3]); } }
            disco(0, h, 0, 6, e[2] + "," + e[0]); disco(0, h, 0, 2, "gold_block"); int[] u = ps.get(h - 1); for (int x = -1; x <= 1; x++) for (int z = -1; z <= 1; z++) if (Math.hypot(u[0] + x, u[2] + z) > 3.4) { pon(u[0] + x, h, u[2] + z, "air"); pon(u[0] + x, h + 1, u[2] + z, "air"); } for (int i = 0; i < 8; i++) { double a = i * Math.PI / 4; pon((int) Math.round(Math.cos(a) * 6), h + 1, (int) Math.round(Math.sin(a) * 6), e[3]); }
        }
        @Override Location inicio() { return control > 0 ? en(control) : loc(6.5, 0, -3.5); }
        Location en(int i) { if (i <= 0) return loc(6.5, 0, -3.5); if (i >= h) return loc(.5, h + 1, .5); int[] q = ps.get(i); return loc(q[0] + .5, q[1] + 1, q[2] + .5); }
        int indice(Player p) { return U.lim((int) Math.floor(p.getLocation().getY() - Y), 0, h + 1); }
        @Override void empezar() { control = 0; rotulo("m", loc(.5, h + 5, .5), m.grad("<bold>" + m.est("cima") + "</bold>"), 5); for (int y = 25; y < h; y += 25) rotulo("h" + y, loc(.5, y + .5, 3.2), "<white><bold>" + y, 3); }
        @Override void tick() { for (Player p : m.jugs()) { int i = indice(p); rec = Math.max(rec, i); if (control > 0 && i < control - 9 && !viajando(p)) { m.lleva(p, en(control)); U.sonP(p, "entity.enderman.teleport", 1, 1.2); } } }
        boolean cima(Player p) { return p.getLocation().getY() >= Y + h + .9 && Math.hypot(p.getLocation().getX() - X - .5, p.getLocation().getZ() - Z - .5) < 6.8; }
        @Override boolean listo() { for (Player p : m.jugs()) if (cima(p)) return true; return false; }
        @Override double progreso() { Player p = m.jug(); return p == null ? 0 : (double) indice(p) / h; }
        @Override String estado() { Player p = m.jug(); return (p == null ? 0 : indice(p)) + "<gray>/" + h; }
        @Override void lineas(List<String> l) { l.add(m.dato("altura", estado())); l.add(m.dato("récord", rec)); if (control > 0) l.add(m.dato("control", control)); }
        @Override Location blanco() { Player p = m.jug(); return p.getLocation().add(U.r(-1.5, 1.5), 0, U.r(-1.5, 1.5)); }
        @Override Location centro() { return m.jug().getLocation(); }
        @Override double radioArena() { return 7; }
        void va(int n, String by, String def, double esc, double dy, java.util.function.BiConsumer<Modelo, Integer> pose) { for (Player p : m.jugs()) { if (n < 0 && m.protegido(p)) continue; int a = viajando(p) ? pend.getOrDefault(p.getUniqueId(), indice(p)) : indice(p), b = U.lim(a + n, 0, h); pend.put(p.getUniqueId(), b); viaja(p, en(b), n > 0 ? 1.5 : 3, def, esc, dy, by, pose, () -> pend.remove(p.getUniqueId())); m.fx.num((n > 0 ? "+" : "") + n, n > 0 ? "#7dff8a" : "#ff6b6b"); U.sonP(p, n > 0 ? "entity.allay.ambient_with_item" : "entity.phantom.swoop", 1, 1); } }
        @Override boolean efecto(String e, int n, String by) {
            switch (e) {
                case "subir": va(n, by, Mo.COHETE, .8, -1.6, (x, u) -> U.par(x.pos, "flame", 6, .1, .03)); return true; case "bajar": va(-n, by, Mo.MURCIELAGO, 1.3, 3, (x, u) -> { double k = Math.sin(u * .75) * 42; x.gira("i", 0, 0, k).gira("d", 0, 0, -k).gira("i2", 0, 0, k * .7).gira("d2", 0, 0, -k * .7).pose(2); }); return true;
                case "control": { int i = indice(m.jug()); control = Math.max(1, Math.min(h - 1, i)); U.sonP(m.jug(), "block.beacon.activate", 1, 1.6); U.par(en(control), "totem_of_undying", 40, .4, .3); return true; } case "cima": va(h, by, Mo.COHETE, .8, -1.6, (x, u) -> U.par(x.pos, "flame", 6, .1, .03)); return true; case "alsuelo": control = 0; va(-h, by, Mo.GARRA, 1, 1.4, null); return true;
                case "mastorre": case "menostorre": { int nh = U.lim(h + (e.equals("mastorre") ? n : -n), 9, 250), a = indice(m.jug()); m.forzados.put("altura", nh); int vh = h; for (int y = vh; y <= vh + 2; y++) for (int x = -8; x <= 8; x++) for (int z = -8; z <= 8; z++) bl(x, y, z).setBlockData(U.AIRE, false); for (int y = nh; y < vh; y++) for (int x = -8; x <= 8; x++) for (int z = -8; z <= 8; z++) bl(x, y, z).setBlockData(U.AIRE, false); int c = control; h = nh; for (int[] q : ps) if (q[1] < 0) break; for (int[] q : new ArrayList<>(ps)) for (int x = -1; x <= 1; x++) for (int z = -1; z <= 1; z++) if (Math.hypot(q[0] + x, q[2] + z) > 3.3) bl(q[0] + x, q[1], q[2] + z).setBlockData(U.AIRE, false); construir(); control = Math.min(c, h - 1); rotulo("m", loc(.5, h + 5, .5), m.grad("<bold>" + m.est("cima") + "</bold>"), 5); for (Player p : m.jugs()) m.lleva(p, en(Math.min(a, h))); U.son(m.jug().getLocation(), "block.piston.extend", 2, .6); return true; }
                default: return false;
            }
        }
        @Override void reiniciar() { super.reiniciar(); control = 0; pend.clear(); if (m.op("altura") != h) { int v = h; h = op("altura"); } }
    }

    // ====================================================================== GUERRA DE PINTURA
    static final class Pintura extends Modo {
        static final String[][] CO = { { "blue_concrete", "red_concrete" }, { "lime_concrete", "purple_concrete" }, { "white_concrete", "black_concrete" }, { "cyan_concrete", "pink_concrete" }, { "gold_block", "obsidian" } };
        int r, azules, total, sup; BlockData A, B;
        @Override void medidas() { r = op("radio"); ax = az = r + 2; ay = -5; A = U.b(CO[op("colores")][0]); B = U.b(CO[op("colores")][1]); }
        @Override void construir() { disco(0, -2, 0, r + 1.5, "dark_oak_planks"); disco(0, -1, 0, r + 1.5, "dark_oak_planks"); total = 0; for (int x = -r; x <= r; x++) for (int z = -r; z <= r; z++) if (en(x, z)) { pon(x, -1, z, B); total++; } for (int i = 0; i < 200; i++) { double a = i * Math.PI / 100; int x = (int) Math.round(Math.cos(a) * (r + 1.6)), z = (int) Math.round(Math.sin(a) * (r + 1.6)); if (en(x, z)) continue; pon(x, 0, z, "dark_oak_fence"); caja(x, 1, z, x, 6, z, "barrier"); } for (int i = 0; i < 12; i++) { double a = i * Math.PI / 6; int x = (int) Math.round(Math.cos(a) * (r + 1.6)), z = (int) Math.round(Math.sin(a) * (r + 1.6)); if (!en(x, z)) { pon(x, 0, z, "dark_oak_log"); pon(x, 1, z, "lantern"); } } }
        boolean en(int x, int z) { return x * x + z * z <= r * r + .5; }
        @Override Location inicio() { return loc(.5, 0, .5); }
        @Override void equipar(Player p) { Granja.nieve(p); U.poc(p, "speed", 99999, 2); U.poc(p, "jump_boost", 99999, 1); }
        int pinta(Location l, double k, boolean azul) { int n = 0, q = (int) Math.ceil(k), cx = l.getBlockX() - X, cz = l.getBlockZ() - Z; for (int x = -q; x <= q; x++) for (int z = -q; z <= q; z++) if (x * x + z * z <= k * k + .6 && en(cx + x, cz + z)) { Block b = bl(cx + x, -1, cz + z); BlockData d = azul ? A : B; if (b.getType() != d.getMaterial()) { b.setBlockData(d, false); n++; if (U.R.nextInt(4) == 0) U.trozos(loc(cx + x + .5, .2, cz + z + .5), d, 4, .3); } } return n; }
        @Override void proyectil(ProjectileHitEvent e) { Projectile a = e.getEntity(); Location l = a.getLocation(); if (a instanceof Snowball && a.getShooter() instanceof Player) { pinta(l, sup > 0 ? 4 : op("brocha"), true); U.son(l, "entity.slime.squish_small", .8, 1.4); } else if (a.getScoreboardTags().contains("azul")) { pinta(l, 1.4, true); a.remove(); } else if (a.getScoreboardTags().contains("rojo")) { pinta(l, a instanceof io.livetok.mc.entity.Fireball ? 2.6 : 1.4, false); a.remove(); } }
        @Override void tick() { if (sup > 0) sup--; if (t % 5 == 0) { azules = 0; for (int x = -r; x <= r; x++) for (int z = -r; z <= r; z++) if (en(x, z) && bl(x, -1, z).getType() == A.getMaterial()) azules++; rotulo("n", loc(.5, 7, .5), m.cuenta >= 0 ? "<#ff5a5a><bold>" + (m.num + 1) : m.grad("<bold>" + azules * 100 / total + "%</bold>"), 6); } if (t % 20 == 0) for (Player p : m.jugs()) Granja.nieve(p); }
        @Override boolean listo() { return t > 20 && azules >= total; }
        @Override double progreso() { return (double) azules / Math.max(1, total); }
        @Override String estado() { return azules * 100 / Math.max(1, total) + "% <gray>" + m.est("pintado"); }
        @Override void lineas(List<String> l) { l.add(m.dato("pintado", azules + "<gray>/" + total)); l.add(m.dato("faltan", total - azules)); }
        @Override Location blanco() { double a = U.r(0, 6.28), q = Math.sqrt(U.R.nextDouble()) * r; return loc(.5 + Math.cos(a) * q, 0, .5 + Math.sin(a) * q); }
        @Override Location centro() { return loc(.5, 0, .5); }
        @Override double radioArena() { return r; }
        @Override int limite() { return Y - 3; }
        @Override int impacto(Location c, double q, String by) { int n = pinta(c, q, false); empujar(c, q + 2.5, .55 + q * .1, by); return n; }
        void lluvia(int n, boolean azul) { for (int i = 0; i < Math.min(n, 200); i++) m.luego(1 + i, () -> { Location l = blanco().add(0, 14, 0); var a = m.marca(w.spawnArrow(l, new Vector(0, -1, 0), 1.6f, 0)); a.addScoreboardTag(azul ? "azul" : "rojo"); a.setPersistent(false); a.setGlowing(true); a.setDamage(0); }); U.son(centro(), "entity.arrow.shoot", 2, .8); }
        void columna(int n, boolean azul, String by) { for (int i = 0; i < Math.min(n, 40); i++) { int q = i; m.luego(1 + i * 8, () -> { Location f = blanco(); String v = azul ? "light_blue_stained_glass" : "orange_stained_glass", s = azul ? "sea_lantern" : "shroomlight"; Modelo x = new Modelo(m, f, 1, "a:" + v + " 0 12 0 4.4 24 4.4;a:" + s + " 0 12 0 1.6 24 1.6;b:" + s + " 0 .1 0 4.8 .2 4.8"); if (q == 0) { x.llama(by); if (x.nombre != null) x.nombre.teleport(f.clone().add(0, 5, 0)); } x.g("a").s = .01f; x.pose(0); m.luego(8, () -> { x.g("a").s = 1; x.pose(3); pinta(f, 2.9, azul); U.son(f, azul ? "entity.generic.splash" : "item.firecharge.use", 1.6, .7); U.par(f, azul ? "splash" : "lava", 40, 1.4, .1); if (!azul) empujar(f, 3.4, .9, by); }); m.luego(20, () -> { x.g("a").s = .01f; x.pose(5); }); m.luego(27, x::quitar); }); } }
        @Override boolean efecto(String e, int n, String by) {
            switch (e) {
                case "flechasrojas": lluvia(n, false); return true; case "flechasazules": lluvia(n, true); return true; case "laserlava": columna(n, false, by); return true; case "laseragua": columna(n, true, by); return true; case "superbrocha": sup = n * 20; return true;
                case "ghasts": for (int i = 0; i < 4; i++) { double a = i * Math.PI / 2 + .4; Location l = loc(Math.cos(a) * (r + 4), 9, Math.sin(a) * (r + 4)); LivingEntity g = mob("ghast", l, by); sinIA(g); l.setDirection(U.dir(l, centro())); g.teleport(l); m.cada(26, n * 26 + 30, u -> { if (!g.isValid()) return false; if (u / 26 >= n) { U.par(l, "poof", 30, 1, .05); g.remove(); return false; } Location d = blanco(); io.livetok.mc.entity.Fireball q = m.marca(w.spawn(l.clone().add(U.dir(l, d).multiply(3)), io.livetok.mc.entity.LargeFireball.class)); q.setYield(0); q.setIsIncendiary(false); q.addScoreboardTag("rojo"); q.setDirection(U.dir(q.getLocation(), d)); q.setShooter(null); U.son(l, "entity.ghast.shoot", 1.4, 1); m.luego(60, () -> { if (q.isValid()) q.remove(); }); return true; }); } return true;
                case "dragonpintor": for (int i = 0; i < Math.min(n, 4); i++) m.luego(1 + i * 60, () -> m.fx.dragonDe(centro(), m.fx.azar(), r, by, (f, u) -> pinta(f, 3, false))); return true;
                case "magma": for (int i = 0; i < Math.min(n, 10); i++) { LivingEntity s = mob("magma_cube", blanco().add(0, 6, 0), by); ((io.livetok.mc.entity.Slime) s).setSize(3); sinIA(s); Modelo x = new Modelo(m, s.getLocation(), .9f, "tnt 0 2.1 0 1 1 1"); m.cada(1, 80, u -> { x.va(s.getLocation()); if (u % 20 == 0 && u > 10) { Location d = blanco(); U.vel(s, U.plano(d.toVector().subtract(s.getLocation().toVector())).multiply(.5).setY(.6)); pinta(s.getLocation(), 1.6, false); } if (u >= 76) { x.quitar(); s.remove(); m.boom(s.getLocation(), 4.2, by, ""); return false; } return true; }); } return true;
                case "todoazul": case "todorojo": { boolean az = e.equals("todoazul"); m.cada(1, r + 2, u -> { for (int x = -r; x <= r; x++) for (int z = -r; z <= r; z++) if (en(x, z) && (int) Math.hypot(x, z) == u) bl(x, -1, z).setBlockData(az ? A : B, false); U.son(centro(), "block.note_block." + (az ? "chime" : "bass"), 1.4, .6 + u * .06); return u <= r; }); return true; }
                default: return false;
            }
        }
        @Override void reiniciar() { super.reiniciar(); sup = 0; azules = 0; for (int x = -r; x <= r; x++) for (int z = -r; z <= r; z++) if (en(x, z)) bl(x, -1, z).setBlockData(B, false); }
    }

    // ====================================================================== REY DE LA COLINA
    static final class Rey extends Modo {
        static final String[][] ES = { { "bamboo_planks", "bamboo_slab", "bamboo_mosaic", "stripped_bamboo_block" }, { "crimson_planks", "crimson_slab", "nether_wart_block", "stripped_crimson_stem" }, { "stone_bricks", "stone_brick_slab", "mossy_stone_bricks", "polished_andesite" }, { "smooth_quartz", "smooth_quartz_slab", "quartz_bricks", "quartz_pillar" } };
        int L, a, bajas, sup;
        @Override void medidas() { L = op("largo") / 2 * 2; a = op("ancho") / 2; ax = a + 4; az = L / 2 + 8; acz = L / 2; }
        double alt(double z) { return z <= 0 ? 0 : z >= L ? L / 2.0 : Math.floor(z) * .5; }
        @Override void construir() {
            String[] e = ES[op("estilo") - 1]; caja(-a - 1, -1, -7, a + 1, -1, 0, e[0] + "," + e[0] + "," + e[2]); for (int z = 1; z <= L; z++) { int y = z / 2 - 1; for (int x = -a; x <= a; x++) { for (int k = Math.max(0, y - 2); k <= y; k++) pon(x, k, z, (x + z) % 5 == 0 ? e[2] : e[0]); if ((z & 1) == 1 && z < L) pon(x, y + 1, z, e[1] + "[type=bottom]"); } }
            for (int z = -7; z <= L + 9; z++) { int y = (int) alt(z); for (int s = -1; s <= 1; s += 2) { caja(s * (a + 1), Math.max(0, y - 3), z, s * (a + 1), y + 1, z, z % 5 == 0 ? e[3] : e[0]); pon(s * (a + 1), y + 2, z, z % 5 == 0 ? "lantern" : "air"); caja(s * (a + 1), y + 2 + (z % 5 == 0 ? 1 : 0), z, s * (a + 1), y + 10, z, "barrier"); } }
            int h = L / 2; caja(-a - 1, h - 1, L + 1, a + 1, h - 1, L + 9, e[2] + "," + e[0]); caja(-2, h - 1, L + 3, 2, h - 1, L + 7, "gold_block"); caja(-a - 1, h, L + 9, a + 1, h + 1, L + 9, e[0]); caja(-a - 1, 0, -8, a + 1, 8, -8, "barrier"); caja(-a - 1, h + 2, L + 9, a + 1, h + 10, L + 9, "barrier"); for (int s = -1; s <= 1; s += 2) { caja(s * a, h, L + 8, s * a, h + 5, L + 8, e[3]); pon(s * a, h + 6, L + 8, "gold_block"); } caja(-1, h, L + 8, 1, h, L + 8, "gold_block"); caja(0, h + 1, L + 8, 0, h + 1, L + 8, "gold_block");
        }
        @Override Location inicio() { return loc(.5, 0, -4); }
        @Override void equipar(Player p) { rellena(p, 0, U.it("diamond_sword", 1, m.grad("<bold>Espada del rey</bold>"), "KNOCKBACK:" + (sup > 0 ? 6 : 2), "SHARPNESS/DAMAGE_ALL:6")); p.getInventory().setHelmet(U.it("golden_helmet", 1)); U.atr(p, "ATTACK_SPEED", 16); }
        @Override void empezar() { bajas = 0; for (int i = 0; i < op("inicio"); i++) zombi(null, 0, U.r(L * .3, L), ""); rotulo("m", loc(.5, L / 2 + 6, L + 5), m.grad("<bold>" + m.est("cima") + "</bold>"), 5); }
        LivingEntity zombi(String mat, int emp, double z, String by) { if (m.ents.size() > 260) return null; LivingEntity e = mob("zombie", loc(U.r(-a, a + 1), alt(z) + .2, z), by); viste(e, mat, emp > 0 ? (mat == null ? "wooden" : mat.equals("iron") ? "iron" : mat.equals("golden") ? "golden" : mat) + "_sword" : null); if (emp > 0) { var q = U.it("stick", 1, null, "KNOCKBACK:" + emp); var es = e.getEquipment().getItemInMainHand(); es.addUnsafeEnchantments(q.getEnchantments()); e.getEquipment().setItemInMainHand(es); } U.atr(e, "FOLLOW_RANGE", 80); U.atr(e, "MOVEMENT_SPEED", .26 + emp * .004); U.atr(e, "MAX_HEALTH", mat == null ? 14 : 20); objetivo(e, m.jug()); return e; }
        boolean cima(Player p) { return p.getLocation().getZ() > Z + L + .6 && p.getLocation().getY() > Y + L / 2 - .6; }
        @Override void tick() { if (sup > 0 && --sup == 0) for (Player p : m.jugs()) equipar(p); if (t % 40 == 0) for (Entity e : new ArrayList<>(m.ents)) if (e instanceof LivingEntity l) objetivo(l, m.jug()); if (t % 10 == 0) rotulo("m", loc(.5, L / 2 + 6, L + 5), m.cuenta >= 0 ? "<#ff5a5a><bold>" + (m.num + 1) : m.grad("<bold>" + m.est("cima") + "</bold>"), 5); }
        @Override void muerto(LivingEntity e, Player k) { bajas++; }
        @Override boolean listo() { for (Player p : m.jugs()) if (cima(p)) return true; return false; }
        @Override double progreso() { Player p = m.jug(); return p == null ? 0 : (p.getLocation().getZ() - Z) / L; }
        @Override String estado() { Player p = m.jug(); return U.lim((int) (p == null ? 0 : p.getLocation().getZ() - Z), 0, L) + "<gray>/" + L + " " + m.est("escalones"); }
        long vivos() { return m.ents.stream().filter(e -> e instanceof LivingEntity && e.isValid()).count(); }
        @Override void lineas(List<String> l) { l.add(m.dato("escalón", estado())); l.add(m.dato("zombis", vivos())); l.add(m.dato("vencidos", bajas)); }
        @Override Location blanco() { Player p = m.jug(); double z = p.getLocation().getZ() - Z + U.r(-1, 5); return loc(U.r(-a, a + 1), alt(z), z); }
        @Override Location centro() { Player p = m.jug(); double z = p.getLocation().getZ() - Z + 3; return loc(.5, alt(z), z); }
        @Override double radioArena() { return 8; }
        void va(int n, String by) { for (Player p : m.jugs()) { if (n < 0 && m.protegido(p)) continue; double z = U.lim(p.getLocation().getZ() - Z + n, -4, L + 5); viaja(p, loc(.5, alt(z) + .1, z), 3, n > 0 ? Mo.COHETE : Mo.GUANTE, n > 0 ? .8 : 1, n > 0 ? -1.6 : 1, by, null, null); m.fx.num((n > 0 ? "+" : "") + n, n > 0 ? "#7dff8a" : "#ff6b6b"); } }
        @Override boolean efecto(String e, int n, String by) {
            int k = Math.min(n, 40); String[] q = { null, null }; int emp = 0;
            switch (e) {
                case "zombi": break; case "zombihierro": q[0] = "iron"; emp = 2; break; case "zombioro": q[0] = "golden"; emp = 3; break; case "zombidiamante": q[0] = "diamond"; emp = 4; break; case "zombinetherite": q[0] = "netherite"; emp = 5; break; case "espadachin": emp = 2; break;
                case "piglin": for (int i = 0; i < k; i++) { LivingEntity x = mob("piglin_brute", loc(U.r(-a, a + 1), L / 2 + .2, L + 2), by); U.atr(x, "FOLLOW_RANGE", 80); objetivo(x, m.jug()); } return true;
                case "barriles": for (int i = 0; i < k; i++) { int v = i; m.luego(1 + i * 14, () -> { double x = U.r(-a + 1, a); Modelo b = new Modelo(m, loc(x, L / 2 + 1, L), 1.2f, Mo.BARRIL); if (v == 0) b.llama(by); double[] z = { L }; m.cada(1, 400, u -> { z[0] -= .42; Location l = loc(x, alt(z[0]) + .8 + Math.abs(Math.sin(u * .3)) * .5, z[0]); b.va(l); if (u % 2 == 0) { b.pitch = -u * 26; b.pose(2); } if (u % 10 == 0) U.son(l, "block.wood.step", 1.6, .6); for (Player p : m.jugs()) if (p.getLocation().distance(l) < 1.7 && !m.protegido(p)) { U.vel(p, new Vector(U.r(-.2, .2), .5, -1.3)); U.son(l, "entity.player.attack.knockback", 1, .8); } if (z[0] < -6) { b.quitar(); return false; } return true; }); }); } return true;
                case "limpiar": m.fx.dragonDe(centro(), new Vector(0, 0, 1), L / 2.0, by, (f, u) -> { }); for (Entity x : new ArrayList<>(m.ents)) if (x instanceof LivingEntity l) m.luego(U.ri(20, 60), () -> { if (x.isValid()) { U.par(x.getLocation(), "flame", 20, .3, .05); l.setHealth(0); } }); return true;
                case "subir": va(n, by); return true; case "bajar": va(-n, by); return true; case "superespada": sup = n * 20; for (Player p : m.jugs()) equipar(p); return true; default: return false;
            }
            int em = emp; for (int i = 0; i < k; i++) m.luego(1 + i * 5, () -> zombi(q[0], em, Math.min(L + 3, m.jug().getLocation().getZ() - Z + U.r(8, 20)), by)); return true;
        }
        @Override int impacto(Location c, double r, String by) { for (Entity x : new ArrayList<>(m.ents)) if (x instanceof LivingEntity l && x.getLocation().distance(c) < r + 1) { l.damage(8); U.vel(x, U.dir(c, x.getLocation()).multiply(.8).setY(.4)); } empujar(c, r + 2.5, .6 + r * .1, by); return 1; }
    }

    // ====================================================================== CARRERA ACUÁTICA
    static final class Acuatica extends Modo {
        static final class Ob { char q; double x, z, f, v; Modelo o; } final List<Ob> obs = new ArrayList<>(); int L, a, nivel, control, rapido, lento, caidas; double fase;
        @Override void medidas() { L = op("largo"); a = op("ancho") / 2; ax = a + 6; az = L / 2 + 8; acz = L / 2; ay = -5; }
        @Override void construir() {
            int A = a + 4; for (int z = -8; z <= L + 9; z++) for (int x = -A - 1; x <= A + 1; x++) { boolean b = Math.abs(x) > A || z < -5 || z > L + 6; if (b) { pon(x, -3, z, (x + z) % 2 == 0 ? "white_concrete" : "light_blue_concrete"); pon(x, -4, z, "white_concrete"); } else { pon(x, -7, z, (x + z) % 4 == 0 ? "light_blue_glazed_terracotta" : "light_blue_concrete"); caja(x, -6, z, x, -4, z, "water"); } if (Math.abs(x) == A + 1) caja(x, -6, z, x, -4, z, "white_concrete"); }
            for (int s = -1; s <= 1; s += 2) for (int z = 4; z < L; z += 14) { caja(s * (A + 2), -4, z, s * (A + 2), 8, z, "light_gray_concrete"); caja(s * (A + 2), 9, z - 1, s * (A + 2), 10, z + 1, "sea_lantern"); }
            salida(); nivel(1, true);
        }
        void salida() { caja(-a, -1, -5, a, -1, 1, "yellow_concrete,yellow_concrete,orange_concrete"); caja(-a, -2, -5, a, -2, 1, "white_concrete"); caja(-a, -1, L, a, -1, L + 5, "lime_concrete,lime_concrete,green_concrete"); caja(-a, -2, L, a, -2, L + 5, "white_concrete"); for (int s = -1; s <= 1; s += 2) caja(s * a, 0, L + 1, s * a, 5, L + 1, "red_concrete"); for (int x = -a; x <= a; x++) for (int y = 5; y <= 6; y++) pon(x, y, L + 1, (x + y) % 2 == 0 ? "black_concrete" : "white_concrete"); }
        /** Monta los obstáculos del nivel: siempre los mismos para el mismo número. */
        void nivel(int n, boolean plan) {
            nivel = n; control = 0; for (Ob o : obs) if (o.o != null) o.o.quitar(); obs.clear(); if (!plan) for (int z = 2; z < L; z++) for (int x = -a - 1; x <= a + 1; x++) for (int y = -2; y <= 5; y++) bl(x, y, z).setBlockData(U.AIRE, false);
            java.util.Random R = new java.util.Random(n * 7919L + 13); String[] c = { "red", "yellow", "light_blue", "pink", "orange", "lime", "purple" }; int z = 2, px = 0;
            while (z < L - 1) { int q = R.nextInt(7), l = Math.min(L - z, 7 + R.nextInt(3)); String k = c[R.nextInt(c.length)] + "_concrete"; if (l < 6) q = 0;
                switch (q) {
                    case 0: for (int i = 0; i < l; i++) pon(px, -1, z + i, k); break; // viga
                    case 1: for (int i = 1; i < l; i += 3) { px = U.lim(px + R.nextInt(5) - 2, -a + 1, a - 1); for (int x = 0; x < 2; x++) for (int j = 0; j < 2; j++) pon(px + x, -1, z + i + j, k); } break; // colchonetas
                    case 2: { int r = Math.min(4, l / 2); disco(px, -1, z + r, r, k); pon(px, 0, z + r, "white_concrete"); Ob o = new Ob(); o.q = 'g'; o.x = px + .5; o.z = z + r + .5; o.v = (2.2 + n * .12) * (R.nextBoolean() ? 1 : -1); obs.add(o); l = 2 * r + 1; break; } // aspa giratoria
                    case 3: for (int i = 0; i < l; i++) { pon(px, -1, z + i, k); pon(px + 1, -1, z + i, k); } for (int i = 1; i < l; i += 4) { Ob o = new Ob(); o.q = 'm'; o.x = px + 1; o.z = z + i + 1; o.f = R.nextDouble() * 6; o.v = .06 + n * .003; obs.add(o); } break; // martillos
                    case 4: for (int i = 1; i < l; i += 4) for (int x = 0; x < 3; x++) for (int j = 0; j < 2; j++) pon(px + x - 1, -1, z + i + j, "slime_block"); break;
                    case 5: for (int i = 0; i < l; i++) for (int x = -1; x <= 1; x++) pon(px + x, -1, z + i, "blue_ice"); for (int i = 2; i < l; i += 3) pon(px + R.nextInt(3) - 1, 0, z + i, k); break;
                    default: for (int i = 0; i < l; i++) for (int x = -1; x <= 1; x++) pon(px + x, -1, z + i, k); for (int i = 1; i < l; i += 3) { Ob o = new Ob(); o.q = 'p'; o.x = px + .5; o.z = z + i + .5; o.f = R.nextDouble() * 6; o.v = R.nextBoolean() ? 1 : -1; obs.add(o); } // guantes
                } z += l; }
            if (!plan) pinta();
        }
        void pinta() { for (Ob o : obs) { if (o.o != null) o.o.quitar(); o.o = new Modelo(m, loc(o.x, 0, o.z), 1, o.q == 'g' ? "a:red_concrete 2.3 .55 0 4 .5 .5;a:white_concrete 3.2 .55 0 .7 .54 .54;a:red_concrete -2.3 .55 0 4 .5 .5;a:white_concrete -3.2 .55 0 .7 .54 .54;yellow_concrete 0 .6 0 .8 1.4 .8" : o.q == 'm' ? "@a 0 7 0;a:light_gray_concrete 0 4.4 0 .25 5 .25;a:red_concrete 0 1.3 0 2.2 1.5 1.5;a:white_concrete 0 1.3 0 1 1.56 1.56" : Mo.GUANTE).fija(); } rotulo("m", loc(.5, 8, L + 2), m.grad("<bold>" + m.est("nivel") + " " + nivel + "</bold>"), 4); }
        @Override Location inicio() { return control > 0 ? loc(cx(control), 0, control + .5) : loc(.5, 0, -2); }
        double cx(int z) { for (int d = 0; d <= a; d++) for (int s = -1; s <= 1; s += 2) if (!aire(bl(d * s, -1, z))) return d * s + .5; return .5; }
        @Override int limite() { return Y - 2; }
        @Override void caer(Player p) { caidas++; U.par(p.getLocation(), "splash", 80, .6, .3); U.sonP(p, "entity.generic.splash", 1, 1); if (op("tiempo") >= 0) super.caer(p); m.titulo(p, "", "<#ff6b6b>" + m.est("al agua"), 0, 16, 6); }
        @Override void equipar(Player p) { U.poc(p, "speed", 99999, 1); p.getInventory().setBoots(U.it("golden_boots", 1)); }
        @Override void empezar() { nivel = 1; caidas = 0; pinta(); }
        @Override void tick() {
            if (rapido > 0) rapido--; if (lento > 0) lento--; double k = rapido > 0 ? 2 : lento > 0 ? .4 : 1; fase += k;
            for (Ob o : obs) { if (o.o == null || !o.o.vivo) continue; Location c = o.o.pos;
                if (o.q == 'g') { double g = fase * o.v; if (t % 2 == 0) o.o.gira("a", 0, g, 0).pose(2); double rad = Math.toRadians(-g); for (Player p : m.jugs()) { Vector v = p.getLocation().toVector().subtract(c.toVector()); if (v.getY() > 1 || v.getY() < -.4 || m.protegido(p)) continue; double al = v.getX() * Math.cos(rad) + v.getZ() * Math.sin(rad), la = -v.getX() * Math.sin(rad) + v.getZ() * Math.cos(rad); if (Math.abs(al) < 4.4 && Math.abs(al) > .3 && Math.abs(la) < .75) { double s = -Math.signum(o.v) * Math.signum(al); U.vel(p, new Vector(-Math.sin(rad) * s, .5, Math.cos(rad) * s).multiply(.95)); U.son(c, "entity.slime.attack", 1, 1.2); } } }
                else if (o.q == 'm') { double g = Math.sin(fase * o.v + o.f) * 58; if (t % 2 == 0) o.o.gira("a", 0, 0, g).pose(2); double hx = c.getX() + Math.sin(Math.toRadians(g)) * 5.7, hy = c.getY() + 7 - Math.cos(Math.toRadians(g)) * 5.7; for (Player p : m.jugs()) { Location l = p.getLocation().add(0, .9, 0); if (Math.abs(l.getX() - hx) < 1.5 && Math.abs(l.getY() - hy) < 1.6 && Math.abs(l.getZ() - c.getZ()) < 1.1 && !m.protegido(p)) { U.vel(p, new Vector(Math.signum(Math.cos(fase * o.v + o.f)) * 1.1, .45, 0)); U.son(l, "entity.player.attack.knockback", 1, .7); } } }
                else { double s = Math.sin(fase * .09 + o.f), sale = Math.max(0, s) * (a + 2); Location l = loc(o.x + o.v * (a + 2.6 - sale), 1, o.z); o.o.va(l); if (t % 10 == 0) { o.o.hacia(new Vector(-o.v, 0, 0)); o.o.pose(2); } for (Player p : m.jugs()) { Location q = p.getLocation().add(0, .9, 0); if (Math.abs(q.getZ() - l.getZ()) < 1.2 && Math.abs(q.getX() - l.getX() + o.v * .6) < 1.5 && Math.abs(q.getY() - l.getY()) < 1.5 && !m.protegido(p)) { U.vel(p, new Vector(-o.v * 1.2, .4, 0)); U.son(q, "entity.player.attack.strong", 1, .7); } } } }
            for (Player p : m.jugs()) { double z = p.getLocation().getZ() - Z; if (nivel < op("niveles") && z > L + 1.5 && p.getLocation().getY() > Y - 1) { U.sonP(p, "entity.player.levelup", 1, 1.3); m.fx.celebra(p.getLocation(), 2); siguiente(nivel + 1); } }
        }
        void siguiente(int n) { nivel(U.lim(n, 1, op("niveles")), false); control = 0; for (Player p : m.jugs()) { m.lleva(p, inicio()); m.titulo(p, m.grad("<bold>" + m.est("nivel") + " " + nivel + "</bold>"), "", 2, 24, 8); } }
        @Override boolean listo() { if (nivel < op("niveles")) return false; for (Player p : m.jugs()) if (p.getLocation().getZ() - Z > L + 1.5 && p.getLocation().getY() > Y - 1) return true; return false; }
        @Override double progreso() { Player p = m.jug(); return p == null ? 0 : (nivel - 1 + U.lim((p.getLocation().getZ() - Z) / L, 0, 1)) / op("niveles"); }
        @Override String estado() { return "<gray>" + m.est("nivel") + " <white>" + nivel + "<gray>/" + op("niveles"); }
        @Override void lineas(List<String> l) { l.add(m.dato("nivel", nivel + "<gray>/" + op("niveles"))); l.add(m.dato("chapuzones", caidas)); }
        @Override Location blanco() { Player p = m.jug(); return p.getLocation().add(U.r(-2, 2), 0, U.r(-1, 3)); }
        @Override Location centro() { Location l = m.jug().getLocation(); l.setY(Y); return l; }
        @Override double radioArena() { return 8; }
        @Override boolean efecto(String e, int n, String by) {
            switch (e) {
                case "saltarnivel": if (nivel + n > op("niveles")) { nivel(op("niveles"), false); for (Player p : m.jugs()) viaja(p, loc(.5, 0, L + 3), 5, Mo.COHETE, .8, -1.6, by, null, null); } else siguiente(nivel + n); return true; case "perdernivel": siguiente(nivel - n); return true; case "repetir": control = 0; for (Player p : m.jugs()) caer(p); return true;
                case "control": { int z = (int) (m.jug().getLocation().getZ() - Z); if (z > 1 && z < L) { control = z; for (int i = 0; i < 6 && aire(bl((int) (cx(control) - .5), -1, control)); i++) control--; U.sonP(m.jug(), "block.beacon.activate", 1, 1.6); U.par(inicio(), "totem_of_undying", 40, .4, .3); } return true; }
                case "acelerar": rapido = n * 20; lento = 0; return true; case "frenar": lento = n * 20; rapido = 0; return true;
                case "lava": { int A = a + 4; List<Block> q = new ArrayList<>(); for (int z = -5; z <= L + 6; z++) for (int x = -A; x <= A; x++) { Block b = bl(x, -4, z); if (b.getType() == Material.WATER) { q.add(b); b.setBlockData(U.b("lava"), false); } } U.son(centro(), "block.lava.extinguish", 2, .5); m.luego(n * 20, () -> { for (Block b : q) b.setBlockData(U.b("water"), false); }); for (int i = 0; i < 2; i++) { LivingEntity g = mob("ghast", loc(U.uno(-1, 1) * (A + 6), 7, U.r(5, L)), by); objetivo(g, m.jug()); m.luego(n * 20, g::remove); } return true; }
                default: return false;
            }
        }
        @Override void reiniciar() { super.reiniciar(); obs.clear(); rapido = lento = 0; for (int z = -5; z <= L + 6; z++) for (int x = -a - 4; x <= a + 4; x++) bl(x, -4, z).setBlockData(U.b("water"), false); nivel(1, false); }
    }

    // ====================================================================== ROMPE CUADROS
    static final class Cuadros extends Modo {
        static final String[] ART = { "MATCH", "BUST", "STAGE", "VOID", "SKULL_AND_ROSES", "WITHER", "KEBAB", "AZTEC", "ALBAN", "AZTEC2", "BOMB", "PLANT", "WASTELAND", "POOL", "COURBET", "SEA", "SUNSET", "CREEBET" };
        final Map<Integer, Painting> cu = new HashMap<>(); final List<int[]> ce = new ArrayList<>(); int A, H = 9, pend, rotos, mazo, duroV, duroM; Modelo duro; long ultimo;
        @Override void medidas() { A = op("ancho") / 2; ax = az = A + 1; }
        @Override void construir() {
            for (int x = -A - 1; x <= A + 1; x++) for (int z = -A - 1; z <= A + 1; z++) { pon(x, -1, z, Math.abs(x) <= 1 || Math.abs(z) <= 1 ? "red_wool" : (x + z) % 2 == 0 ? "polished_diorite" : "smooth_quartz"); pon(x, H, z, (x % 5 == 0 && z % 5 == 0) ? "sea_lantern" : "stripped_dark_oak_wood"); } hueca(-A - 1, 0, -A - 1, A + 1, H - 1, A + 1, "quartz_bricks"); hueca(-A - 1, 0, -A - 1, A + 1, 0, A + 1, "dark_oak_planks"); hueca(-A - 1, H - 1, -A - 1, A + 1, H - 1, A + 1, "dark_oak_planks");
            for (int[] e : new int[][] { { 1, 1 }, { 1, -1 }, { -1, 1 }, { -1, -1 } }) { caja(e[0] * A, 0, e[1] * A, e[0] * A, H - 1, e[1] * A, "quartz_pillar"); int x = e[0] * (A / 2), z = e[1] * (A / 2); pon(x, 0, z, "chiseled_quartz_block"); pon(x, 1, z, U.uno("gold_block", "lapis_block", "emerald_block", "amethyst_block")); pon(x, 2, z, "lantern"); }
            ce.clear(); for (int s = 0; s < 4; s++) for (int y = 1; y <= 6; y += 2) for (int q = -A + 2; q <= A - 3; q += 2) ce.add(new int[] { s, y, q });
        }
        @Override Location inicio() { return loc(.5, 0, .5); }
        @Override void equipar(Player p) { rellena(p, 0, U.it("wooden_axe", 1, m.grad("<bold>Rompecuadros</bold>"))); U.poc(p, "speed", 99999, 2); U.poc(p, "jump_boost", 99999, 1); U.atr(p, "ATTACK_SPEED", 40); }
        @Override void empezar() { rotos = 0; pend = op("cuadros"); mazo = 0; duroV = 0; }
        boolean cuelga(int i) { int[] c = ce.get(i); BlockFace f; Location l; switch (c[0]) { case 0: f = BlockFace.SOUTH; l = loc(c[2], c[1], -A); break; case 1: f = BlockFace.NORTH; l = loc(-c[2] - 1, c[1], A); break; case 2: f = BlockFace.EAST; l = loc(-A, c[1], -c[2] - 1); break; default: f = BlockFace.WEST; l = loc(A, c[1], c[2]); } for (int k = 0; k < 2; k++) try { String a = k == 0 ? ART[U.R.nextInt(ART.length)] : ART[6 + U.R.nextInt(7)]; Painting p = w.spawn(l, Painting.class, q -> { q.setFacingDirection(f, true); Object o = Compat.staticField(Art.class, a); if (o instanceof Art x) q.setArt(x, true); q.setPersistent(false); }); if (p != null && p.isValid()) { m.marca(p); cu.put(i, p); return true; } } catch (Throwable e) { /* prueba uno pequeño */ } return false; }
        @Override void tick() {
            if (mazo > 0) mazo--; cu.values().removeIf(p -> !p.isValid()); if (pend > 0) for (int k = 0; k < (t < 60 ? 8 : 2); k++) { if (cu.size() >= ce.size()) break; for (int i = 0; i < 24; i++) { int q = U.R.nextInt(ce.size()); if (!cu.containsKey(q)) { if (cuelga(q)) { pend--; if (t > 60) { Location l = cu.get(q).getLocation(); U.son(l, "entity.painting.place", 1, 1); U.par(l, "poof", 5, .3, .02); } } break; } } if (pend <= 0) break; }
            if (t % 5 == 0) rotulo("n", loc(.5, 5.5, .5), m.cuenta >= 0 ? "<#ff5a5a><bold>" + (m.num + 1) : m.grad("<bold>" + quedan() + "</bold>"), 5);
        }
        int quedan() { return cu.size() + Math.max(0, pend) + (duroV > 0 ? 1 : 0); }
        void rompeCuadro(Entity e, Player p) { if (m.tick - ultimo < 1) return; ultimo = m.tick; rompe1(e, p); if (mazo > 0) for (Painting q : new ArrayList<>(cu.values())) if (q.getLocation().distance(e.getLocation()) < 3.6) rompe1(q, null); }
        void rompe1(Entity e, Player p) { Integer k = null; for (var x : cu.entrySet()) if (x.getValue().equals(e)) k = x.getKey(); if (k == null) return; cu.remove(k); rotos++; Location l = e.getLocation(); U.trozos(l, U.b(U.uno("oak_planks", "red_wool", "yellow_wool", "light_blue_wool")), 16, .3); U.son(l, "entity.painting.break", 1.2, 1); if (p != null) U.sonP(p, "block.note_block.xylophone", .7, .6 + (rotos % 20) * .07); e.remove(); }
        @Override void clic(PlayerInteractEvent e) {
            if (!e.getAction().name().startsWith("LEFT")) return; Player p = e.getPlayer(); Location o = p.getEyeLocation(); Vector d = o.getDirection();
            if (duroV > 0 && duro != null) { Vector v = duro.pos.toVector().subtract(o.toVector()); double k = v.dot(d); if (k > 0 && k < 9 && v.subtract(d.clone().multiply(k)).length() < 2.2) { duroV -= mazo > 0 ? 5 : 1; U.sonP(p, "block.wood.hit", 1, 1.2); U.trozos(duro.pos.clone().subtract(d), U.b("dark_oak_planks"), 6, .5); duro.roll = (float) U.r(-7, 7); duro.pose(2); if (duroV <= 0) { U.son(duro.pos, "entity.zombie.break_wooden_door", 1, .8); U.par(duro.pos, "explosion", 5, 1, 0); for (int i = 0; i < 20; i++) m.escombro(duro.pos, U.b("dark_oak_planks"), duro.pos.clone().add(U.r(-1, 1), -1, U.r(-1, 1))); duro.quitar(); duro = null; rotulo("d", loc(0, -40, 0), "", 1); } else rotulo("d", duro.pos.clone().add(0, 2.4, 0), "<#ffd84d><bold>" + duroV + "</bold>", 2.4); return; } }
            var r = w.rayTraceEntities(o, d, 7.5, .25, x -> x instanceof Painting); if (r != null && r.getHitEntity() != null) rompeCuadro(r.getHitEntity(), p);
        }
        @Override boolean listo() { return t > 60 && quedan() == 0; }
        @Override double progreso() { return (double) rotos / Math.max(1, rotos + quedan()); }
        @Override String estado() { return quedan() + " <gray>" + m.est("cuadros"); }
        @Override void lineas(List<String> l) { l.add(m.dato("quedan", quedan())); l.add(m.dato("rotos", rotos)); }
        @Override Location blanco() { return loc(U.r(-A + 1, A), 0, U.r(-A + 1, A)); }
        @Override Location centro() { return loc(.5, 0, .5); }
        @Override double radioArena() { return A; }
        @Override int impacto(Location c, double r, String by) { empujar(c, r + 2.5, .55 + r * .1, by); return 0; }
        void quita(int n, LivingEntity e, int cada) { m.cada(cada, n * cada + 40, u -> { if (cu.isEmpty() || u / cada >= n) { if (e != null) { U.par(e.getLocation(), "poof", 14, .3, .03); e.remove(); } return false; } List<Painting> l = new ArrayList<>(cu.values()); Painting q = l.get(U.R.nextInt(l.size())); Location a = q.getLocation(); if (e != null) { Location z = a.clone().add(U.plano(centro().toVector().subtract(a.toVector())).multiply(1)); z.setDirection(a.toVector().subtract(z.toVector())); e.teleport(z.subtract(0, .6, 0)); } rompe1(q, null); return true; }); }
        @Override boolean efecto(String e, int n, String by) {
            switch (e) {
                case "colgar": pend += Math.min(n, 5000); return true; case "quitar": { int q = Math.min(pend, n / 2); pend -= q; quita(n - q, null, n > 40 ? 1 : 2); return true; } case "mazo": mazo = n * 20; return true;
                case "gallina": { LivingEntity g = mob("chicken", loc(0, 1, 0), by); sinIA(g); U.atr(g, "SCALE", 2.4); quita(n, g, 8); return true; } case "endermanrompe": { LivingEntity g = mob("enderman", loc(0, 0, 0), by); sinIA(g); quita(n, g, 7); return true; }
                case "aldeano": { LivingEntity g = mob("villager", loc(0, 0, 0), by); sinIA(g); m.cada(9, n * 9 + 9, u -> { if (u / 9 >= n) { g.remove(); return false; } for (int i = 0; i < 30; i++) { int q = U.R.nextInt(ce.size()); if (!cu.containsKey(q)) { if (cuelga(q)) { Location a = cu.get(q).getLocation(), z = a.clone().add(U.plano(centro().toVector().subtract(a.toVector()))); z.setY(Y); g.teleport(z); U.son(a, "entity.villager.work_cartographer", 1, 1); } break; } } return true; }); return true; }
                case "duro": { if (duro != null) duro.quitar(); duroV = duroM = Math.max(0, duroV) + n; duro = new Modelo(m, loc(.5, 2.6, -A * .45), 1, "dark_oak_planks 0 0 0 3.6 3.6 .3;gold_block 0 1.7 .1 3.8 .3 .35;gold_block 0 -1.7 .1 3.8 .3 .35;gold_block 1.7 0 .1 .3 3.8 .35;gold_block -1.7 0 .1 .3 3.8 .35;light_blue_concrete 0 .5 .17 3 2 .1;lime_concrete 0 -.9 .18 3 1 .1;yellow_concrete .9 .9 .22 .6 .6 .06;red_concrete -.6 -.3 .23 .9 .7 .06;brown_concrete -.6 .25 .23 1.2 .4 .06").llama(by); rotulo("d", duro.pos.clone().add(0, 2.4, 0), "<#ffd84d><bold>" + duroV + "</bold>", 2.4); U.son(duro.pos, "block.anvil.land", 1, .7); return true; }
                case "caballo": { LivingEntity h = mob("horse", loc(U.r(-A, A), 0, U.r(-A, A)), by); sinIA(h); int[] k = { 0 }; m.cada(1, 500, u -> { Player p = m.jug(); if (p == null || k[0] >= n) { h.remove(); return false; } paso(h, p.getLocation(), .34); if (u % 6 == 0) U.son(h.getLocation(), "entity.horse.gallop", 1, 1); if (h.getLocation().distance(p.getLocation()) < 1.8) { if (!m.protegido(p)) U.vel(p, h.getLocation().getDirection().multiply(1.4).setY(.45)); U.son(p.getLocation(), "entity.horse.angry", 1, 1); k[0]++; h.teleport(blanco()); } return true; }); return true; }
                case "lugar": for (int i = 0; i < Math.min(n, 10); i++) m.luego(1 + i * 16, () -> { for (Player p : m.jugs()) if (!m.protegido(p)) { m.lleva(p, blanco()); U.sonP(p, "item.chorus_fruit.teleport", 1, 1); U.par(p.getLocation().add(0, 1, 0), "portal", 40, .4, .5); } }); return true; default: return false;
            }
        }
        @Override void reiniciar() { super.reiniciar(); cu.clear(); duro = null; duroV = 0; }
    }
}
