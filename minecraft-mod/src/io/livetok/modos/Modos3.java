package io.livetok.modos;

import io.livetok.mod.*;
import java.util.ArrayList;
import java.util.Collections;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;

import io.livetok.mc.Location;
import io.livetok.mc.Material;
import io.livetok.mc.block.Block;
import io.livetok.mc.block.data.BlockData;
import io.livetok.mc.entity.Entity;
import io.livetok.mc.entity.FallingBlock;
import io.livetok.mc.entity.LivingEntity;
import io.livetok.mc.entity.Player;
import io.livetok.mc.event.entity.EntityDamageByEntityEvent;
import io.livetok.mc.event.entity.EntityDamageEvent;
import io.livetok.mc.event.player.PlayerInteractEvent;
import io.livetok.mc.inventory.ItemStack;
import io.livetok.mc.util.Vector;

/** Tercer grupo: un bloque, caída libre, colores, plataformas, diamantes, parkour extremo, estatua y arena helada. */
final class Modos3 {
    private Modos3() {}

    // ====================================================================== UN BLOQUE
    static final class OneBlock extends Modo {
        static final String[] FA = { "oak_log,oak_log,oak_planks,white_wool,dirt,grass_block,cobblestone,white_wool,sand,oak_log", "stone,cobblestone,coal_ore,iron_ore,oak_log,white_wool,gravel,clay,andesite,copper_ore", "deepslate,iron_ore,gold_ore,redstone_ore,lapis_ore,oak_log,white_wool,obsidian,amethyst_block", "diamond_ore,gold_block,emerald_ore,iron_block,white_wool,oak_log,netherrack,glowstone,quartz_block" };
        int rotos, plat; boolean duerme; final List<int[]> esp = new ArrayList<>();
        @Override void medidas() { ax = az = 6; }
        @Override void construir() { pon(0, 0, 0, "grass_block"); paisaje = obra; }
        @Override Location inicio() { return loc(.5, 1, .5); }
        @Override int limite() { return Y - 25; }
        @Override void equipar(Player p) { rellena(p, 0, U.it("stone_pickaxe", 1, "<white>Pico", "EFFICIENCY/DIG_SPEED:2")); rellena(p, 1, U.it("stone_axe", 1, "<white>Hacha", "EFFICIENCY/DIG_SPEED:2")); rellena(p, 2, U.it("bread", 8)); }
        @Override void empezar() { rotos = 0; plat = 0; duerme = false; x1 = X - 60; x2 = X + 60; z1 = Z - 60; z2 = Z + 60; y1 = Y - 20; y2 = Y + 40; }
        boolean centro(Block b) { return b.getX() == X && b.getY() == Y && b.getZ() == Z; }
        @Override boolean rompible(Block b) { return dentro(b) && !centro(b); }
        @Override boolean rompe(Player p, Block b) { return dentro(b); }
        @Override boolean pone(Player p, Block b) { return dentro(b); }
        @Override boolean aterriza(FallingBlock f, Block b) { return dentro(b); }
        @Override void roto(Player p, Block b) {
            if (op("suelto") > 0) for (ItemStack i : b.getDrops(p.getInventory().getItemInMainHand())) da(p, i);
            if (!centro(b)) return; rotos++; Location c = loc(.5, .5, .5); U.sonP(p, "entity.experience_orb.pickup", .5, .8 + (rotos % 10) * .08);
            m.luego(1, () -> { String[] q = FA[Math.min(FA.length - 1, rotos / 40)].split(","); bl(0, 0, 0).setBlockData(U.b(q[U.R.nextInt(q.length)]), false); U.par(c, "cloud", 6, .4, .02); for (Player j : m.jugs()) if (Math.abs(j.getLocation().getX() - c.getX()) < .8 && Math.abs(j.getLocation().getZ() - c.getZ()) < .8 && j.getLocation().getY() < Y + 1 && j.getLocation().getY() > Y - 1) { Location l = j.getLocation(); l.setY(Y + 1); m.lleva(j, l); } if (rotos % 25 == 0) cofre(1); if (rotos % 14 == 0) bicho(U.uno("sheep", "sheep", "cow", "pig", "chicken"), "", 1); });
        }
        void da(Player p, ItemStack i) { for (ItemStack q : p.getInventory().addItem(i).values()) p.getWorld().dropItem(p.getLocation(), q); }
        @Override void muerto(LivingEntity e, Player k) { if (k == null) return; switch (e.getType().name()) { case "SHEEP": da(k, U.it("white_wool", 1)); da(k, U.it("cooked_mutton", 2)); break; case "COW": da(k, U.it("cooked_beef", 2)); da(k, U.it("leather", 1)); break; case "PIG": da(k, U.it("cooked_porkchop", 2)); break; case "CHICKEN": da(k, U.it("cooked_chicken", 1)); da(k, U.it("feather", 1)); break; case "SKELETON": da(k, U.it("arrow", 6)); da(k, U.it("bone", 2)); break; case "CREEPER": da(k, U.it("gunpowder", 2)); break; default: da(k, U.it("iron_ingot", 1)); } }
        @Override void clic(PlayerInteractEvent e) { if (e.getAction().name().equals("RIGHT_CLICK_BLOCK") && es(e.getClickedBlock(), "_BED") && !e.getPlayer().isSneaking()) { e.setCancelled(true); duerme(); } }
        void duerme() { if (duerme) return; duerme = true; for (Player p : m.jugs()) { U.poc(p, "blindness", 3, 1); m.titulo(p, m.grad("<bold>z Z z</bold>"), "", 5, 30, 10); U.sonP(p, "block.note_block.harp", 1, .6); } }
        @Override boolean listo() { return duerme; }
        @Override double progreso() { Player p = m.jug(); if (p == null) return 0; int l = 0, t = 0; for (ItemStack i : p.getInventory().getContents()) if (i != null) { String n = i.getType().name(); if (n.endsWith("_BED")) return 1; if (n.endsWith("_WOOL")) l = Math.max(l, i.getAmount()); if (n.endsWith("_PLANKS")) t += i.getAmount(); if (n.endsWith("_LOG")) t += 4 * i.getAmount(); } return (Math.min(3, l) + Math.min(3, t)) / 6.5; }
        @Override String estado() { return rotos + " <gray>" + m.est("bloques picados"); }
        @Override void lineas(List<String> l) { l.add(m.dato("picados", rotos)); l.add(m.dato("fase", Math.min(4, rotos / 40 + 1) + "<gray>/4")); l.add("<gray>" + m.est("3 lanas + 3 tablas = cama")); }
        @Override boolean danio(Player p, EntityDamageEvent e) { return !e.getCause().name().matches("SUFFOCATION"); }
        @Override void caer(Player p) { if (op("perder") > 0) { m.perder(); return; } m.derrotas++; super.caer(p); p.setHealth(20); m.titulo(p, "<#ff6b6b><bold>" + m.txt("pierde") + "</bold>", "", 0, 25, 8); }
        @Override void morir(Player p) { caer(p); }
        @Override Location blanco() { Player p = m.jug(); return p.getLocation().add(U.r(-1.5, 1.5), 0, U.r(-1.5, 1.5)); }
        @Override double radioArena() { return 7; }
        ItemStack premio(int nivel) { return nivel > 1 ? U.uno(U.it("diamond", 3), U.it("golden_apple", 2), U.it("iron_ingot", 12), U.it("diamond_pickaxe", 1), U.it("totem_of_undying", 1), U.it("ender_pearl", 4)) : U.uno(U.it("white_wool", 1), U.it("oak_planks", 12), U.it("bread", 6), U.it("iron_ingot", 5), U.it("cobblestone", 32), U.it("torch", 16), U.it("oak_sapling", 2), U.it("apple", 5), U.it("water_bucket", 1), U.it("stone_sword", 1), U.it("shield", 1)); }
        void cofre(int nivel) { Player p = m.jug(); for (int[] o : new int[][] { { 1, 0 }, { -1, 0 }, { 0, 1 }, { 0, -1 }, { 1, 1 }, { -1, -1 } }) { Block b = bl(o[0], 1, o[1]); if (aire(b) && !p.getLocation().getBlock().equals(b)) { if (aire(bl(o[0], 0, o[1]))) bl(o[0], 0, o[1]).setBlockData(U.b("oak_planks"), false); b.setBlockData(U.b("chest"), false); if (b.getState() instanceof io.livetok.mc.block.Chest c) for (int i = 0; i < 6 + nivel * 2; i++) c.getInventory().setItem(U.R.nextInt(27), premio(nivel)); U.son(b.getLocation(), "block.chest.open", 1, 1); U.par(b.getLocation().add(.5, 1, .5), "happy_villager", 16, .5, .1); return; } } for (int i = 0; i < 5; i++) da(p, premio(nivel)); }
        void bicho(String q, String by, int n) { for (int i = 0; i < Math.min(n, 20); i++) { LivingEntity e = mob(q, loc(.5 + U.r(-.8, .8), 1.4, .5 + U.r(-.8, .8)), by); objetivo(e, m.jug()); } }
        int isla(int d, String suelo, String alto, String by) { double a = U.r(0, 6.28); int cx = (int) Math.round(Math.cos(a) * d), cz = (int) Math.round(Math.sin(a) * d); for (int x = -4; x <= 4; x++) for (int z = -4; z <= 4; z++) { double q = Math.hypot(x, z) + U.r(-.4, .4); if (q > 4) continue; pon(cx + x, 0, cz + z, suelo); for (int y = 1; y <= 4 - q; y++) pon(cx + x, -y, cz + z, y < 2 ? alto : "stone"); } esp.add(new int[] { cx, cz }); U.par(loc(cx, 2, cz), "explosion_emitter", 1, 0, 0); U.son(loc(0, 1, 0), "block.beacon.activate", 1.4, 1); m.fx.num(by.isEmpty() ? "ISLA" : "ISLA", "#7dff8a"); return esp.size() - 1; }
        @Override boolean efecto(String e, int n, String by) {
            Player p = m.jug();
            switch (e) {
                case "cofre": for (int i = 0; i < Math.min(n, 6); i++) cofre(n > 2 ? 2 : 1); return true; case "bloques": da(p, U.it(U.uno("oak_planks", "cobblestone", "dirt", "white_wool", "glass", "bricks"), Math.min(n, 640))); return true;
                case "plataforma": { int k = 0; for (int r = 1; r < 14 && k < n; r++) for (int x = -r; x <= r && k < n; x++) for (int z = -r; z <= r && k < n; z++) if (Math.max(Math.abs(x), Math.abs(z)) == r && aire(bl(x, 0, z))) { Block b = bl(x, 0, z); int q = k++; m.luego(1 + q, () -> { b.setBlockData(U.b("spruce_planks"), false); U.son(b.getLocation(), "block.wood.place", 1, .8 + q * .02); U.par(b.getLocation().add(.5, 1, .5), "cloud", 3, .2, .01); }); } return true; }
                case "isla": { int[] c = esp.get(isla(9, "grass_block", "dirt", by)); for (int y = 1; y <= 4; y++) pon(c[0], y, c[1], "oak_log"); for (int x = -2; x <= 2; x++) for (int z = -2; z <= 2; z++) for (int y = 3; y <= 5; y++) if (Math.abs(x) + Math.abs(z) + (y - 3) <= 3 && !(x == 0 && z == 0 && y < 5)) pon(c[0] + x, y, c[1] + z, "oak_leaves[persistent=true]"); botin(c[0] + 2, c[1], 1); return true; }
                case "islaarana": { int[] c = esp.get(isla(9, "mossy_cobblestone", "cobblestone", by)); botin(c[0], c[1], 1); for (int i = 0; i < 4; i++) { LivingEntity s = mob(i < 3 ? "spider" : "cave_spider", loc(c[0] + U.r(-2, 2), 1.2, c[1] + U.r(-2, 2)), i == 0 ? by : ""); objetivo(s, p); } for (int i = 0; i < 5; i++) pon(c[0] + U.ri(-3, 3), 1, c[1] + U.ri(-3, 3), "cobweb"); return true; }
                case "estructura": { int[] c = esp.get(isla(13, "deepslate_tiles", "deepslate", by)); for (int s = -1; s <= 1; s += 2) for (int q = -1; q <= 1; q += 2) { caja(c[0] + s * 3, 1, c[1] + q * 2, c[0] + s * 3, 4, c[1] + q * 2, "polished_deepslate"); pon(c[0] + s * 3, 5, c[1] + q * 2, "soul_lantern"); } botin(c[0], c[1], 2); botin(c[0] + 1, c[1], 2); for (int i = 0; i < 4; i++) viste(mob(i < 2 ? "zombie" : "skeleton", loc(c[0] + U.r(-2, 2), 1.2, c[1] + U.r(-2, 2)), i == 0 ? by : ""), "iron", i < 2 ? "iron_sword" : "bow"); return true; }
                case "rodeartnt": for (int i = 0; i < 8; i++) { double a = i * Math.PI / 4; m.tnt(p.getLocation().add(Math.cos(a) * 2.4, .4, Math.sin(a) * 2.4), i == 0 ? by : "", 70, 2.8, ""); } return true;
                case "alcentro": for (Player j : m.jugs()) m.lleva(j, inicio()); return true; case "reinicio": m.reinicia(); return true; case "zombi": bicho("zombie", by, n); return true; case "esqueleto": bicho("skeleton", by, n); return true; case "aldeano": bicho("villager", by, n); return true; case "golem": bicho("iron_golem", by, n); return true;
                default: return false;
            }
        }
        void botin(int x, int z, int nivel) { Block b = bl(x, 1, z); b.setBlockData(U.b("chest"), false); if (b.getState() instanceof io.livetok.mc.block.Chest c) for (int i = 0; i < 9; i++) c.getInventory().setItem(U.R.nextInt(27), premio(nivel)); }
        @Override void reiniciar() { super.reiniciar(); esp.clear(); limpia(); bl(0, 0, 0).setBlockData(U.b("grass_block"), false); }
        void limpia() { for (int x = -60; x <= 60; x++) for (int z = -60; z <= 60; z++) for (int y = Math.min(40, w.getHighestBlockYAt(X + x, Z + z, io.livetok.mc.HeightMap.WORLD_SURFACE) - Y); y >= -20; y--) { Block b = bl(x, y, z); BlockData d = paisaje == null || !paisaje.containsKey(Y + y) ? null : paisaje.get(Y + y).get(((long) (X + x) << 32) | ((Z + z) & 0xffffffffL)); if (d != null) { if (!b.getBlockData().equals(d)) b.setBlockData(d, false); } else if (!aire(b)) b.setBlockData(U.AIRE, false); } }
        /** Paisaje original, para dejarlo igual en cada ronda aunque se haya picado o construido encima. */
        java.util.TreeMap<Integer, java.util.Map<Long, BlockData>> paisaje;
        @Override void terminar() { limpia(); x1 = x2 = X; z1 = z2 = Z; y1 = y2 = Y; }
    }

