package io.livetok.modos;

import io.livetok.mod.*;
import java.util.ArrayList;
import java.util.List;

/** Paisaje de alrededor de cada arena: una isla flotante con relieve y decorados del ambiente elegido. */
final class Ambiente {
    private final Modo x; private final String a; private int cx, cz, hx, hz, g, M; private final int s = U.R.nextInt(10000); private final List<int[]> ocup = new ArrayList<>();
    private Ambiente(Modo x, String a) { this.x = x; this.a = a; }

    static void pinta(Modo x, String amb) { if (amb == null || amb.equals("ninguno") || x.mundoReal()) return; new Ambiente(x, amb).todo(); }

    // ---------- ruido suave ----------
    private double h(int i, int j) { long n = i * 374761393L + j * 668265263L + s * 144269L; n = (n ^ (n >> 13)) * 1274126177L; return ((n ^ (n >> 16)) & 0xffff) / 65535.0; }
    private double ru(double u, double v) { int i = (int) Math.floor(u), j = (int) Math.floor(v); double p = u - i, q = v - j; p = p * p * (3 - 2 * p); q = q * q * (3 - 2 * q); return (h(i, j) * (1 - p) + h(i + 1, j) * p) * (1 - q) + (h(i, j + 1) * (1 - p) + h(i + 1, j + 1) * p) * q; }

    private String[] suelo() {
        switch (a) { // capa de arriba, relleno, piedra, relieve máximo
            case "bosque": return new String[] { "grass_block,grass_block,podzol,moss_block,coarse_dirt", "dirt", "stone,andesite,mossy_cobblestone", "4" };
            case "desierto": return new String[] { "sand,sand,sand,smooth_sandstone", "sandstone", "sandstone,terracotta", "3" };
            case "oceano": return new String[] { "water", "water", "sand,sandstone,prismarine", "0" };
            case "setas": return new String[] { "mycelium,mycelium,podzol", "dirt", "stone,cobblestone", "4" };
            case "mercado": return new String[] { "stone_bricks,polished_andesite,stone_bricks,cobblestone", "stone_bricks", "stone,andesite", "0" };
            case "nieve": return new String[] { "snow_block,snow_block,powder_snow", "snow_block", "stone,packed_ice,blue_ice", "9" };
            case "nether": return new String[] { "crimson_nylium,netherrack,netherrack,magma_block", "netherrack", "basalt,blackstone,netherrack", "5" };
            case "end": return new String[] { "end_stone,end_stone,end_stone,end_stone_bricks", "end_stone", "end_stone,obsidian", "3" };
            case "cyber": return new String[] { "black_concrete,black_concrete,gray_concrete", "black_concrete", "gray_concrete,deepslate_tiles", "0" };
            case "estadio": return new String[] { "polished_andesite,smooth_stone", "stone", "stone,andesite", "0" };
            case "cerezos": return new String[] { "grass_block,grass_block,moss_block", "dirt", "stone,calcite", "3" };
            default: return new String[] { "grass_block,grass_block,grass_block,moss_block", "dirt", "stone,andesite,stone", "3" };
        }
    }
    private int alt(int i, int j, double d, int rel) { if (rel == 0 || d < 3) return g; double k = Math.min(1, (d - 3) / 5); return g + (int) Math.round(k * rel * ru(i * .13, j * .13)); }
    private double fuera(int i, int j) { return Math.hypot(Math.max(0, Math.abs(i - cx) - hx), Math.max(0, Math.abs(j - cz) - hz)); }
    private boolean tierra(int i, int j) { double d = fuera(i, j); return d <= M - 4 + ru(i * .16 + 90, j * .16) * 5; }