    // ====================================================================== CAÍDA LIBRE
    static final class Caida extends Modo {
        static final String[][] TE = { { "sandstone,cut_sandstone,smooth_sandstone", "chiseled_sandstone", "orange_terracotta", "shroomlight" }, { "stone_bricks,mossy_stone_bricks,cracked_stone_bricks", "polished_andesite", "oak_log", "lantern" }, { "nether_bricks,red_nether_bricks", "blackstone", "crimson_planks", "glowstone" }, { "prismarine,prismarine_bricks,dark_prismarine", "sea_lantern", "light_blue_concrete", "sea_lantern" }, { "purpur_block,purpur_pillar", "end_stone_bricks", "magenta_concrete", "end_rod" }, { "packed_ice,blue_ice,snow_block", "white_concrete", "light_blue_concrete", "sea_lantern" }, { "black_concrete,gray_concrete", "cyan_concrete", "magenta_concrete", "sea_lantern" } };
        int r, H, nivel, golpes, extraOb; final List<int[]> hue = new ArrayList<>(); int pista, lentoT, rapT;
        @Override void medidas() { r = op("radio"); H = op("fondo"); Y = -44; ax = az = r + 2; }
        @Override void construir() { hueca(-r - 1, -3, -r - 1, r + 1, H + 6, r + 1, "stone_bricks"); caja(-r - 1, -3, -r - 1, r + 1, -3, r + 1, "stone_bricks"); caja(-r - 1, H + 7, -r - 1, r + 1, H + 7, r + 1, "sea_lantern,stone_bricks,stone_bricks"); nivel = 1; monta(1, true); }
        void monta(int n, boolean plan) {
            nivel = n; hue.clear(); java.util.Random R = new java.util.Random(n * 104729L + 5); String[] q = TE[(n - 1) % TE.length]; if (!plan) for (int y = -2; y <= H + 4; y++) for (int x = -r; x <= r; x++) for (int z = -r; z <= r; z++) { Block b = bl(x, y, z); if (!aire(b)) b.setBlockData(U.AIRE, false); }
            for (int y = -2; y <= H + 6; y++) for (int i = -r - 1; i <= r + 1; i++) { String s = y % 12 == 0 ? q[1] : (i % 5 == 0 && y % 6 == 3) ? q[3].equals("lantern") || q[3].equals("end_rod") ? "sea_lantern" : q[3] : q[0]; mez(i, y, -r - 1, s); mez(i, y, r + 1, s); mez(-r - 1, y, i, s); mez(r + 1, y, i, s); }
            caja(-r, -2, -r, r, -1, r, "water"); caja(-r, H, -r, r, H, r, q[1]); int hx = R.nextInt(3) - 1, hz = R.nextInt(3) - 1; caja(hx - 1, H, hz - 1, hx + 1, H, hz + 1, "air"); hue.add(new int[] { hx, H, hz }); double paso = Math.max(7, 22 - n * .8 - extraOb * .6); for (double y = H - 14; y > 8; y -= paso + R.nextInt(4)) obstaculo((int) y, R, q);
        }
        void obstaculo(int y, java.util.Random R, String[] q) {
            int t = R.nextInt(6), hx = R.nextInt(2 * r - 3) - r + 2, hz = R.nextInt(2 * r - 3) - r + 2; String a = q[2], b = q[1];
            for (int x = -r; x <= r; x++) for (int z = -r; z <= r; z++) { boolean s; switch (t) { case 0: s = Math.abs(x - hx) > 1 || Math.abs(z - hz) > 1; break; case 1: s = hx < 0 ? x > hx + 2 : x < hx - 2; break; case 2: s = Math.abs(x - hx) <= 1 || Math.abs(z - hz) <= 1; break; case 3: s = Math.hypot(x, z) < r - 2.2; break; case 4: s = Math.floorMod(x + (hx & 3), 4) == 0; break; default: s = Math.abs(x + z - hx) <= 2; } if (s) pon(x, y, z, (x + z & 1) == 0 ? a : b); }
            int[] h = { hx, y, hz }; if (t == 1) h[0] = hx < 0 ? -r + 1 : r - 1; if (t == 2) { h[0] = hx > 0 ? hx - 3 : hx + 3; h[2] = hz > 0 ? hz - 3 : hz + 3; } if (t == 3) h = new int[] { r - 1, y, hz }; if (t == 4) h[0] = hx + 2 - Math.floorMod(hx + 2 + (hx & 3), 4) + 2; if (t == 5) { h[0] = hx > 0 ? -r + 2 : r - 2; h[2] = hx > 0 ? -r + 2 : r - 2; } h[0] = U.lim(h[0], -r, r); h[2] = U.lim(h[2], -r, r); hue.add(h);
        }
        @Override Location inicio() { return loc(r - .5, H + 1, r - .5); }
        @Override int limite() { return -63; }
        @Override void equipar(Player p) { U.poc(p, "night_vision", 99999, 1); }
        @Override void empezar() { golpes = 0; cart(); }
        void cart() { rotulo("n", loc(.5, H + 4.6, -r + .6), m.grad("<bold>" + m.est("nivel") + " " + nivel + "</bold>"), 3); }
        @Override void tick() {
            if (pista > 0) { pista--; if (t % 5 == 0) for (int[] h : hue) for (int i = 0; i < 6; i++) { double a = i * Math.PI / 3 + t * .1; U.polvo(loc(h[0] + .5 + Math.cos(a), h[1] + 1.2, h[2] + .5 + Math.sin(a)), U.color("#7dff8a"), 2, 1, 0); } }
            if (rapT > 0) { rapT--; for (Player p : m.jugs()) if (!pisa(p) && !m.protegido(p)) U.vel(p, p.getVelocity().setY(Math.max(-3.4, p.getVelocity().getY() - .12))); }
            for (Player p : m.jugs()) { double y = p.getLocation().getY() - Y; p.setFallDistance(0); if (y < H - 1.5) { if (y < .3 || p.isInWater()) { baja(p); } else if (pisa(p) && !viajando(p) && !m.protegido(p)) { golpes++; Location l = p.getLocation(); U.par(l, "poof", 30, .4, .1); U.trozos(l, l.clone().subtract(0, .5, 0).getBlock().getBlockData(), 40, .4); U.sonP(p, "entity.player.big_fall", 1, .8); m.titulo(p, "", "<#ff6b6b><bold>" + m.txt("pierde") + "</bold>", 0, 14, 6); m.lleva(p, inicio()); } } else if (t % 6 == 0 && y < H + 1.2) U.par(loc(hue.get(0)[0] + .5, H + .4, hue.get(0)[2] + .5), "end_rod", 2, .7, .01); if (!pisa(p) && t % 3 == 0) U.par(p.getLocation().add(0, 3, 0), "cloud", 2, .4, 0); }
        }
        void baja(Player p) { U.par(p.getLocation(), "splash", 120, 1, .4); U.sonP(p, "entity.generic.splash", 1, 1); U.sonP(p, "entity.player.levelup", 1, 1.4); if (nivel >= op("niveles")) { hecho = true; return; } sube(nivel + 1); }
        boolean hecho; void sube(int n) { monta(U.lim(n, 1, op("niveles")), false); cart(); for (Player p : m.jugs()) { m.lleva(p, inicio()); m.titulo(p, m.grad("<bold>" + m.est("nivel") + " " + nivel + "</bold>"), "", 2, 22, 8); } }
        @Override boolean listo() { return hecho; }
        @Override double progreso() { Player p = m.jug(); return p == null ? 0 : (nivel - 1 + U.lim(1 - (p.getLocation().getY() - Y) / H, 0, 1)) / op("niveles"); }
        @Override String estado() { return "<gray>" + m.est("nivel") + " <white>" + nivel + "<gray>/" + op("niveles"); }
        @Override void lineas(List<String> l) { l.add(m.dato("nivel", nivel + "<gray>/" + op("niveles"))); l.add(m.dato("golpes", golpes)); Player p = m.jug(); if (p != null) l.add(m.dato("altura", Math.max(0, (int) (p.getLocation().getY() - Y)) + " m")); }
        @Override Location blanco() { return m.jug().getLocation(); }
        @Override Location centro() { return m.jug().getLocation(); }
        @Override double radioArena() { return r - 1; }
        @Override boolean efecto(String e, int n, String by) {
            switch (e) {
                case "saltarnivel": if (nivel + n > op("niveles")) hecho = true; else sube(nivel + n); return true; case "perdernivel": sube(nivel - n); return true; case "repetir": for (Player p : m.jugs()) { m.lleva(p, inicio()); U.sonP(p, "entity.enderman.teleport", 1, .8); } return true;
                case "caerapido": rapT = n * 20; return true; case "caerlento": m.fx.pocion("slow_falling", n, 1, "block.amethyst_block.resonate"); return true; case "pista": pista = n * 20; return true;
                case "obstaculos": { String[] q = TE[(nivel - 1) % TE.length]; double y = m.jug().getLocation().getY() - Y; for (int i = 0; i < Math.min(n, 12); i++) { int h = U.ri(9, (int) Math.max(12, Math.min(H - 8, y - 14))); boolean ok = true; for (int[] z : hue) if (Math.abs(z[1] - h) < 6) ok = false; if (ok) obstaculo(h, U.R, q); } return true; }
                default: return false;
            }
        }
        @Override void reiniciar() { super.reiniciar(); hecho = false; pista = rapT = 0; monta(1, false); }
    }

    // ====================================================================== SUELO DE COLORES
    static final class Colores extends Modo {
        static final String[][] CO = { { "red", "ROJO", "#ff3b3b" }, { "orange", "NARANJA", "#ff9a2e" }, { "yellow", "AMARILLO", "#ffe53b" }, { "lime", "VERDE", "#6dff3b" }, { "light_blue", "CELESTE", "#5ccfff" }, { "blue", "AZUL", "#4a62ff" }, { "purple", "MORADO", "#a84dff" }, { "pink", "ROSA", "#ff8ed0" }, { "white", "BLANCO", "#ffffff" }, { "black", "NEGRO", "#7d7d7d" } };
        int a, c, k, ronda, rondas, fase, reloj, dur, color, falso, apagon, isla, islaX, islaZ, para, sig; int[][] g; boolean pista;
        @Override void medidas() { c = op("casilla"); k = Math.max(3, op("ancho") / c); a = k * c / 2; ax = az = a + 3; ay = -14; g = new int[k][k]; }
        @Override void construir() { baraja(false); for (int[] e : new int[][] { { 1, 1 }, { 1, -1 }, { -1, 1 }, { -1, -1 } }) { int x = e[0] * (a + 3), z = e[1] * (a + 3); caja(x, -10, z, x, 9, z, "black_concrete"); for (int y = -8; y < 9; y += 3) pon(x, y, z, U.uno("magenta_concrete", "cyan_concrete", "yellow_concrete")); pon(x, 10, z, "sea_lantern"); } for (int s = -1; s <= 1; s += 2) { caja(-3, 0, s * (a + 5), 3, 0, s * (a + 5) + s * 2, "black_concrete"); for (int q = -3; q <= 3; q += 2) { caja(q, 1, s * (a + 6), q, 2, s * (a + 6), "jukebox,note_block"); pon(q, 3, s * (a + 6), "sea_lantern"); } } }
        void pinta(int i, int j, String b) { for (int x = 0; x < c; x++) for (int z = 0; z < c; z++) pon(i * c + x - a, -1, j * c + z - a, b); }
        String conc(int q) { return CO[q][0] + "_concrete"; }
        void baraja(boolean vis) { int n = Math.min(CO.length, 5 + ronda / 3); for (int i = 0; i < k; i++) for (int j = 0; j < k; j++) { g[i][j] = U.R.nextInt(n); } color = U.R.nextInt(n); for (int q = 0; q < Math.max(2, k * k / (n + ronda / 2)); q++) g[U.R.nextInt(k)][U.R.nextInt(k)] = color; dibuja(); }
        void dibuja() { for (int i = 0; i < k; i++) for (int j = 0; j < k; j++) pinta(i, j, isla > 0 && i == islaX && j == islaZ ? "gold_block" : apagon > 0 && fase == 0 && reloj > dur * .5 ? "gray_concrete" : conc(g[i][j])); }
        @Override Location inicio() { return loc(.5, 0, .5); }
        @Override int limite() { return Y - 9; }
        @Override void equipar(Player p) { U.poc(p, "speed", 99999, 2); }
        @Override void empezar() { ronda = 0; rondas = op("rondas"); fase = 2; reloj = 50; isla = apagon = falso = para = 0; pista = false; }
        @Override void tick() {
            reloj--; if (t % 8 == 0) { int q = t / 8 % 16; double[] es = { .5, .595, .667, .75, .891, 1 }; for (Player p : m.jugs()) { if (q % 4 == 0) U.sonP(p, "block.note_block.basedrum", .5, 1); if (q % 4 == 2) U.sonP(p, "block.note_block.hat", .4, 1); if (fase == 0) U.sonP(p, "block.note_block.bit", .3, es[(q * 5 + ronda) % 6] * (ronda % 2 + 1)); } }
            if (fase == 0) { if (apagon > 0 && reloj == dur / 2) dibuja(); if (t % 4 == 0) aviso(); int s = reloj / 20; if (reloj % 20 == 0 && s <= 3) for (Player p : m.jugs()) U.sonP(p, "block.note_block.pling", 1, 1.2 + (3 - s) * .2); if (reloj <= 0) { fase = 1; reloj = 50; for (int i = 0; i < k; i++) for (int j = 0; j < k; j++) if (g[i][j] != color && !(isla > 0 && i == islaX && j == islaZ)) { if (U.R.nextInt(4) == 0) m.escombro(loc(i * c - a + c / 2.0, -.5, j * c - a + c / 2.0), U.b(conc(g[i][j])), loc(i * c - a, 4, j * c - a)); pinta(i, j, "air"); } U.son(inicio(), "entity.generic.explode", 1, 1.6); U.son(inicio(), "block.glass.break", 1.6, .7); } }
            else if (reloj <= 0) { if (fase == 1) { for (Player p : m.jugs()) U.sonP(p, "entity.experience_orb.pickup", 1, 1.4); if (isla > 0) isla--; if (apagon > 0) apagon--; pista = false; } if (ronda >= rondas) { fin = true; reloj = 40; return; } ronda++; fase = 0; dur = Math.max(28, 105 - ronda * 4); reloj = dur; if (isla > 0) { islaX = U.R.nextInt(k); islaZ = U.R.nextInt(k); } baraja(true); aviso(); for (Player p : m.jugs()) { m.titulo(p, "<" + CO[ve()][2] + "><bold>" + CO[ve()][1] + "</bold>", "<gray>" + m.est("ronda") + " <white>" + ronda + "<gray>/" + rondas, 0, Math.min(40, dur), 4); U.sonP(p, "block.note_block.bell", 1, 1.4); } if (falso > 0) falso--; }
            if (pista && fase == 0 && t % 4 == 0) for (int i = 0; i < k; i++) for (int j = 0; j < k; j++) if (g[i][j] == color) for (int y = 0; y < 5; y++) U.polvo(loc(i * c - a + c / 2.0, y * .8, j * c - a + c / 2.0), U.color(CO[color][2]), 1.6, 1, .1);
        }
        boolean fin; int ve() { return falso > 0 && reloj > dur * .55 ? (color + 3) % Math.min(CO.length, 5 + ronda / 3) : color; }
        void aviso() { String x = "<" + CO[ve()][2] + ">"; for (Player p : m.jugs()) { m.barraAccion(p, x + "<bold>" + CO[ve()][1] + "</bold> " + "█".repeat(Math.max(0, reloj * 14 / Math.max(1, dur))) + "<dark_gray>" + "█".repeat(Math.max(0, 14 - reloj * 14 / Math.max(1, dur)))); ItemStack i = p.getInventory().getItem(4); if (i == null || i.getType() != U.mat(conc(ve()))) for (int s = 0; s < 9; s++) rellena(p, s, U.it(conc(ve()), 1)); } rotulo("c", loc(.5, 7.5, .5), x + "<bold>" + CO[ve()][1] + "</bold>", 6); }
        @Override void caer(Player p) { if (para > 0) { para--; m.lleva(p, loc(.5, 9, .5)); U.poc(p, "slow_falling", 5, 1); U.sonP(p, "entity.phantom.flap", 1, 1); return; } if (m.pierdeVida("te has caído")) return; super.caer(p); U.poc(p, "slow_falling", 2, 1); p.setVelocity(new Vector(0, .8, 0)); }
        @Override boolean listo() { return fin; }
        @Override double progreso() { return fase == 0 ? (double) reloj / Math.max(1, dur) : (double) ronda / Math.max(1, rondas); }
        @Override String estado() { return "<gray>" + m.est("ronda") + " <white>" + ronda + "<gray>/" + rondas + " <" + CO[ve()][2] + ">⬤"; }
        @Override void lineas(List<String> l) { l.add(m.dato("ronda", ronda + "<gray>/" + rondas)); l.add(m.dato("segundos", String.format(java.util.Locale.ROOT, "%.1f", dur / 20.0))); if (para > 0) l.add(m.dato("paracaídas", para)); }
        @Override Location blanco() { Player p = m.jug(); return p.getLocation().add(U.r(-2, 2), 0, U.r(-2, 2)); }
        @Override Location centro() { return loc(.5, 0, .5); }
        @Override double radioArena() { return a; }
        @Override boolean efecto(String e, int n, String by) {
            switch (e) {
                case "isla": isla += n; islaX = U.R.nextInt(k); islaZ = U.R.nextInt(k); if (fase == 0) dibuja(); else pinta(islaX, islaZ, "gold_block"); return true; case "pista": pista = true; return true; case "paracaidas": para += n; return true; case "saltarronda": ronda = Math.min(rondas - 1, ronda + n); fase = 2; reloj = 5; return true; case "masrondas": rondas += n; return true;
                case "colorfalso": falso += n + 1; return true; case "barajarsuelo": if (fase == 0) { int q = color; baraja(true); color = q; g[U.R.nextInt(k)][U.R.nextInt(k)] = q; g[U.R.nextInt(k)][U.R.nextInt(k)] = q; dibuja(); U.son(inicio(), "entity.illusioner.mirror_move", 1.4, 1); } return true; case "apagon": apagon += n; return true;
                case "cabras": for (int i = 0; i < Math.min(n, 8); i++) { LivingEntity q = mob("goat", loc(U.r(-a, a), 0, U.r(-a, a)), by); Modos2.sinIA(q); int[] v = { 0 }; m.cada(1, 400, u -> { Player p = m.jug(); if (p == null || !q.isValid()) return false; if (v[0] >= 3) { U.par(q.getLocation(), "poof", 14, .3, .03); q.remove(); return false; } if (u % 60 < 24) { Location l = q.getLocation(); l.setDirection(p.getLocation().toVector().subtract(l.toVector())); q.teleport(l); if (u % 60 == 0) U.son(l, "entity.goat.prepare_ram", 1.4, 1); return true; } Location d = p.getLocation(); d.setY(Y); Modos2.paso(q, d, .55); if (q.getLocation().distance(p.getLocation()) < 1.7) { v[0]++; if (!m.protegido(p)) U.vel(p, q.getLocation().getDirection().multiply(1.7).setY(.45)); U.son(q.getLocation(), "entity.goat.ram_impact", 1.6, 1); Location l = loc(U.r(-a, a), 0, U.r(-a, a)); q.teleport(l); } return true; }); } return true;
                case "bailarin": for (int i = 0; i < Math.min(n, 12); i++) { LivingEntity q = mob(U.uno("zombie", "skeleton", "villager", "piglin", "sheep", "creeper", "panda"), loc(U.r(-a, a), 0, U.r(-a, a)), by); Modos2.sinIA(q); q.setInvulnerable(true); q.setCollidable(false); double f = U.r(0, 6); Location c0 = q.getLocation(); m.cada(2, 400, u -> { Location l = c0.clone().add(Math.sin(u * .1 + f) * 1.2, Math.abs(Math.sin(u * .2)) * .6, Math.cos(u * .1 + f) * 1.2); l.setYaw(u * 12); q.teleport(l); if (u % 20 == 0) U.par(l.add(0, 2, 0), "note", 1, .3, 1); if (u >= 396) q.remove(); return q.isValid(); }); } return true;
                default: return false;
            }
        }
        @Override void reiniciar() { super.reiniciar(); fin = false; ronda = 0; isla = apagon = 0; baraja(false); }
    }