    private void todo() {
        cx = x.acx; cz = x.acz; hx = Math.min(x.ax, 150); hz = Math.min(x.az, 158); g = x.ay - 1; M = hx + hz > 110 ? 13 : 17; if (a.equals("cielo")) { cielo(); return; } if (a.equals("nubes")) { nubes(); return; }
        String[] q = suelo(); int rel = Integer.parseInt(q[3]); boolean mar = a.equals("oceano");
        for (int i = cx - hx - M - 2; i <= cx + hx + M + 2; i++) for (int j = cz - hz - M - 2; j <= cz + hz + M + 2; j++) {
            if (!tierra(i, j)) continue; double d = fuera(i, j), borde = Math.max(0, M - d); int y = alt(i, j, d, rel);
            boolean orilla = !tierra(i + 1, j) || !tierra(i - 1, j) || !tierra(i, j + 1) || !tierra(i, j - 1); int hondo = (int) Math.round(2 + Math.min(9, borde * .75) + ru(i * .22 + 40, j * .22) * 3.5), fondo = g - hondo;
            if (mar) { x.mez(i, g - 3, j, orilla ? "sandstone" : "sand,sand,gravel"); for (int k = 0; k < 3; k++) x.pon(i, g - k, j, orilla ? (k == 0 ? "prismarine_slab[type=top,waterlogged=false]" : "prismarine") : "water"); y = g - 3; }
            else { x.mez(i, y, j, orilla && a.equals("cyber") ? "cyan_concrete,magenta_concrete" : q[0]); if (y - 1 >= fondo) x.mez(i, y - 1, j, q[1]); }
            boolean llena = orilla || borde < 7; for (int k = y - 2; k >= fondo; k--) if (llena || k <= fondo + 1 || k >= y - 2) x.mez(i, k, j, k > y - 3 ? q[1] : q[2]);
            if (orilla && U.R.nextInt(7) == 0) cuelga(i, fondo - 1, j);
        }
        // Adornos repartidos con separación, siempre fuera de la arena.
        int area = 4 * (hx + hz) * M; for (int n = 0; n < Math.min(260, area / 26); n++) menudo(); for (int n = 0; n < Math.min(46, area / 95); n++) grande(); propio();
    }
    private void cuelga(int i, int y, int j) { int l = U.ri(1, 5); String b = a.equals("nether") ? "weeping_vines_plant" : a.equals("nieve") ? "packed_ice" : a.equals("cyber") ? "sea_lantern" : a.equals("end") ? "purpur_pillar" : a.equals("bosque") || a.equals("pradera") || a.equals("setas") ? "moss_block" : null; if (b != null) for (int k = 0; k < l; k++) x.pon(i, y - k, j, b); }