    // ====================================================================== PLATAFORMAS AL CIELO
    static final class Plataformas extends Modo {
        static final String[] CO = { "red", "orange", "yellow", "lime", "cyan", "light_blue", "blue", "purple", "magenta", "pink" };
        int n, golem, golemM, rec, ult; LivingEntity gol; Modelo sol; final Map<java.util.UUID, Integer> pend = new HashMap<>();
        @Override void medidas() { n = op("total"); Y = 90; ax = 16; az = 40; acz = 20; ay = -10; }
        double alt(int i) { return Math.floor(i * Math.min(1, 190.0 / n)); }
        @Override void construir() {
            caja(-4, -1, -7, 4, -1, 1, "smooth_quartz,quartz_bricks"); hueca(-4, -1, -7, 4, -1, 1, "gold_block"); for (int i = 1; i < n; i++) { int y = (int) alt(i) - 1, z = i * 4; String b = CO[i % CO.length] + "_concrete"; for (int x = -1; x <= 1; x++) for (int k = -1; k <= 1; k++) pon(x, y, z + k, (x == 0 && k == 0) ? CO[i % CO.length] + "_stained_glass" : b); if (i % 10 == 0) { pon(-2, y, z, "gold_block"); pon(2, y, z, "gold_block"); pon(-2, y + 1, z, "lantern"); pon(2, y + 1, z, "lantern"); } }
            int y = (int) alt(n) - 1; disco(0, y, n * 4 + 2, 5, "gold_block,yellow_concrete"); disco(0, y - 1, n * 4 + 2, 3.5, "smooth_quartz"); for (int i = 0; i < 6; i++) { double a = i * Math.PI / 3; pon((int) Math.round(Math.cos(a) * 5), y + 1, n * 4 + 2 + (int) Math.round(Math.sin(a) * 5), "end_rod"); }
        }
        @Override Location inicio() { return loc(.5, 0, -2.5); }
        Location en(int i) { return i <= 0 ? inicio() : i >= n ? loc(.5, alt(n), n * 4 + 2.5) : loc(.5, alt(i), i * 4 + .5); }
        int indice(Player p) { return U.lim((int) Math.round((p.getLocation().getZ() - Z - .5) / 4), 0, n); }
        @Override int limite() { Player p = m.jug(); return p == null ? Y - 12 : (int) (Y + alt(indice(p))) - 9; }
        @Override void equipar(Player p) { U.poc(p, "speed", 99999, 1); U.poc(p, "jump_boost", 99999, 1); rellena(p, 0, U.it("netherite_sword", 1, "<white>Espada", "KNOCKBACK:3", "SHARPNESS/DAMAGE_ALL:5")); }
        @Override void empezar() {
            rec = ult = 0; golem = golemM = op("golem"); if (golem > 0) { gol = mob("iron_golem", loc(.5, 0, -5.2), ""); Modos2.sinIA(gol); gol.setInvulnerable(true); pintaG(); } int y = (int) alt(n); sol = new Modelo(m, loc(.5, y + 11, n * 4 + 12), 2.2f, Mo.SOL).fija(); sol.yaw = 180; sol.pose(0); for (int i = 25; i < n; i += 25) rotulo("p" + i, loc(3.2, alt(i) + 1.5, i * 4 + .5), "<white><bold>" + i, 3);
        }
        void pintaG() { if (golemM <= 0) return; int l = 12 * Math.max(0, golem) / golemM; rotulo("g", loc(.5, 3.6, -5.2), "<#ff5a5a>" + "█".repeat(l) + "<dark_gray>" + "█".repeat(12 - l) + "<br><white><bold>" + Math.max(0, golem) + " ❤", 1.6); }
        @Override void tick() { for (Player p : m.jugs()) if (pisa(p) && !viajando(p)) { int i = indice(p); if (i != ult) { if (i > ult && t % 2 == 0) U.sonP(p, "block.note_block.chime", .6, .6 + (i % 14) * .09); ult = i; } rec = Math.max(rec, i); } if (sol != null && sol.vivo && t % 4 == 0) { sol.gira("a", 0, 0, t * 1.4).pose(4); } if (t % 10 == 0) rotulo("m", loc(.5, alt(n) + 5.5, n * 4 + 2.5), m.cuenta >= 0 ? "<#ff5a5a><bold>" + (m.num + 1) : m.grad("<bold>" + m.est("cima") + "</bold>"), 5); }
        @Override void caer(Player p) { int i = Math.max(0, Math.min(ult, indice(p)) - 3); m.lleva(p, en(i)); U.sonP(p, "entity.enderman.teleport", 1, .8); }
        @Override boolean listo() { for (Player p : m.jugs()) if (!viajando(p) && p.getLocation().getZ() > Z + n * 4 - 2.4 && p.getLocation().getY() > Y + alt(n) - .5) return true; return false; }
        @Override double progreso() { Player p = m.jug(); return p == null ? 0 : (double) indice(p) / n; }
        @Override String estado() { Player p = m.jug(); return (p == null ? 0 : indice(p)) + "<gray>/" + n; }
        @Override void lineas(List<String> l) { l.add(m.dato("plataforma", estado())); l.add(m.dato("récord", rec)); if (golemM > 0) l.add(m.dato("gólem", golem + " <#ff5a5a>❤")); }
        @Override Location blanco() { Player p = m.jug(); return p.getLocation().add(U.r(-1.2, 1.2), 0, U.r(-1.2, 1.2)); }
        @Override Location centro() { return m.jug().getLocation(); }
        @Override double radioArena() { return 8; }
        /** Mueve n plataformas. Lo que sobra al llegar al principio lo paga el gólem. */
        void va(int k, String by, String def, double esc, double dy, double arco, String son, java.util.function.BiConsumer<Modelo, Integer> pose) {
            for (Player p : m.jugs()) {
                if (k < 0 && m.protegido(p)) { U.sonP(p, "item.shield.block", 1, 1); continue; } int a = viajando(p) ? pend.getOrDefault(p.getUniqueId(), indice(p)) : indice(p), b = a + k; m.fx.num((k > 0 ? "+" : "") + k, k > 0 ? "#7dff8a" : "#ff6b6b"); U.sonP(p, son, 1, 1);
                if (b < 0 && golemM > 0) { int q = -b; golem -= q; pintaG(); m.luego(24, () -> { if (gol != null) { gol.playEffect(io.livetok.mc.EntityEffect.HURT); U.son(gol.getLocation(), "entity.iron_golem.hurt", 1.4, .8); U.par(gol.getLocation().add(0, 1.4, 0), "damage_indicator", 10, .4, .1); m.fx.num("-" + q + " ❤", "#ff5a5a"); } if (golem <= 0 && m.estado == Motor.E.JUGANDO) { if (gol != null) { U.par(gol.getLocation(), "explosion_emitter", 1, 0, 0); gol.remove(); } m.perder(); } }); }
                b = U.lim(b, 0, n); if (b == a) continue; pend.put(p.getUniqueId(), b); viaja(p, en(b), arco, def, esc, dy, by, pose, () -> pend.remove(p.getUniqueId()));
            }
        }
        /** Criaturas reales que acompañan el viaje. */
        void con(String q, int k, double esc, double dy, double rr, String by) { Player p = m.jug(); List<LivingEntity> l = new ArrayList<>(); for (int i = 0; i < k; i++) { LivingEntity e = mob(q, p.getLocation().add(0, dy, 0), i == 0 ? by : ""); if (e == null) return; Modos2.sinIA(e); e.setInvulnerable(true); e.setCollidable(false); e.setGravity(false); if (esc != 1) U.atr(e, "SCALE", esc); l.add(e); } m.cada(1, 120, t -> { boolean fin = t > 3 && !viajando(p); Vector v = U.plano(p.getVelocity()); for (int i = 0; i < l.size(); i++) { double a = i * Math.PI * 2 / l.size() + t * .08; Location c = p.getLocation().add(Math.cos(a) * rr, dy + Math.sin(t * .3 + i) * .3, Math.sin(a) * rr); if (p.getVelocity().lengthSquared() > .02) c.setDirection(v); l.get(i).teleport(c); if (fin) { U.par(c, "poof", 10, .3, .03); l.get(i).remove(); } } return !fin; }); }
        /** Proyectil o golpe que llega y después empuja. */
        void golpea(String def, double esc, Vector desde, int ticks, String son, String by, Runnable fin) { Player p = m.jug(); Modelo x = new Modelo(m, p.getLocation().add(desde), (float) esc, def).llama(by); x.hacia(desde.clone().multiply(-1)); x.pose(0); m.cada(1, ticks + 2, t -> { double f = 1 - (double) t / ticks; x.va(p.getLocation().add(0, 1, 0).add(desde.clone().multiply(Math.max(0, f)))); U.par(x.pos, "crit", 3, .1, .1); if (t >= ticks) { x.quitar(); U.son(p.getLocation(), son, 1.4, .8); U.par(p.getLocation().add(0, 1, 0), "explosion", 1, 0, 0); fin.run(); return false; } return true; }); }
        void ala(Modelo x, int u) { double k = Math.sin(u * .75) * 42; x.gira("i", 0, 0, k).gira("d", 0, 0, -k).gira("i2", 0, 0, k * .7).gira("d2", 0, 0, -k * .7).pose(2); }
        @Override boolean efecto(String e, int k, String by) {
            Vector frente = new Vector(0, 3, 14);
            switch (e) {
                case "fuegosadelante": m.fx.celebra(m.jug().getLocation(), 2); va(k, by, Mo.COHETE, .9, -1.8, 4, "entity.firework_rocket.launch", (x, u) -> U.par(x.pos, "firework", 8, .15, .05)); return true;
                case "delfines": va(k, by, null, 1, 0, 6, "entity.dolphin.jump", null); con("dolphin", 4, 1.2, 0, 1.6, by); return true; case "caballo": va(k, by, null, 1, 0, 1.5, "entity.horse.gallop", null); con("horse", 1, 1.2, -1, .1, by); return true; case "gallina": va(k, by, null, 1, 0, 3, "entity.chicken.ambient", null); con("chicken", 1, 5, -2.6, .1, by); return true;
                case "happyghast": va(k, by, null, 1, 0, 4, "entity.ghast.ambient", null); con(LiveTok.mobType("happy_ghast") != null ? "happy_ghast" : "ghast", 1, .8, -4.2, .1, by); return true; case "allays": va(k, by, null, 1, 0, 3, "entity.allay.ambient_with_item", null); con("allay", 6, 1.4, 1.4, 1.5, by); return true;
                case "elitros": va(k, by, "i:light_gray_concrete .9 .1 -.35 1.4 1.9 .12 12 0 -22;d:light_gray_concrete -.9 .1 -.35 1.4 1.9 .12 12 0 22;i:gray_concrete 1.5 -.5 -.4 .9 1.3 .1 12 0 -32;d:gray_concrete -1.5 -.5 -.4 .9 1.3 .1 12 0 32", 1.3, 1.2, 7, "item.elytra.flying", (x, u) -> { x.gira("i", 0, Math.sin(u * .3) * 14, 0).gira("d", 0, -Math.sin(u * .3) * 14, 0).pose(2); U.par(x.pos, "firework", 3, .2, .02); }); return true;
                case "murcielagoadelante": va(k, by, Mo.MURCIELAGO, 1.5, 3.4, 3, "entity.bat.takeoff", this::ala); return true;
                case "puente": { Player p = m.jug(); int a = indice(p); m.cada(2, k * 8 + 4, u -> { int i = u / 2; if (i >= k * 4) return false; double z = a * 4 + 1 + i; int y = (int) Math.floor(alt(a) + (alt(Math.min(n, a + k)) - alt(a)) * i / (k * 4.0)) - 1; for (int x = -1; x <= 1; x++) m.fx.pon(bl(x, y, (int) z), CO[(a + i) % 10] + "_stained_glass", 500); U.son(loc(0, y, z), "block.note_block.chime", 1, .6 + (i % 16) * .08); return true; }); va(k, by, null, 1, 0, 1.6, "block.amethyst_block.chime", null); return true; }
                case "escudos": m.fx.lanza("burbuja", k, by); return true;
                case "flechazo": golpea(Mo.FLECHA, 1, frente, 8, "entity.arrow.hit_player", by, () -> va(-k, by, null, 1, 0, 2, "entity.player.hurt", null)); return true; case "tridente": golpea(Mo.TRIDENTE, 1.2, frente, 9, "item.trident.hit", by, () -> { m.jug().getWorld().strikeLightningEffect(m.jug().getLocation()); va(-k, by, null, 1, 0, 4, "item.trident.thunder", null); }); return true;
                case "martillo": { Player p = m.jug(); Modelo x = new Modelo(m, p.getLocation().add(0, 0, 3.4), 1.3f, Mo.MARTILLO).llama(by); x.yaw = 180; x.gira("a", -40, 0, 0).pose(0); m.luego(2, () -> x.gira("a", -80, 0, 0).pose(10)); m.luego(14, () -> x.gira("a", 78, 0, 0).pose(4)); m.luego(18, () -> { U.son(p.getLocation(), "block.anvil.land", 1.4, .5); U.par(p.getLocation(), "explosion", 3, .5, 0); va(-k, by, null, 1, 0, 5, "entity.player.attack.crit", null); }); m.luego(30, x::quitar); return true; }
                case "vientoatras": m.cada(1, 24, u -> { Location l = m.jug().getLocation().add(U.r(-3, 3), U.r(0, 3), 8 - u * .6); U.par(l, "cloud", 6, .3, 0); return true; }); va(-k, by, null, 1, 0, 2.5, "entity.breeze.wind_burst", null); return true;
                case "fantasma": va(-k, by, null, 1, 0, 3, "entity.phantom.swoop", null); con("phantom", 2, 1.5, 2, 1.4, by); return true; case "yunque": golpea("damaged_anvil 0 0 0 1 1 1", 2, new Vector(0, 14, 0), 9, "block.anvil.land", by, () -> va(-k, by, null, 1, 0, 1, "entity.player.big_fall", null)); return true;
                case "cadenas": va(-k, by, "gray_concrete 0 1 4 .2 .2 8;gray_concrete .8 1 0 .18 .18 1.8;gray_concrete -.8 1 0 .18 .18 1.8;gray_concrete 0 1 .9 1.8 .18 .18;gray_concrete 0 1 -.9 1.8 .18 .18;iron_block 0 1.5 .9 .5 .5 .3", 1, 0, 1.5, "block.chain.place", (x, u) -> { if (u % 6 == 0) U.son(x.pos, "block.chain.step", 1, .7); }); return true;
                case "roca": golpea(Mo.ROCA, 1.6, new Vector(0, 2, 20), 18, "entity.generic.explode", by, () -> va(-k, by, Mo.ROCA, 1.4, 1, 2, "entity.iron_golem.attack", (x, u) -> x.gira("a", -u * 14, 0, 0).pose(2))); return true;
                case "caballoatras": va(-k, by, null, 1, 0, 1.5, "entity.horse.angry", null); con("horse", 1, 1.2, -1, .1, by); return true; case "gallinaatras": va(-k, by, null, 1, 0, 3, "entity.chicken.hurt", null); con("chicken", 1, 5, -2.6, .1, by); return true;
                case "wardenboom": { Player p = m.jug(); LivingEntity q = mob("warden", p.getLocation().add(0, 0, 4), by); Modos2.sinIA(q); q.setInvulnerable(true); q.setGravity(false); Location l = q.getLocation(); l.setYaw(180); q.teleport(l); U.son(l, "entity.warden.sonic_charge", 2, 1); m.luego(28, () -> { for (int i = 0; i < 8; i++) U.par(l.clone().add(0, 1.6, -i * .7), "sonic_boom", 1, 0, 0); U.son(l, "entity.warden.sonic_boom", 2, 1); va(-k, by, null, 1, 0, 3, "entity.player.hurt", null); }); m.luego(50, q::remove); return true; }
                case "withercalaveras": for (int i = 0; i < 3; i++) { int v = i; m.luego(1 + i * 6, () -> golpea("black_concrete 0 0 0 1 1 1;white_concrete .22 .1 .51 .25 .2 .05;white_concrete -.22 .1 .51 .25 .2 .05;white_concrete 0 -.25 .51 .5 .12 .05", .9, new Vector((v - 1) * 4, 6, 13), 10, "entity.wither.break_block", v == 1 ? by : "", () -> { if (v == 2) va(-k, by, null, 1, 0, 3, "entity.wither.shoot", null); })); } return true;
                case "horda": va(-k, by, null, 1, 0, 1.5, "entity.zombie.ambient", null); con("zombie", 5, 1, 0, 1.3, by); return true;
                case "creepercarga": { Player p = m.jug(); LivingEntity c = mob("creeper", p.getLocation().add(0, 0, 3), by); Modos2.sinIA(c); c.setInvulnerable(true); c.setGravity(false); if (c instanceof io.livetok.mc.entity.Creeper x) x.setPowered(true); U.son(p.getLocation(), "entity.creeper.primed", 2, 1); m.luego(30, () -> { U.par(c.getLocation(), "explosion_emitter", 1, 0, 0); U.son(c.getLocation(), "entity.generic.explode", 2, 1); c.remove(); va(-k, by, null, 1, 0, 6, "entity.player.hurt", null); }); return true; }
                case "tntreto": { Player p = m.jug(); int meta = Math.min(n, indice(p) + Math.min(5, Math.max(2, k / 5))); Modelo x = new Modelo(m, p.getLocation().add(0, 3.2, 0), 1.1f, "tnt 0 0 0 1 1 1").llama(by); m.cada(1, 124, u -> { x.va(p.getLocation().add(0, 3.2, 0)); int s = 6 - u / 20; if (u % 20 == 0 && s > 0) { m.titulo(p, "<#ff5a5a><bold>" + s + "</bold>", "<white>" + m.est("sube hasta la ") + "<bold>" + meta + "</bold>", 0, 22, 2); U.sonP(p, "block.note_block.hat", 1, 1 + u * .008); } if (u % 6 == 0) { x.esc = 1.1f + (u % 12 == 0 ? .25f : 0); x.pose(4); } if (indice(p) >= meta && !viajando(p)) { x.quitar(); m.titulo(p, "<#7dff8a><bold>✔</bold>", "", 0, 20, 6); U.sonP(p, "entity.player.levelup", 1, 1.4); return false; } if (u >= 120) { x.quitar(); U.par(p.getLocation(), "explosion_emitter", 2, 0, 0); va(-k, by, null, 1, 0, 6, "entity.generic.explode", null); return false; } return true; }); return true; }
                case "dragonataque": m.fx.dragonDe(m.jug().getLocation(), new Vector(0, 0, -1), 6, by, (f, u) -> U.par(f, "dragon_breath", 14, 1, .03)); m.luego(50, () -> va(-k, by, null, 1, 0, 7, "entity.ender_dragon.hurt", null)); return true;
                case "abismo": { Player p = m.jug(); Location c = p.getLocation(); m.cada(1, 26, u -> { for (int i = 0; i < 10; i++) { double a = i * .63 + u * .3, r = 3 - u * .1; U.par(c.clone().add(Math.cos(a) * r, .2, Math.sin(a) * r), "reverse_portal", 3, 0, .02); } return true; }); U.son(c, "block.end_portal.spawn", 1, .8); m.luego(26, () -> va(-k, by, "black_concrete 0 0 0 2.4 .2 2.4;purple_concrete 0 -.1 0 2.8 .16 2.8 0 45 0", 1, -.4, -3, "entity.warden.sonic_boom", (x, u) -> { x.yaw = u * 16; x.pose(2); })); return true; }
                case "cima": va(n, by, Mo.COHETE, 1.1, -2, 8, "entity.firework_rocket.launch", (x, u) -> U.par(x.pos, "flame", 10, .15, .05)); return true; case "alinicio": { Player p = m.jug(); int a = indice(p); va(-a, by, Mo.GARRA, 1, 1.4, 5, "block.piston.contract", null); return true; }
                default: return false;
            }
        }
        @Override void reiniciar() { super.reiniciar(); pend.clear(); sol = null; gol = null; ult = 0; }
    }

    // ====================================================================== BUSCADOR DE DIAMANTES
    static final class Diamantes extends Modo {
        static final String[][] MI = { { "deepslate_diamond_ore", "diamond_block", "diamond", "#6ff7ff" }, { "deepslate_emerald_ore", "emerald_block", "emerald", "#5eff9b" }, { "ancient_debris", "netherite_block", "netherite_scrap", "#c98f77" }, { "deepslate_gold_ore", "gold_block", "raw_gold", "#ffd84d" } };
        static final String RO = "deepslate,deepslate,deepslate,cobbled_deepslate,tuff,deepslate,smooth_basalt"; int r, H = 9, tiene, meta, seg, turbo; String[] mi;
        @Override void medidas() { r = op("radio"); ax = az = r + 1; mi = MI[op("mineral")]; }
        @Override void construir() {
            caja(-r - 2, -4, -r - 2, r + 2, H + 3, r + 2, RO); hueca(-r - 3, -4, -r - 3, r + 3, H + 3, r + 3, "deepslate_bricks"); caja(-r - 3, -5, -r - 3, r + 3, -5, r + 3, "deepslate_bricks"); caja(-r - 3, H + 4, -r - 3, r + 3, H + 4, r + 3, "deepslate_bricks");
            for (int x = -6; x <= 6; x++) for (int z = -6; z <= 6; z++) for (int y = 0; y < 7; y++) if (Math.hypot(x, z) + Math.max(0, y - 3) * .8 + U.r(-.4, .6) < 6) pon(x, y, z, "air"); for (int[] c : new int[][] { { 1, 0 }, { -1, 0 }, { 0, 1 }, { 0, -1 } }) for (int i = 5; i < r - 1; i++) for (int y = 0; y < 3; y++) for (int s = -1; s <= 1; s++) pon(c[0] * i + c[1] * s, y, c[1] * i + c[0] * s, "air");
            for (int i = 0; i < (2 * r + 1) * (2 * r + 1) / 4; i++) pon(U.ri(-r, r), U.ri(-2, H), U.ri(-r, r), mi[0]); for (int i = 0; i < 26; i++) { int x = U.ri(-r, r), z = U.ri(-r, r); pon(x, -1, z, U.uno("sculk", "moss_block", "amethyst_block", "glowstone")); } caja(-1, 0, -1, 1, 2, 1, "air"); for (int[] c : new int[][] { { 4, 4 }, { -4, 4 }, { 4, -4 }, { -4, -4 } }) { pon(c[0], 0, c[1], "dark_oak_log"); pon(c[0], 1, c[1], "dark_oak_log"); pon(c[0], 2, c[1], "lantern"); }
        }
        @Override Location inicio() { return loc(.5, 0, .5); }
        @Override void equipar(Player p) { rellena(p, 0, U.it("netherite_pickaxe", 1, m.grad("<bold>Pico</bold>"), "EFFICIENCY/DIG_SPEED:" + (turbo > 0 ? 10 : 6))); rellena(p, 1, U.it("diamond_sword", 1, "<white>Espada", "SHARPNESS/DAMAGE_ALL:4")); U.poc(p, "night_vision", 99999, 1); U.poc(p, "haste", 99999, turbo > 0 ? 4 : 1); }
        @Override void empezar() { tiene = 0; meta = op("diamantes"); seg = op("reloj"); turbo = 0; }
        boolean en(Block b) { return Math.abs(b.getX() - X) <= r + 1 && Math.abs(b.getZ() - Z) <= r + 1 && b.getY() - Y >= -3 && b.getY() - Y <= H + 2; }
        @Override boolean rompible(Block b) { return en(b) && !aire(b); }
        boolean mena(Block b) { return b.getType() == U.mat(mi[0]) || b.getType() == U.mat(mi[1]); }
        @Override void roto(Player p, Block b) { boolean q = mena(b); int v = b.getType() == U.mat(mi[1]) ? 3 : 1; if (q) { suma(v); Location l = b.getLocation().add(.5, .5, .5); U.polvo(l, U.color(mi[3]), 1.4, 16, .4); U.sonP(p, "entity.experience_orb.pickup", 1, .7 + (tiene % 12) * .08); U.sonP(p, "block.amethyst_block.break", 1, 1.2); } crece(b); }
        @Override void quitado(Block b) { crece(b); }
        void crece(Block b) { m.luego(700 + U.ri(0, 300), () -> { if (aire(b) && cerca(b.getLocation().add(.5, 0, .5), 4) == null && Math.hypot(b.getX() - X, b.getZ() - Z) > 5) b.setBlockData(U.b(U.R.nextInt(14) == 0 ? mi[0] : "deepslate"), false); }); }
        void suma(int n) { tiene = Math.max(0, tiene + n); if (n != 1) m.fx.num((n > 0 ? "+" : "") + n, n > 0 ? mi[3] : "#ff6b6b"); }
        @Override void tick() { if (turbo > 0 && --turbo == 0) for (Player p : m.jugs()) equipar(p); if (t % 10 == 0) rotulo("n", loc(.5, 4.4, .5), "<" + mi[3] + "><bold>" + tiene + "<gray>/" + meta, 3); if (t % 80 == 0) veta(U.ri(2, 4), 0, ""); }
        @Override void segundo() { if (op("reloj") > 0 && m.cuenta < 0) { seg--; if (seg <= 10 && seg > 0) for (Player p : m.jugs()) { m.titulo(p, "<#ff5a5a><bold>" + seg + "</bold>", "", 0, 22, 2); U.sonP(p, "block.note_block.hat", 1, 1.4); } if (seg <= 0) m.perder(); } }
        /** Hace brotar mineral en paredes visibles cerca del jugador. */
        void veta(int n, int dura, String by) {
            Player p = m.jug(); if (p == null) return; List<Block> l = new ArrayList<>(); int R = dura > 0 || !by.isEmpty() ? 6 : r; Location c = dura > 0 || !by.isEmpty() ? p.getLocation() : inicio(); for (int i = 0; i < 700 && l.size() < n; i++) { Block b = c.clone().add(U.ri(-R, R), U.ri(-2, 5), U.ri(-R, R)).getBlock(); if (!rompible(b) || mena(b) || b.getType() == Material.DARK_OAK_LOG || b.getType() == Material.LANTERN) continue; boolean v = false; for (var f : new io.livetok.mc.block.BlockFace[] { io.livetok.mc.block.BlockFace.UP, io.livetok.mc.block.BlockFace.DOWN, io.livetok.mc.block.BlockFace.EAST, io.livetok.mc.block.BlockFace.WEST, io.livetok.mc.block.BlockFace.NORTH, io.livetok.mc.block.BlockFace.SOUTH }) if (aire(b.getRelative(f))) v = true; if (v) l.add(b); }
            for (Block b : l) { BlockData old = b.getBlockData(); b.setBlockData(U.b(dura > 0 ? mi[1] : mi[0]), false); if (R == 6) { U.polvo(b.getLocation().add(.5, .5, .5), U.color(mi[3]), 1.6, 10, .7); } if (dura > 0) m.luego(dura * 20, () -> { if (b.getType() == U.mat(mi[1])) { b.setBlockData(old, false); U.par(b.getLocation().add(.5, .5, .5), "poof", 4, .3, .02); } }); } if (R == 6) U.son(c, "block.amethyst_block.resonate", 2, 1);
        }
        @Override boolean listo() { return tiene >= meta; }
        @Override double progreso() { return (double) tiene / Math.max(1, meta); }
        @Override String estado() { return "<" + mi[3] + ">◆ <white>" + tiene + "<gray>/" + meta + (op("reloj") > 0 ? " <white>" + U.reloj(Math.max(0, seg)) : ""); }
        @Override void lineas(List<String> l) { l.add(m.dato("tienes", "<" + mi[3] + ">" + tiene + "<gray>/" + meta)); if (op("reloj") > 0) l.add(m.dato("tiempo", (seg < 30 ? "<#ff5a5a>" : "") + U.reloj(Math.max(0, seg)))); }
        @Override Location blanco() { Player p = m.jug(); return p.getLocation().add(U.r(-2.5, 2.5), 0, U.r(-2.5, 2.5)); }
        @Override Location centro() { Player p = m.jug(); return p.getLocation(); }
        @Override double radioArena() { return 6; }
        @Override boolean danio(Player p, EntityDamageEvent e) { return e.getCause().name().matches("ENTITY_ATTACK|PROJECTILE"); }
        @Override void morir(Player p) { suma(-Math.max(1, tiene / 4)); m.lleva(p, inicio()); m.titulo(p, "<#ff6b6b><bold>☠</bold>", "<gray>" + m.est("pierdes parte del botín"), 0, 40, 10); }
        @Override boolean efecto(String e, int n, String by) {
            switch (e) {
                case "sumar": suma(n); m.fx.celebra(m.jug().getLocation(), 1); return true; case "restar": suma(-n); return true; case "acero": suma(-tiene); U.son(m.jug().getLocation(), "entity.wither.spawn", 1, 1.4); return true; case "maspedido": meta += n; m.fx.num("META +" + n, "#ff6b6b"); return true; case "menospedido": meta = Math.max(1, meta - n); m.fx.num("META -" + n, "#7dff8a"); return true;
                case "veta": veta(Math.min(80, 12 * n), 0, by.isEmpty() ? " " : by); return true; case "vetarapida": veta(24, n, by); return true; case "picobueno": turbo = n * 20; for (Player p : m.jugs()) equipar(p); return true; case "masreloj": seg += n; m.fx.num("+" + n + " s", "#7dff8a"); return true; case "menosreloj": seg = Math.max(5, seg - n); m.fx.num("-" + n + " s", "#ff6b6b"); return true;
                case "derrumbe": for (int i = 0; i < Math.min(60, 26 * n); i++) m.luego(1 + i, () -> { Location l = m.jug().getLocation().add(U.r(-3, 3), 4.5, U.r(-3, 3)); if (aire(l.getBlock())) m.cae(l, U.uno("gravel", "gravel", "cobbled_deepslate")); }); U.son(m.jug().getLocation(), "entity.warden.dig", 1.6, .7); m.fx.tiembla(m.jug().getLocation(), 5, 1); return true;
                case "ladron": for (int i = 0; i < Math.min(n, 8); i++) { LivingEntity q = mob("vindicator", m.jug().getLocation().add(U.r(-3, 3), .2, U.r(-3, 3)), by); if (q == null) continue; q.getEquipment().setItemInMainHand(U.it(mi[2], 1)); U.atr(q, "MAX_HEALTH", 24); U.atr(q, "MOVEMENT_SPEED", .34); m.cada(40, 900, u -> { if (!q.isValid()) return false; if (tiene > 0) { suma(-1); U.son(q.getLocation(), "entity.item.pickup", 1.4, .7); U.polvo(q.getLocation().add(0, 2, 0), U.color(mi[3]), 1.6, 8, .3); } if (u > 860) q.remove(); return true; }); } return true;
                default: return false;
            }
        }
        @Override boolean aterriza(FallingBlock f, Block b) { return en(b); }
        @Override void reiniciar() { super.reiniciar(); construir(); }
    }