    /** Sitio libre fuera de la arena: {x, y de encima, z}. */
    private int[] sitio(double min, double max, int sep) {
        for (int n = 0; n < 30; n++) {
            int i = U.ri(cx - hx - M, cx + hx + M), j = U.ri(cz - hz - M, cz + hz + M); double d = fuera(i, j); if (d < min || d > max || !tierra(i, j)) continue; boolean ok = true; for (int[] o : ocup) if (Math.hypot(o[0] - i, o[1] - j) < Math.max(sep, o[2])) { ok = false; break; } if (!ok) continue;
            if (sep > 1) ocup.add(new int[] { i, j, sep }); return new int[] { i, alt(i, j, d, Integer.parseInt(suelo()[3])) + 1, j };
        } return null;
    }
    private void menudo() {
        int[] p = sitio(2.5, M - 3, 1); if (p == null) return; int i = p[0], y = p[1], j = p[2];
        switch (a) {
            case "pradera": x.pon(i, y, j, U.uno("short_grass", "short_grass", "poppy", "dandelion", "oxeye_daisy", "cornflower", "azure_bluet", "short_grass")); break; case "bosque": x.pon(i, y, j, U.uno("fern", "fern", "short_grass", "brown_mushroom", "red_mushroom", "sweet_berry_bush[age=3]", "lily_of_the_valley")); break;
            case "desierto": x.pon(i, y, j, U.uno("dead_bush", "dead_bush", "cactus", "bone_block")); break; case "setas": x.pon(i, y, j, U.uno("red_mushroom", "brown_mushroom", "red_mushroom", "shroomlight")); break; case "nieve": x.pon(i, y, j, U.uno("snow[layers=2]", "snow[layers=4]", "snow[layers=1]", "ice")); break;
            case "nether": x.pon(i, y, j, U.uno("crimson_fungus", "crimson_roots", "crimson_roots", "nether_wart_block", "glowstone")); break; case "end": x.pon(i, y, j, U.uno("end_rod", "purple_stained_glass", "obsidian")); break; case "cerezos": x.pon(i, y, j, U.uno("pink_petals[flower_amount=4]", "pink_petals[flower_amount=3]", "short_grass", "pink_tulip", "allium")); break;
            case "cyber": x.pon(i, y - 1, j, U.uno("cyan_concrete", "magenta_concrete", "sea_lantern")); break; case "oceano": x.pon(i, y - 3, j, U.uno("sea_lantern", "tube_coral_block", "brain_coral_block", "fire_coral_block", "horn_coral_block", "bubble_coral_block")); if (U.R.nextInt(3) == 0) x.pon(i, y, j, "lily_pad"); break; default: break;
        }
    }
    private void grande() {
        int[] p = sitio(6.5, M - 4.5, a.equals("cyber") ? 6 : 5); if (p == null) return; int i = p[0], y = p[1], j = p[2];
        switch (a) {
            case "pradera": if (U.R.nextInt(5) == 0) roca(i, y, j, "stone,mossy_cobblestone,andesite", 1.8); else arbol(i, y, j, U.uno("oak", "oak", "birch"), U.ri(4, 6)); break; case "bosque": if (U.R.nextInt(6) == 0) roca(i, y, j, "mossy_cobblestone,cobblestone", 2); else if (U.R.nextInt(3) == 0) arbol(i, y, j, "dark_oak", U.ri(5, 7)); else pino(i, y, j, "spruce", U.ri(8, 13), false); break;
            case "desierto": if (U.R.nextInt(3) == 0) { obelisco(i, y, j); } else if (U.R.nextBoolean()) palmera(i, y, j); else { int h = U.ri(2, 4); for (int k = 0; k < h; k++) x.pon(i, y + k, j, "cactus"); } break; case "oceano": islote(i, j); break; case "setas": seta(i, y, j, U.R.nextBoolean(), U.ri(5, 9)); break; case "nieve": if (U.R.nextInt(3) == 0) aguja(i, y, j); else if (U.R.nextInt(5) == 0) muneco(i, y, j); else pino(i, y, j, "spruce", U.ri(7, 11), true); break;
            case "nether": if (U.R.nextInt(3) == 0) columna(i, y, j, "basalt[axis=y]", U.ri(4, 10)); else hongo(i, y, j); break; case "end": if (U.R.nextInt(3) > 0) pilar(i, y, j); else coro(i, y, j); break; case "cerezos": if (U.R.nextInt(6) == 0) farol(i, y, j); else cerezo(i, y, j); break; case "cyber": edificio(i, y, j); break; case "mercado": if (U.R.nextInt(5) == 0) arbol(i, y, j, "oak", 5); else puesto(i, y, j); break; default: break;
        }
    }
    /** Lo único de cada ambiente: pirámide, gradas, castillo de luces, torii… */
    private void propio() {
        switch (a) {
            case "desierto": for (int n = 0; n < 2; n++) { int e = n == 0 ? 1 : -1, r = 6, px = cx + e * (hx + M - 5), pz = cz + e * Math.min(hz, 12); for (int k = 0; k <= r; k++) for (int i = -r + k; i <= r - k; i++) for (int j = -r + k; j <= r - k; j++) if (Math.abs(i) == r - k || Math.abs(j) == r - k) if (fuera(px + i, pz + j) > 3) x.mez(px + i, g + 1 + k, pz + j, k == r ? "gold_block" : k % 3 == 2 ? "cut_sandstone" : "sandstone,smooth_sandstone"); for (int i = -r; i <= r; i++) for (int j = -r; j <= r; j++) for (int k = 0; k < 4; k++) if (fuera(px + i, pz + j) > 3) x.mez(px + i, g - k, pz + j, "sandstone"); } break;
            case "estadio": gradas(); break; case "cerezos": torii(cx, cz + hz + 8); torii(cx, cz - hz - 8); break; case "mercado": for (int e = -1; e <= 1; e += 2) for (int f = -1; f <= 1; f += 2) torre(cx + e * (hx + 6), cz + f * (hz + 6)); break;
            case "cyber": for (int i = cx - hx - M; i <= cx + hx + M; i++) for (int j = cz - hz - M; j <= cz + hz + M; j++) if (tierra(i, j)) { double d = fuera(i, j); if (Math.abs(d - 3) < .5) x.pon(i, g, j, "cyan_concrete"); else if (Math.abs(d - 5) < .5) x.pon(i, g, j, "magenta_concrete"); else if (d > 5 && (Math.floorMod(i, 8) == 0 || Math.floorMod(j, 8) == 0)) x.pon(i, g, j, "light_gray_concrete"); } break;
            case "nether": for (int n = 0; n < 5; n++) { int[] p = sitio(5, M - 5, 5); if (p == null) continue; for (int i = -2; i <= 2; i++) for (int j = -2; j <= 2; j++) if (Math.abs(i) + Math.abs(j) < 4) x.pon(p[0] + i, p[1] - 1, p[2] + j, Math.abs(i) + Math.abs(j) < 3 ? "lava" : "polished_blackstone"); } break;
            case "pradera": case "bosque": { int[] p = sitio(6, M - 5, 7); if (p != null) { for (int i = -3; i <= 3; i++) for (int j = -3; j <= 3; j++) if (i * i + j * j < 11) { x.pon(p[0] + i, p[1] - 1, p[2] + j, i * i + j * j < 8 ? "water" : "sand"); for (int k = 0; k < 4; k++) x.pon(p[0] + i, p[1] + k, p[2] + j, "air"); x.pon(p[0] + i, p[1] - 2, p[2] + j, "clay"); } x.pon(p[0] + 1, p[1], p[2], "lily_pad"); } break; } default: break;
        }
    }
    private void copa(int i, int y, int j, double r, double rh, String hoja) { int q = (int) Math.ceil(r); for (int u = -q; u <= q; u++) for (int v = -(int) Math.ceil(rh); v <= Math.ceil(rh); v++) for (int k = -q; k <= q; k++) if (u * u / (r * r) + v * v / (rh * rh) + k * k / (r * r) <= 1 + U.r(-.25, .1) && fuera(i + u, j + k) > 1.5) x.mez(i + u, y + v, j + k, hoja); }
    private void arbol(int i, int y, int j, String t, int h) { copa(i, y + h, j, t.equals("dark_oak") ? 3.2 : 2.6, 2.2, t + "_leaves[persistent=true]"); for (int k = -1; k < h; k++) x.pon(i, y + k, j, t + "_log"); }
    private void pino(int i, int y, int j, String t, int h, boolean nieve) { for (int k = 2; k <= h; k++) { double r = (h - k) * .32 * (k % 2 == 0 ? 1.25 : .75) + .6; int q = (int) Math.ceil(r); for (int u = -q; u <= q; u++) for (int v = -q; v <= q; v++) if (u * u + v * v <= r * r + .2 && fuera(i + u, j + v) > 1.5) { x.pon(i + u, y + k, j + v, t + "_leaves[persistent=true]"); if (nieve && k % 2 == 0) x.pon(i + u, y + k + 1, j + v, "snow[layers=2]"); } } for (int k = -1; k < h; k++) x.pon(i, y + k, j, t + "_log"); x.pon(i, y + h, j, t + "_leaves[persistent=true]"); }
    private void cerezo(int i, int y, int j) { int h = U.ri(4, 6), dx = U.uno(-1, 1), dz = U.uno(-1, 0, 1); copa(i + dx * 2, y + h + 1, j + dz * 2, 3.4, 2, "cherry_leaves[persistent=true]"); copa(i - dx, y + h, j - dz, 2.4, 1.6, "cherry_leaves[persistent=true]"); for (int k = -1; k < h; k++) x.pon(i + (k > 2 ? dx : 0), y + k, j + (k > 3 ? dz : 0), "cherry_log"); x.pon(i, y + 3, j, "cherry_log"); }
    private void palmera(int i, int y, int j) { int h = U.ri(5, 7), d = U.uno(-1, 1); for (int k = -1; k < h; k++) x.pon(i + (k > h / 2 ? d : 0), y + k, j, "stripped_jungle_log"); int px = i + d, py = y + h; x.pon(px, py, j, "jungle_leaves[persistent=true]"); for (int[] e : new int[][] { { 1, 0 }, { -1, 0 }, { 0, 1 }, { 0, -1 } }) for (int k = 1; k <= 3; k++) if (fuera(px + e[0] * k, j + e[1] * k) > 1.5) x.pon(px + e[0] * k, py - (k == 3 ? 1 : 0), j + e[1] * k, "jungle_leaves[persistent=true]"); x.pon(px, py - 1, j + 1, "cocoa[age=2,facing=north]"); }
    private void roca(int i, int y, int j, String q, double r) { int k = (int) Math.ceil(r); for (int u = -k; u <= k; u++) for (int v = -1; v <= k; v++) for (int w = -k; w <= k; w++) if (u * u + v * v * 1.3 + w * w <= r * r + U.r(-.8, .3)) x.mez(i + u, y + v, j + w, q); }
    private void seta(int i, int y, int j, boolean roja, int h) { for (int k = -1; k < h; k++) x.pon(i, y + k, j, "mushroom_stem"); if (roja) { for (int u = -2; u <= 2; u++) for (int v = -2; v <= 2; v++) { boolean b = Math.abs(u) == 2 || Math.abs(v) == 2; if (Math.abs(u) + Math.abs(v) == 4) continue; if (b) for (int k = 1; k <= 2; k++) x.mez(i + u, y + h - k, j + v, "red_mushroom_block,red_mushroom_block,red_mushroom_block,white_wool"); else x.mez(i + u, y + h, j + v, "red_mushroom_block,red_mushroom_block,white_wool"); } } else for (int u = -3; u <= 3; u++) for (int v = -3; v <= 3; v++) if (Math.abs(u) + Math.abs(v) < 6) x.pon(i + u, y + h, j + v, "brown_mushroom_block"); }
    private void hongo(int i, int y, int j) { int h = U.ri(5, 10); copa(i, y + h - 1, j, 2.7, 2, "nether_wart_block,nether_wart_block,nether_wart_block,shroomlight"); for (int k = -1; k < h; k++) x.pon(i, y + k, j, "crimson_stem"); }
    private void columna(int i, int y, int j, String b, int h) { for (int u = 0; u < 2; u++) for (int v = 0; v < 2; v++) for (int k = -1; k < h - U.ri(0, 3); k++) x.pon(i + u, y + k, j + v, b); }
    private void aguja(int i, int y, int j) { int h = U.ri(6, 13); for (int k = -1; k < h; k++) { double r = 1.9 * (1 - (double) k / h); for (int u = -2; u <= 2; u++) for (int v = -2; v <= 2; v++) if (u * u + v * v <= r * r) x.mez(i + u, y + k, j + v, "packed_ice,packed_ice,blue_ice"); } }
    private void muneco(int i, int y, int j) { x.pon(i, y, j, "snow_block"); x.pon(i, y + 1, j, "snow_block"); x.pon(i, y + 2, j, "carved_pumpkin[facing=" + (Math.abs(j - cz) - hz > Math.abs(i - cx) - hx ? (j > cz ? "north" : "south") : i > cx ? "west" : "east") + "]"); }
    private void obelisco(int i, int y, int j) { for (int u = -1; u <= 1; u++) for (int v = -1; v <= 1; v++) x.pon(i + u, y, j + v, "chiseled_sandstone"); for (int k = 1; k < 7; k++) x.pon(i, y + k, j, k % 3 == 0 ? "gold_block" : "cut_sandstone"); x.pon(i, y + 7, j, "gold_block"); }
    private void pilar(int i, int y, int j) { int h = U.ri(7, 16); for (int u = -1; u <= 1; u++) for (int v = -1; v <= 1; v++) if (Math.abs(u) + Math.abs(v) < 2) for (int k = -1; k < h; k++) x.mez(i + u, y + k, j + v, "obsidian,obsidian,obsidian,crying_obsidian"); x.pon(i, y + h, j, "pearlescent_froglight"); x.pon(i, y + h + 1, j, "end_rod"); }
    private void coro(int i, int y, int j) { int h = U.ri(3, 6); for (int k = 0; k < h; k++) x.pon(i, y + k, j, "purpur_pillar"); x.pon(i + 1, y + h - 1, j, "purpur_pillar"); x.pon(i + 1, y + h, j, "chorus_flower[age=5]"); x.pon(i, y + h, j - 1, "chorus_flower[age=5]"); x.pon(i, y + h - 1, j - 1, "purpur_pillar"); }
    private void farol(int i, int y, int j) { x.pon(i, y - 1, j, "stone_bricks"); x.pon(i, y, j, "stone_brick_wall"); x.pon(i, y + 1, j, "stone_brick_wall"); x.pon(i, y + 2, j, "shroomlight"); x.pon(i, y + 3, j, "stone_brick_slab"); }
    private void islote(int i, int j) { for (int u = -3; u <= 3; u++) for (int v = -3; v <= 3; v++) { double d = Math.hypot(u, v); if (d < 3.4 && tierra(i + u, j + v) && fuera(i + u, j + v) > 1.5) for (int k = -2; k <= 0; k++) x.pon(i + u, g + k, j + v, "sand"); if (d < 1.8) x.pon(i + u, g + 1, j + v, "sand"); } palmera(i, g + 2, j); }
    private void edificio(int i, int y, int j) { int w = U.ri(1, 2), h = U.ri(8, 26); String[] l = U.uno(new String[] { "cyan_stained_glass", "cyan_concrete" }, new String[] { "magenta_stained_glass", "magenta_concrete" }, new String[] { "yellow_stained_glass", "orange_concrete" }, new String[] { "light_blue_stained_glass", "blue_concrete" }); for (int u = -w; u <= w; u++) for (int v = -w; v <= w; v++) { if (fuera(i + u, j + v) < 3) continue; boolean esq = Math.abs(u) == w && Math.abs(v) == w; for (int k = 0; k < h; k++) if (Math.abs(u) == w || Math.abs(v) == w || k == h - 1) x.pon(i + u, y + k, j + v, k == h - 1 ? "gray_concrete" : esq ? (k % 6 == 5 ? l[1] : "black_concrete") : k % 3 == 2 ? "black_concrete" : U.R.nextInt(4) == 0 ? "sea_lantern" : l[0]); } for (int k = 0; k < 4; k++) x.pon(i, y + h + k, j, k == 3 ? "redstone_block" : "iron_bars"); }
    private void puesto(int i, int y, int j) { String[] c = U.uno(new String[] { "red", "white" }, new String[] { "blue", "white" }, new String[] { "yellow", "orange" }, new String[] { "lime", "white" }, new String[] { "purple", "pink" }); for (int u = -2; u <= 2; u++) for (int v = -1; v <= 1; v++) { if (fuera(i + u, j + v) < 2) return; } for (int u = -2; u <= 2; u += 4) for (int v = -1; v <= 1; v += 2) for (int k = 0; k < 3; k++) x.pon(i + u, y + k, j + v, "oak_fence"); for (int u = -2; u <= 2; u++) for (int v = -1; v <= 1; v++) x.pon(i + u, y + 3 + (v == 0 ? 1 : 0), j + v, ((u & 1) == 0 ? c[0] : c[1]) + "_wool"); for (int u = -1; u <= 1; u++) { x.pon(i + u, y, j, "barrel[facing=up]"); x.pon(i + u, y + 1, j, U.uno("pumpkin", "melon", "hay_block", "honey_block", "lantern", "cake", "flower_pot", "air")); } }
    private void torre(int i, int j) { for (int k = 0; k < 9; k++) for (int u = -1; u <= 1; u++) for (int v = -1; v <= 1; v++) if (Math.abs(u) + Math.abs(v) > 0) x.mez(i + u, g + 1 + k, j + v, "stone_bricks,stone_bricks,mossy_stone_bricks"); for (int k = 0; k < 3; k++) for (int u = -2 + k; u <= 2 - k; u++) for (int v = -2 + k; v <= 2 - k; v++) x.pon(i + u, g + 10 + k, j + v, "dark_oak_planks"); x.pon(i, g + 13, j, "lantern"); }
    private void torii(int i, int j) { for (int e = -1; e <= 1; e += 2) for (int k = 1; k <= 7; k++) x.pon(i + e * 3, g + k, j, k == 1 ? "black_concrete" : "red_concrete"); for (int u = -5; u <= 5; u++) { x.pon(i + u, g + 8, j, "red_concrete"); x.pon(i + u, g + 9, j, "black_concrete"); } for (int u = -4; u <= 4; u++) x.pon(i + u, g + 6, j, "red_concrete"); x.pon(i, g + 7, j, "gold_block"); for (int e = -1; e <= 1; e += 2) { x.pon(i + e * 2, g + 5, j, "lantern[hanging=true]"); } }
    private void gradas() {
        int n = M - 5; String[] ro = { "red_wool", "blue_wool", "yellow_wool", "lime_wool", "white_wool", "orange_wool", "light_blue_wool", "pink_wool" };
        for (int i = cx - hx - M; i <= cx + hx + M; i++) for (int j = cz - hz - M; j <= cz + hz + M; j++) { double d = Math.max(Math.abs(i - cx) - hx, Math.abs(j - cz) - hz); int k = (int) d - 3; if (k < 0 || k > n) continue; int y = g + 1 + k; boolean pas = Math.floorMod(i, 9) == 0 && Math.abs(j - cz) - hz >= d || Math.floorMod(j, 9) == 0 && Math.abs(i - cx) - hx >= d; for (int q = Math.max(g - 2, y - 3); q <= y; q++) x.pon(i, q, j, q == y ? (pas ? "smooth_quartz" : k % 2 == 0 ? "stone_bricks" : "polished_andesite") : "stone_bricks"); if (k == n) { x.pon(i, y + 1, j, "stone_brick_wall"); continue; } if (!pas && k % 2 == 0 && k > 0 && U.R.nextInt(100) < 62) { x.pon(i, y + 1, j, ro[U.R.nextInt(ro.length)]); x.pon(i, y + 2, j, U.uno("terracotta", "white_terracotta", "brown_terracotta", "orange_terracotta")); } }
        for (int e = -1; e <= 1; e += 2) for (int f = -1; f <= 1; f += 2) { int i = cx + e * (hx + M - 2), j = cz + f * (hz + M - 2); for (int k = 0; k < 26; k++) x.pon(i, g + k, j, "gray_concrete"); for (int u = -2; u <= 2; u++) for (int v = 0; v < 3; v++) x.pon(i + (hx > hz ? 0 : u), g + 26 + v, j + (hx > hz ? u : 0), Math.abs(u) == 2 || v == 1 && u == 0 ? "gray_concrete" : "sea_lantern"); }
    }
    /** Horizonte lejano para los modos en los que se construye en el vacío: no se puede llegar a por materiales gratis. */
    private void nubes() {
        for (int n = 0; n < 24; n++) { double an = n * Math.PI / 12 + U.r(-.1, .1), d = U.r(70, 88); int i = cx + (int) (Math.cos(an) * d), j = cz + (int) (Math.sin(an) * d), y = g + U.ri(-16, 20), k = U.ri(4, 7); if (n % 6 == 3) { isla(i, g + U.ri(-10, 6), j, 6); continue; } for (int q = 0; q < 3; q++) { double r = k * U.r(.5, .85); int ox = U.ri(-k, k), oz = U.ri(-3, 3), c = (int) Math.ceil(r); for (int u = -c; u <= c; u++) for (int v = 0; v < 4; v++) for (int w = -c; w <= c; w++) if (u * u + v * v * 4 + w * w < r * r && Math.max(Math.abs(i + ox + u - cx), Math.abs(j + oz + w - cz)) > 62) x.pon(i + ox + u, y + v, j + oz + w, "snow_block"); } }
    }
    private void isla(int i, int y, int j, int r) {
        for (int u = -r; u <= r; u++) for (int w = -r; w <= r; w++) { double q = Math.hypot(u, w) + U.r(-.5, .5); if (q > r) continue; x.pon(i + u, y, j + w, "grass_block"); for (int v = 1; v <= (r - q) * 1.4 + 1; v++) x.mez(i + u, y - v, j + w, v < 3 ? "dirt" : "stone,andesite"); }
        arbol(i, y + 1, j, "oak", 6); cerezo(i + 3, y + 1, j - 3); for (int v = 0; v < 18; v++) x.pon(i - r + 1, y - v, j, "light_blue_stained_glass");
    }
    /** Nubes e islitas alrededor, sin suelo bajo la arena. */
    private void cielo() {
        for (int n = 0; n < Math.min(34, 12 + (hx + hz) / 6); n++) { double an = U.r(0, 6.28), d = U.r(9, 30); int i = cx + (int) (Math.cos(an) * (hx + d)), j = cz + (int) (Math.sin(an) * (hz + d)), y = g + U.ri(-16, 22); if (fuera(i, j) < 7) continue; int k = U.ri(3, 6); for (int q = 0; q < 3; q++) { double r = k * U.r(.5, .8); int ox = U.ri(-k, k), oz = U.ri(-2, 2), c = (int) Math.ceil(r); for (int u = -c; u <= c; u++) for (int v = 0; v < 3; v++) for (int w = -c; w <= c; w++) if (u * u + v * v * 4 + w * w < r * r && fuera(i + ox + u, j + oz + w) > 4) x.mez(i + ox + u, y + v, j + oz + w, "white_wool,white_wool,snow_block,white_stained_glass"); } }
        for (int n = 0; n < 7; n++) { double an = n * .9 + U.r(0, .4), d = U.r(14, 26); int i = cx + (int) (Math.cos(an) * (hx + d)), j = cz + (int) (Math.sin(an) * (hz + d)), y = g + U.ri(-9, 9); if (fuera(i, j) < 9) continue; for (int u = -4; u <= 4; u++) for (int w = -4; w <= 4; w++) { double q = Math.hypot(u, w) + U.r(-.4, .4); if (q > 4) continue; x.pon(i + u, y, j + w, "grass_block"); for (int v = 1; v <= 5 - q; v++) x.mez(i + u, y - v, j + w, v < 2 ? "dirt" : "stone,andesite"); } int gg = g; g = y - 1; if (U.R.nextBoolean()) arbol(i, y + 1, j, U.uno("oak", "birch"), 5); else { cerezo(i, y + 1, j); } g = gg; if (U.R.nextInt(3) == 0) for (int v = 0; v < 14; v++) x.pon(i + 3, y - v, j, "light_blue_stained_glass"); }
    }
}