    // ====================================================================== PARKOUR EXTREMO
    static final class Extremo extends Modo {
        static final class S { int x, y, z; String q; final List<int[]> b = new ArrayList<>(); } final List<S> ss = new ArrayList<>(); double an; int cy, control, rec, serie; final List<int[]> fin = new ArrayList<>(); final Map<java.util.UUID, Integer> pend = new HashMap<>(); static final double RA = 13;
        static final String[] NO = { "gold_block", "emerald_block", "diamond_block", "lapis_block", "redstone_block", "amethyst_block" };
        @Override void medidas() { Y = 70; ax = az = 17; }
        @Override void construir() { ss.clear(); an = 0; cy = 0; control = 0; pend.clear(); serie = 0; disco((int) RA, -1, 0, 3, "smooth_quartz,gold_block"); String[] v = { "n", "n", "n", "valla", "cadena", "trampilla", "n", "escaleras", "n", "lava", "cactus", "estalactita" }; for (int i = 0; i < op("saltos"); i++) mete(i < 4 ? "n" : v[U.R.nextInt(v.length)]); meta(true); }
        void b(S s, int x, int y, int z, String q) { pon(x, y, z, q); s.b.add(new int[] { x, y, z }); }
        void mete(String q) {
            boolean gr = q.equals("lava") || q.equals("cactus") || q.equals("esqueletos"); double d = gr ? 5.6 : ss.isEmpty() ? 5 : ss.get(ss.size() - 1).q.matches("lava|cactus|esqueletos") ? 5.4 : 3.7; an += d / RA; if (serie++ % 2 == 0 && !q.equals("estalactita")) cy++; S s = new S(); s.q = q; s.x = (int) Math.round(Math.cos(an) * RA); s.z = (int) Math.round(Math.sin(an) * RA); s.y = cy;
            switch (q) {
                case "valla": b(s, s.x, cy - 2, s.z, "oak_fence"); b(s, s.x, cy - 1, s.z, "oak_fence"); break; case "cadena": b(s, s.x, cy - 1, s.z, "chain[axis=y]"); b(s, s.x, cy - 2, s.z, "chain[axis=y]"); b(s, s.x, cy, s.z, "air"); break; case "trampilla": b(s, s.x, cy - 1, s.z, "spruce_trapdoor[half=top,open=false]"); break;
                case "estalactita": b(s, s.x, cy - 2, s.z, "dripstone_block"); b(s, s.x, cy - 1, s.z, "pointed_dripstone[vertical_direction=up,thickness=tip]"); break;
                case "escaleras": b(s, s.x, cy - 1, s.z, "stripped_oak_log"); for (int y = 0; y < 4; y++) { int ox = Math.abs(Math.cos(an)) > .7 ? (int) Math.signum(Math.cos(an)) : 0, oz = ox == 0 ? (int) Math.signum(Math.sin(an)) : 0; b(s, s.x + ox, cy + y, s.z + oz, "stripped_oak_log"); b(s, s.x, cy + y, s.z, "ladder[facing=" + (ox > 0 ? "west" : ox < 0 ? "east" : oz > 0 ? "north" : "south") + "]"); } cy += 4; break;
                case "lava": case "cactus": for (int x = -1; x <= 1; x++) for (int z = -1; z <= 1; z++) { b(s, s.x + x, cy - 1, s.z + z, q.equals("lava") ? "polished_blackstone_bricks" : "sandstone"); } if (q.equals("lava")) { b(s, s.x + 1, cy - 1, s.z + 1, "magma_block"); b(s, s.x - 1, cy - 1, s.z - 1, "magma_block"); b(s, s.x + 1, cy - 1, s.z - 1, "magma_block"); } else { b(s, s.x + 1, cy, s.z + 1, "cactus"); b(s, s.x - 1, cy, s.z - 1, "cactus"); } break;
                case "esqueletos": for (int x = -2; x <= 2; x++) for (int z = -2; z <= 2; z++) if (Math.abs(x) + Math.abs(z) < 4) b(s, s.x + x, cy - 1, s.z + z, "bone_block"); break; default: b(s, s.x, cy - 1, s.z, NO[ss.size() / 5 % NO.length]);
            } ss.add(s);
        }
        void meta(boolean si) { if (!si) { for (int[] q : fin) pon(q[0], q[1], q[2], "air"); fin.clear(); return; } double a = an + 5.6 / RA; int x = (int) Math.round(Math.cos(a) * RA), z = (int) Math.round(Math.sin(a) * RA); for (int i = -2; i <= 2; i++) for (int j = -2; j <= 2; j++) { pon(x + i, cy - 1, z + j, (i + j & 1) == 0 ? "gold_block" : "red_concrete"); fin.add(new int[] { x + i, cy - 1, z + j }); } fx0 = x; fz0 = z; fy0 = cy; }
        int fx0, fz0, fy0;
        @Override Location inicio() { return control > 0 ? en(control) : loc(RA + .5, 0, .5); }
        Location en(int i) { if (i <= 0) return loc(RA + .5, 0, .5); if (i > ss.size()) return loc(fx0 + .5, fy0, fz0 + .5); S s = ss.get(i - 1); return loc(s.x + .5, s.y + (s.q.equals("valla") ? .5 : 0), s.z + .5); }
        int indice(Player p) { int o = 0; double d = 5; Location l = p.getLocation(); for (int i = Math.max(0, ult - 40); i <= ss.size() + 1 && i <= ult + 60; i++) { double q = en(i).distance(l); if (q < d) { d = q; o = i; } } return d < 5 ? o : ult; }
        int ult; @Override int limite() { return Y + (ult <= 0 || ss.isEmpty() ? 0 : ss.get(Math.min(ss.size(), ult) - 1).y) - 9; }
        @Override void equipar(Player p) { rellena(p, 0, U.it("netherite_sword", 1, "<white>Espada", "KNOCKBACK:2", "SHARPNESS/DAMAGE_ALL:6")); }
        @Override void empezar() { ult = 0; }
        @Override void tick() { for (Player p : m.jugs()) { if (pisa(p) && !viajando(p)) { ult = indice(p); if (ult > rec) rec = ult; int c = op("control"); if (c > 0 && ult / c * c > control) { control = ult / c * c; guarda(p); } Block b = p.getLocation().subtract(0, .4, 0).getBlock(); if (b.getType() == Material.MAGMA_BLOCK && !m.protegido(p)) { U.sonP(p, "entity.player.hurt_on_fire", 1, 1); U.vel(p, m.fx.azar().multiply(.5).setY(.5)); } } } if (t % 10 == 0) rotulo("m", loc(fx0 + .5, fy0 + 4, fz0 + .5), m.cuenta >= 0 ? "<#ff5a5a><bold>" + (m.num + 1) : m.grad("<bold>" + m.est("meta") + "</bold>"), 4); }
        void guarda(Player p) { U.sonP(p, "block.beacon.activate", 1, 1.6); U.par(p.getLocation(), "totem_of_undying", 30, .4, .3); m.barraAccion(p, "<#7dff8a>" + m.est("punto de control") + " <white>" + control); }
        @Override void caer(Player p) { super.caer(p); ult = control; }
        @Override boolean danio(Player p, EntityDamageEvent e) { if (e.getCause().name().equals("CONTACT") && !m.protegido(p)) U.vel(p, m.fx.azar().multiply(.4).setY(.4)); return false; }
        @Override boolean listo() { for (Player p : m.jugs()) if (!viajando(p) && Math.abs(p.getLocation().getX() - X - fx0 - .5) < 2.8 && Math.abs(p.getLocation().getZ() - Z - fz0 - .5) < 2.8 && p.getLocation().getY() > Y + fy0 - .6 && p.getLocation().getY() < Y + fy0 + 4) return true; return false; }
        @Override double progreso() { return (double) ult / Math.max(1, ss.size() + 1); }
        @Override String estado() { return Math.min(ult, ss.size()) + "<gray>/" + ss.size() + " " + m.est("saltos"); }
        @Override void lineas(List<String> l) { l.add(m.dato("salto", estado())); l.add(m.dato("récord", rec)); if (control > 0) l.add(m.dato("control", control)); }
        @Override Location blanco() { return m.jug().getLocation().add(U.r(-1.2, 1.2), 0, U.r(-1.2, 1.2)); }
        @Override Location centro() { return m.jug().getLocation(); }
        @Override double radioArena() { return 7; }
        void va(int k, String by, String def, double esc, double dy) { for (Player p : m.jugs()) { if (k < 0 && m.protegido(p)) continue; int a = viajando(p) ? pend.getOrDefault(p.getUniqueId(), ult) : ult, b = U.lim(a + k, 0, ss.size() + 1); pend.put(p.getUniqueId(), b); if (b < control) control = b; viaja(p, en(b), k > 0 ? 3 : 5, def, esc, dy, by, null, () -> { pend.remove(p.getUniqueId()); ult = b; }); m.fx.num((k > 0 ? "+" : "") + k, k > 0 ? "#7dff8a" : "#ff6b6b"); U.sonP(p, k > 0 ? "entity.firework_rocket.launch" : "entity.phantom.swoop", 1, 1); } }
        @Override boolean efecto(String e, int n, String by) {
            if (e.matches("esqueletos|lava|escaleras|valla|cadena|trampilla|estalactita|cactus|normales")) { meta(false); for (int i = 0; i < Math.min(n, 200) && cy < 235; i++) { mete(e.equals("normales") ? "n" : e); if (e.equals("esqueletos")) { S s = ss.get(ss.size() - 1); for (int k = 0; k < 2; k++) { LivingEntity q = mob("skeleton", loc(s.x + U.r(-1, 1), s.y + .1, s.z + U.r(-1, 1)), by); viste(q, null, "bow"); objetivo(q, m.jug()); } } if (i % 2 == 0) mete("n"); } meta(true); m.fx.num("+" + n, "#ff6b6b"); U.sonP(m.jug(), "block.amethyst_block.place", 1, .8); return true; }
            switch (e) {
                case "trepar": va(n, by, Mo.COHETE, .9, -1.8); return true; case "bajar": va(-n, by, Mo.MURCIELAGO, 1.4, 3.2); return true; case "guardar": control = Math.min(ss.size(), Math.max(control, ult)); guarda(m.jug()); return true; case "cima": va(ss.size() + 1 - ult, by, Mo.COHETE, .9, -1.8); return true;
                case "quitarsaltos": { meta(false); for (int i = 0; i < n && ss.size() > 5; i++) { S s = ss.remove(ss.size() - 1); for (int[] q : s.b) pon(q[0], q[1], q[2], "air"); S u = ss.get(ss.size() - 1); cy = u.y + (u.q.equals("escaleras") ? 4 : 0); an = Math.atan2(u.z, u.x); } control = Math.min(control, ss.size()); meta(true); if (ult > ss.size()) va(ss.size() - ult, by, null, 1, 0); m.fx.num("-" + n, "#7dff8a"); return true; } default: return false;
            }
        }
        void borra() { for (S s : ss) for (int[] q : s.b) bl(q[0], q[1], q[2]).setBlockData(U.AIRE, false); meta(false); }
        @Override void reiniciar() { super.reiniciar(); borra(); construir(); }
    }

    // ====================================================================== EXCAVA LA ESTATUA
    static final class Estatua extends Modo {
        final Map<Block, BlockData> plan = new HashMap<>(); final Set<Block> hay = new HashSet<>(); int s, pico, sinv, alto, max;
        @Override void medidas() { s = op("tamano"); ax = az = 9 * s + 5; ay = -4; }
        void v(int x, int y, int z, String b) { for (int i = 0; i < s; i++) for (int j = 0; j < s; j++) for (int k = 0; k < s; k++) { int gx = x * s + i, gy = y * s + j, gz = z * s + k; alto = Math.max(alto, gy); Block q = bl(gx, gy, gz); if (b == null) plan.remove(q); else plan.put(q, U.b(b)); } }
        void c(int a, int b, int c, int x, int y, int z, String q) { for (int i = a; i <= x; i++) for (int j = b; j <= y; j++) for (int k = c; k <= z; k++) v(i, j, k, q); }
        void figura() {
            plan.clear(); alto = 0;
            switch (op("figura")) {
                case 2: for (int q = -1; q <= 1; q += 2) for (int k = -1; k <= 1; k += 2) c(q < 0 ? -3 : 1, 0, k < 0 ? -4 : 2, q < 0 ? -1 : 3, 3, k < 0 ? -2 : 4, "green_concrete"); c(-3, 4, -2, 3, 11, 1, "lime_concrete"); c(-4, 12, -4, 4, 19, 3, "lime_concrete_powder"); c(-3, 15, -5, -1, 17, -5, "black_concrete"); c(1, 15, -5, 3, 17, -5, "black_concrete"); c(-1, 13, -5, 1, 15, -5, "black_concrete"); c(-2, 12, -5, -1, 13, -5, "black_concrete"); c(1, 12, -5, 2, 13, -5, "black_concrete"); break;
                case 3: for (int x = -9; x <= 9; x++) for (int y = 0; y <= 17; y++) for (int z = -3; z <= 3; z++) { double a = x / 7.5, b = (y - 9) / 7.5, q = z / 4.5, f = Math.pow(a * a + b * b + q * q - 1, 3) - a * a * b * b * b; if (f <= 0) v(x, y, z, z < -2 && x < -2 && y > 11 ? "white_concrete" : Math.abs(z) == 3 ? "red_concrete" : "red_wool"); } break;
                case 4: for (int x = -7; x <= 7; x++) for (int y = 5; y <= 18; y++) for (int z = -6; z <= 7; z++) if (Math.pow(x / 7.4, 2) + Math.pow((y - 11.5) / 7.2, 2) + Math.pow((z - .5) / 7.4, 2) <= 1) v(x, y, z, "bone_block"); c(-4, 0, -6, 4, 5, 1, "bone_block"); c(-5, 9, -8, -2, 12, -4, null); c(2, 9, -8, 5, 12, -4, null); c(-5, 9, -4, -2, 12, -4, "black_concrete"); c(2, 9, -4, 5, 12, -4, "black_concrete"); c(-4, 10, -5, -3, 11, -5, "redstone_block"); c(3, 10, -5, 4, 11, -5, "redstone_block"); c(-1, 6, -7, 1, 8, -5, "black_concrete"); for (int x = -4; x <= 4; x += 2) c(x, 1, -7, x, 3, -7, "quartz_block"); c(-4, 2, -6, 4, 2, -6, "black_concrete"); break;
                case 5: c(-5, 0, -5, 5, 1, 5, "polished_blackstone"); c(-4, 2, -4, 4, 3, 4, "polished_blackstone_bricks"); c(-1, 4, -1, 1, 8, 1, "gold_block"); c(-2, 7, -2, 2, 7, 2, "gold_block"); for (int y = 9; y <= 18; y++) { double r = 3.4 + (y - 9) * .32; for (int x = -7; x <= 7; x++) for (int z = -7; z <= 7; z++) { double q = Math.hypot(x, z); if (q <= r && (q > r - 1.6 || y < 11)) v(x, y, z, y > 16 ? "raw_gold_block" : "gold_block"); } } for (int q = -1; q <= 1; q += 2) { c(q < 0 ? -9 : 6, 16, 0, q < 0 ? -6 : 9, 16, 0, "gold_block"); c(q * 9, 12, 0, q * 9, 16, 0, "gold_block"); c(q < 0 ? -9 : 5, 11, 0, q < 0 ? -5 : 9, 11, 0, "gold_block"); } c(-1, 12, -5, 1, 14, -5, "emerald_block"); break;
                default: c(-7, 0, -4, 7, 2, 4, "chiseled_sandstone"); c(-6, 3, -3, 6, 6, 3, "smooth_sandstone"); c(-3, 7, -2, 3, 8, 2, "smooth_sandstone"); c(-4, 9, -4, 4, 17, 3, "smooth_sandstone"); for (int y = 5; y <= 18; y++) { String q = y % 2 == 0 ? "lapis_block" : "gold_block"; int a = y < 9 ? 7 : 6; c(-a, y, -3, -5, y, 3, q); c(5, y, -3, a, y, 3, q); } c(-6, 18, -4, 6, 20, 3, "gold_block"); for (int x = -6; x <= 6; x += 2) c(x, 18, -4, x, 20, 3, "lapis_block"); c(-1, 19, -6, 1, 21, -5, "gold_block"); v(0, 22, -6, "redstone_block"); c(-3, 14, -5, -1, 15, -5, "white_concrete"); c(1, 14, -5, 3, 15, -5, "white_concrete"); v(-2, 14, -5, "black_concrete"); v(2, 14, -5, "black_concrete"); c(-3, 16, -5, -1, 16, -5, "lapis_block"); c(1, 16, -5, 3, 16, -5, "lapis_block"); c(0, 12, -5, 0, 14, -5, "cut_sandstone"); c(-2, 10, -5, 2, 10, -5, "red_terracotta"); c(-1, 5, -5, 1, 9, -5, "lapis_block"); c(-1, 7, -5, 1, 7, -5, "gold_block");
            }
        }
        @Override void construir() { int a = 9 * s + 2; caja(-a, -1, -a, a, -1, a, "cut_sandstone,smooth_sandstone,sandstone"); caja(-a + 1, -2, -a + 1, a - 1, -3, a - 1, "sandstone"); hueca(-a, -1, -a, a, -1, a, "chiseled_sandstone"); for (int[] e : new int[][] { { 1, 1 }, { 1, -1 }, { -1, 1 }, { -1, -1 } }) { caja(e[0] * a, 0, e[1] * a, e[0] * a, 4, e[1] * a, "sandstone_wall"); pon(e[0] * a, 5, e[1] * a, "lantern"); } figura(); hay.clear(); plan.forEach((b, q) -> { pon(b.getX() - X, b.getY() - Y, b.getZ() - Z, q); hay.add(b); }); max = hay.size(); }
        @Override Location inicio() { Location l = loc(.5, 2, -9 * s - 2.5); l.setYaw(0); return l; }
        @Override void equipar(Player p) { rellena(p, 0, U.it("netherite_pickaxe", 1, m.grad("<bold>Pico</bold>"), "EFFICIENCY/DIG_SPEED:10")); U.poc(p, "haste", 99999, 4); U.poc(p, "night_vision", 99999, 1); if (sinv <= 0) { m.vuelo.add(p.getUniqueId()); p.setAllowFlight(true); p.setFlying(true); } }
        @Override void empezar() { pico = sinv = 0; }
        @Override boolean rompible(Block b) { return hay.contains(b); }
        @Override void quitado(Block b) { hay.remove(b); }
        @Override void roto(Player p, Block b) { hay.remove(b); U.sonP(p, "entity.experience_orb.pickup", .3, 1.6); int k = pico > 0 ? 5 : op("pico"), q = k / 2; if (k > 1) for (int x = -q; x < k - q; x++) for (int y = -q; y < k - q; y++) for (int z = -q; z < k - q; z++) { Block o = b.getRelative(x, y, z); if (!o.equals(b) && hay.remove(o)) { if (U.R.nextInt(6) == 0) U.trozos(o.getLocation().add(.5, .5, .5), o.getBlockData(), 6, .3); o.setBlockData(U.AIRE, false); } } }
        @Override boolean aterriza(FallingBlock f, Block b) { if (!dentro(b)) return false; m.luego(1, () -> hay.add(b)); max = Math.max(max, hay.size()); return true; }
        @Override void tick() { if (pico > 0) pico--; if (sinv > 0 && --sinv == 0) for (Player p : m.jugs()) equipar(p); if (t % 40 == 0) { hay.removeIf(b -> aire(b)); } if (t % 5 == 0) rotulo("n", loc(.5, alto + 6, .5), m.cuenta >= 0 ? "<#ff5a5a><bold>" + (m.num + 1) : m.grad("<bold>" + hay.size() + "</bold>"), 7); }
        @Override boolean listo() { return t > 20 && hay.isEmpty() && m.ents.stream().noneMatch(e -> e instanceof FallingBlock && e.isValid()); }
        @Override double progreso() { return 1 - (double) hay.size() / Math.max(1, max); }
        @Override String estado() { return hay.size() + " <gray>" + m.est("bloques"); }
        @Override void lineas(List<String> l) { l.add(m.dato("bloques", hay.size() + "<gray>/" + max)); }
        @Override Location blanco() { if (!hay.isEmpty() && U.R.nextInt(3) > 0) { int i = U.R.nextInt(hay.size()); for (Block b : hay) if (i-- == 0) { Location l = b.getLocation().add(.5, 0, .5); int y = b.getY(); while (y < Y + alto + 1 && hay.contains(w.getBlockAt(b.getX(), y, b.getZ()))) y++; l.setY(y); return l; } } return m.jug().getLocation().add(U.r(-2, 2), 0, U.r(-2, 2)); }
        @Override Location centro() { return loc(.5, 0, .5); }
        @Override double radioArena() { return 8 * s; }
        void echa(int n, String... b) { m.cada(1, Math.min(n, 1500), u -> { for (int i = 0; i < Math.max(1, n / 60); i++) m.cae(loc(U.ri(-5 * s, 5 * s) + .5, alto + 8 + U.r(0, 4), U.ri(-5 * s, 5 * s) + .5), U.uno(b)); return u < Math.min(n, 60) - 1; }); }
        @Override boolean efecto(String e, int n, String by) {
            switch (e) {
                case "bloque": { String[] q = op("figura") == 1 ? new String[] { "smooth_sandstone", "gold_block", "lapis_block" } : op("figura") == 2 ? new String[] { "lime_concrete", "green_concrete" } : op("figura") == 3 ? new String[] { "red_wool", "red_concrete" } : op("figura") == 4 ? new String[] { "bone_block" } : new String[] { "gold_block", "raw_gold_block" }; echa(n, q); return true; } case "obsidianas": echa(n, "obsidian", "crying_obsidian"); return true;
                case "quitar": { List<Block> l = new ArrayList<>(hay); l.sort((a, b) -> b.getY() - a.getY()); m.cada(1, 400, u -> { int k = Math.max(1, n / 40); for (int i = u * k; i < (u + 1) * k; i++) { if (i >= n || i >= l.size()) return false; Block b = l.get(i); if (hay.remove(b)) { if (i % 3 == 0) m.escombro(b.getLocation().add(.5, .5, .5), b.getBlockData(), centro()); b.setBlockData(U.AIRE, false); } } U.son(l.get(0).getLocation(), "block.stone.break", 1, 1.2); return true; }); return true; }
                case "picogrande": pico = n * 20; return true; case "rellenar": { List<Block> l = new ArrayList<>(plan.keySet()); l.sort((a, b) -> a.getY() - b.getY()); int k = Math.max(4, l.size() / 60); m.cada(1, 70, u -> { for (int i = u * k; i < Math.min(l.size(), (u + 1) * k); i++) { Block b = l.get(i); if (aire(b)) { b.setBlockData(plan.get(b), false); hay.add(b); } } U.son(centro(), "block.stone.place", 2, .6 + u * .01); return (u + 1) * k < l.size(); }); return true; }
                case "sinvolar": sinv = n * 20; for (Player p : m.jugs()) { m.vuelo.remove(p.getUniqueId()); p.setFlying(false); U.sonP(p, "item.elytra.flying", .4, 2); } return true; default: return false;
            }
        }
        @Override void caer(Player p) { super.caer(p); }
        @Override void reiniciar() { super.reiniciar(); sinv = 0; for (Block b : new ArrayList<>(hay)) b.setBlockData(U.AIRE, false); hay.clear(); plan.forEach((b, q) -> { b.setBlockData(q, false); hay.add(b); }); max = hay.size(); }
        @Override void terminar() { m.vuelo.clear(); }
    }

    // ====================================================================== ARENA HELADA
    static final class Hielo extends Modo {
        int a, bajas, tope, arma; final Set<Entity> frios = new HashSet<>(); static final String[] MA = { "chainmail", "iron", "diamond", "netherite" };
        @Override void medidas() { a = op("ancho") / 2; ax = az = a + 2; ay = 0; }
        @Override void construir() { for (int x = -a; x <= a; x++) for (int z = -a; z <= a; z++) mez(x, -1, z, (x % 4 == 0 || z % 4 == 0) ? "packed_ice,packed_ice,blue_ice" : "snow_block"); hueca(-a - 1, -1, -a - 1, a + 1, 1, a + 1, "packed_ice,blue_ice,snow_block"); hueca(-a - 1, 2, -a - 1, a + 1, 8, a + 1, "barrier"); for (int i = -a; i <= a; i += 4) for (int s = -1; s <= 1; s += 2) { caja(i, 2, s * (a + 1), i, 2 + Math.abs(i % 3), s * (a + 1), "blue_ice"); caja(s * (a + 1), 2, i, s * (a + 1), 2 + Math.abs(i % 3), i, "blue_ice"); } for (int[] e : new int[][] { { 1, 1 }, { 1, -1 }, { -1, 1 }, { -1, -1 } }) { caja(e[0] * a, 0, e[1] * a, e[0] * a, 3, e[1] * a, "spruce_fence"); pon(e[0] * a, 4, e[1] * a, "soul_lantern"); } }
        @Override Location inicio() { return loc(.5, 0, .5); }
        @Override void equipar(Player p) { if (!p.getInventory().isEmpty()) return; arma = 0; rellena(p, 0, U.it("diamond_sword", 1, m.grad("<bold>Espada</bold>"), "SHARPNESS/DAMAGE_ALL:3", "SWEEPING_EDGE:2")); rellena(p, 1, U.it("bow", 1, "<white>Arco", "POWER/ARROW_DAMAGE:2", "INFINITY/ARROW_INFINITE:1")); rellena(p, 2, U.it("golden_apple", 8)); rellena(p, 3, U.it("cooked_beef", 32)); rellena(p, 9, U.it("arrow", 1)); p.getInventory().setItemInOffHand(U.it("shield", 1)); armadura(p); }
        void armadura(Player p) { String q = MA[arma]; var i = p.getInventory(); String[] n = { "_helmet", "_chestplate", "_leggings", "_boots" }; i.setHelmet(U.it(q + n[0], 1, null, "PROTECTION/PROTECTION_ENVIRONMENTAL:2")); i.setChestplate(U.it(q + n[1], 1, null, "PROTECTION/PROTECTION_ENVIRONMENTAL:2")); i.setLeggings(U.it(q + n[2], 1, null, "PROTECTION/PROTECTION_ENVIRONMENTAL:2")); i.setBoots(U.it(q + n[3], 1, null, "PROTECTION/PROTECTION_ENVIRONMENTAL:2")); }
        @Override void empezar() { frios.clear(); bajas = 0; tope = 0; int k = (int) Math.ceil(Math.sqrt(op("inicio"))); for (int i = 0; i < op("inicio"); i++) { double x = (i % k - (k - 1) / 2.0) * (2 * a - 4) / Math.max(1, k), z = (i / k - (k - 1) / 2.0) * (2 * a - 4) / Math.max(1, k); if (Math.hypot(x, z) < 1.8) x += 2.5; frio("zombie", null, loc(x + .5, 0, z + .5), ""); } }
        LivingEntity frio(String q, String mat, Location l, String by) { if (m.ents.size() > 420) return null; LivingEntity e = mob(q, l, by); if (e == null) return null; Modos2.sinIA(e); if (q.equals("zombie")) viste(e, mat, mat == null ? null : mat + "_sword"); l.setYaw((float) U.r(-180, 180)); e.teleport(l); e.setFreezeTicks(400); try { e.lockFreezeTicks(true); } catch (Throwable x) { /* nada */ } e.setGlowing(true); frios.add(e); tope++; return e; }
        void despierta(Entity e) { if (!frios.remove(e)) return; LivingEntity l = (LivingEntity) e; ((io.livetok.mc.entity.Mob) l).setAware(true); try { l.lockFreezeTicks(false); } catch (Throwable x) { /* nada */ } l.setFreezeTicks(0); l.setGlowing(false); objetivo(l, m.jug()); U.trozos(l.getLocation().add(0, 1, 0), U.b("ice"), 40, .4); U.son(l.getLocation(), "block.glass.break", 1.2, 1); }
        Location hueco() { for (int i = 0; i < 20; i++) { Location l = loc(U.r(-a + 1, a), 0, U.r(-a + 1, a)); if (cerca(l, 3) == null) return l; } return loc(a - 1, 0, a - 1); }
        @Override void golpe(Entity e, Player p, EntityDamageByEntityEvent ev) { if (p != null || ev.getDamager() instanceof LivingEntity) despierta(e); }
        long vivos() { return m.ents.stream().filter(e -> e instanceof LivingEntity && e.isValid() && !aliados.contains(e)).count(); }
        final Set<Entity> aliados = new HashSet<>();
        @Override void muerto(LivingEntity e, Player k) { frios.remove(e); if (!aliados.remove(e)) { bajas++; if (k != null) U.sonP(k, "entity.experience_orb.pickup", 1, 1.2); } }
        @Override void segundo() { rotulo("n", loc(.5, 9, .5), m.cuenta >= 0 ? "<#ff5a5a><bold>" + (m.num + 1) : m.grad("<bold>" + vivos() + "</bold>"), 6); for (Entity e : m.ents) if (e instanceof LivingEntity l && !frios.contains(e) && !aliados.contains(e) && t % 60 == 0) objetivo(l, m.jug()); for (Entity e : aliados) { LivingEntity o = null; double d = 200; for (Entity q : m.ents) if (q instanceof LivingEntity l && !aliados.contains(q) && q.isValid() && q.getLocation().distanceSquared(e.getLocation()) < d) { d = q.getLocation().distanceSquared(e.getLocation()); o = l; } if (o != null) objetivo((LivingEntity) e, o); } }
        @Override boolean listo() { return t > 30 && vivos() == 0; }
        @Override double progreso() { long v = vivos(); return (double) bajas / Math.max(1, bajas + v); }
        @Override String estado() { return vivos() + " <gray>" + m.est("estatuas"); }
        @Override void lineas(List<String> l) { l.add(m.dato("quedan", vivos())); l.add(m.dato("congeladas", frios.size())); l.add(m.dato("vencidas", bajas)); }
        @Override boolean danio(Player p, EntityDamageEvent e) { return !e.getCause().name().matches("FALL|SUFFOCATION|FREEZE"); }
        @Override void morir(Player p) { m.derrotas++; U.poc(p, "regeneration", 5, 3); m.lleva(p, inicio()); m.titulo(p, "<gradient:#ff6b6b:#a30000><bold>" + m.txt("pierde") + "</bold></gradient>", "", 0, 40, 10); U.sonP(p, "block.glass.break", 1, .5); if (op("conservar") == 0) { p.getInventory().clear(); equipar(p); } }
        @Override Location blanco() { return loc(U.r(-a, a + 1), 0, U.r(-a, a + 1)); }
        @Override Location centro() { return loc(.5, 0, .5); }
        @Override double radioArena() { return a; }
        @Override int impacto(Location c, double r, String by) { for (Entity x : new ArrayList<>(m.ents)) if (x instanceof LivingEntity l && x.getLocation().distance(c) < r + 1) { despierta(x); l.damage(10); } empujar(c, r + 2.5, .5 + r * .1, by); return 1; }
        void varios(String q, String mat, int n, String by) { for (int i = 0; i < Math.min(n, 100); i++) m.luego(1 + i, () -> frio(q, mat, hueco(), by)); }
        @Override boolean efecto(String e, int n, String by) {
            Player p = m.jug();
            switch (e) {
                case "zombi": varios("zombie", null, n, by); return true; case "zombihierro": varios("zombie", "iron", n, by); return true; case "zombidiamante": varios("zombie", "diamond", n, by); return true; case "zombinetherite": varios("zombie", "netherite", n, by); return true; case "witheresqueleto": varios("wither_skeleton", null, n, by); return true; case "creepers": varios("creeper", null, n, by); return true; case "brujas": varios("witch", null, n, by); return true;
                case "jefezombi": for (int i = 0; i < Math.min(n, 4); i++) { LivingEntity z = frio("zombie", "netherite", hueco(), by.isEmpty() ? "Jefe" : by); if (z == null) return true; U.atr(z, "MAX_HEALTH", 150); U.atr(z, "SCALE", 2.6); U.atr(z, "ATTACK_DAMAGE", 9); despierta(z); } return true;
                case "despertar": { List<Entity> l = new ArrayList<>(frios); Collections.shuffle(l); for (int i = 0; i < Math.min(n, l.size()); i++) despierta(l.get(i)); return true; } case "despertartodos": for (Entity x : new ArrayList<>(frios)) m.luego(U.ri(1, 20), () -> despierta(x)); return true;
                case "suelofuego": { List<Block> q = new ArrayList<>(); for (int x = -a; x <= a; x++) for (int z = -a; z <= a; z++) if (U.R.nextInt(3) == 0) q.add(bl(x, 0, z)); for (Block b : q) if (aire(b)) m.fx.pon(b, "fire", n * 20); return true; }
                case "cofre": for (int i = 0; i < Math.min(n, 5); i++) for (ItemStack s : new ItemStack[] { U.it("golden_apple", 3), U.uno(U.it("enchanted_golden_apple", 1), U.it("totem_of_undying", 1), U.it("ender_pearl", 8), U.it("netherite_axe", 1, "<white>Hacha", "SHARPNESS/DAMAGE_ALL:4")) }) p.getInventory().addItem(s); U.sonP(p, "block.chest.open", 1, 1); return true;
                case "mejorar": arma = Math.min(3, arma + n); for (Player j : m.jugs()) { armadura(j); U.sonP(j, "item.armor.equip_netherite", 1, 1); U.par(j.getLocation().add(0, 1, 0), "enchant", 50, .5, .6); } return true;
                case "golem": for (int i = 0; i < Math.min(n, 6); i++) { LivingEntity g = mob("iron_golem", hueco(), by); aliados.add(g); m.luego(900, () -> { aliados.remove(g); g.remove(); }); } return true;
                case "espadanetherite": arma = 3; for (Player j : m.jugs()) { armadura(j); rellena(j, 0, U.it("netherite_sword", 1, m.grad("<bold>Espada</bold>"), "SHARPNESS/DAMAGE_ALL:6", "SWEEPING_EDGE:3", "FIRE_ASPECT:2")); U.sonP(j, "item.armor.equip_netherite", 1, 1); } return true;
                case "matar": for (Entity x : new ArrayList<>(m.ents)) if (x instanceof LivingEntity l && !aliados.contains(x)) m.luego(U.ri(1, 24), () -> { if (x.isValid()) { U.trozos(x.getLocation().add(0, 1, 0), U.b("ice"), 40, .4); U.son(x.getLocation(), "block.glass.break", 1, 1); l.setHealth(0); } }); return true; default: return false;
            }
        }
        @Override void reiniciar() { super.reiniciar(); frios.clear(); aliados.clear(); }
    }
}
