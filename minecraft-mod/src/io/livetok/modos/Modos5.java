package io.livetok.modos;

import io.livetok.mod.*;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.HashMap;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

import io.livetok.mc.Bukkit;
import io.livetok.mc.Chunk;
import io.livetok.mc.Location;
import io.livetok.mc.Material;
import io.livetok.mc.World;
import io.livetok.mc.block.Block;
import io.livetok.mc.block.data.BlockData;
import io.livetok.mc.entity.BlockDisplay;
import io.livetok.mc.entity.Creeper;
import io.livetok.mc.entity.Entity;
import io.livetok.mc.entity.LivingEntity;
import io.livetok.mc.entity.Player;
import io.livetok.mc.entity.TNTPrimed;
import io.livetok.mc.entity.Zombie;
import io.livetok.mc.event.block.Action;
import io.livetok.mc.event.entity.ProjectileHitEvent;
import io.livetok.mc.event.player.PlayerInteractEvent;
import io.livetok.mc.inventory.ItemStack;
import io.livetok.mc.util.Vector;

/** Quinto grupo: BedrockBox, Caos y TntBox. */
final class Modos5 {
    private Modos5() {}

    // ====================================================================== BEDROCKBOX
    /** Caja de bedrock en creativo: pongas lo que pongas, cada fila se convierte en su mineral (de abajo arriba: hierro, oro, diamante, esmeralda y netherite). Se gana con la última capa completa: los huecos de más abajo no cuentan. */
    static final class Caja extends Modo {
        static final String[] MIN = { "iron_block", "gold_block", "diamond_block", "emerald_block", "netherite_block" }, NOM = { "hierro", "oro", "diamante", "esmeralda", "netherite" }, COL = { "#e8e8e8", "#ffd84d", "#5ef2ff", "#4dff8a", "#b08a8a" };
        int a, h, p0, p1, llenos, total, pincel; int[] fila = new int[0]; boolean[] hecha = new boolean[0]; int tapa;
        @Override boolean creativo() { return true; }
        @Override void medidas() { a = op("ancho"); mide(op("alto")); p0 = -(a / 2); p1 = p0 + a - 1; ax = az = a / 2 + 4; pincel = 0; tapa = 60 + 24; }
        void mide(int n) { h = n; fila = new int[h]; hecha = new boolean[h]; }
        /** Hasta 15 de alto cada mineral ocupa tres filas; en cajas más bajas o más altas se reparten en partes iguales. */
        int nivel(int y) { return h < 9 ? Math.min(2, y * 3 / h) : h <= 15 ? Math.min(4, y / 3) : Math.min(4, y * 5 / h); }
        BlockData capa(int y) { return U.b(MIN[nivel(y)]); }
        double c() { return (p0 + p1) / 2.0 + .5; }
        @Override void construir() {
            caja(p0 - 1, -1, p0 - 1, p1 + 1, -1, p1 + 1, "bedrock"); hueca(p0 - 1, 0, p0 - 1, p1 + 1, h - 1, p1 + 1, "bedrock"); hueca(p0 - 1, h, p0 - 1, p1 + 1, tapa, p1 + 1, "barrier");
        }
        @Override Location inicio() { int m = (p0 + p1) / 2; return loc(m + .5, tope(m, m), m + .5); }
        int tope(int x, int z) { for (int y = h + 1; y > 0; y--) if (!aire(bl(x, y - 1, z))) return y; return 0; }
        boolean en(Block b) { int x = b.getX() - X, y = b.getY() - Y, z = b.getZ() - Z; return x >= p0 && x <= p1 && z >= p0 && z <= p1 && y >= 0 && y < h; }
        @Override void equipar(Player p) { String[] q = { "stone", "oak_planks", "bricks", "white_wool", "glass", "glowstone", "melon", "slime_block", "sponge" }; for (int i = 0; i < q.length; i++) rellena(p, i, U.it(q[i], 64)); }
        @Override void empezar() {
            hecha = new boolean[h]; cuenta(false); if (rotulos.isEmpty()) letreros();
        }
        final List<Entity> rotulos = new ArrayList<>();
        /** Nombre de cada mineral en las cuatro paredes, a la altura de sus filas. */
        void letreros() {
            for (Entity e : rotulos) e.remove(); rotulos.clear();
            for (int n = 0; n < MIN.length; n++) { int y0 = -1, y1 = -1; for (int y = 0; y < h; y++) if (nivel(y) == n) { if (y0 < 0) y0 = y; y1 = y; } if (y0 < 0) continue; double y = (y0 + y1 + 1) / 2.0 - .2, k = c(), s = Math.min(2.4, .8 + (y1 - y0) * .5);
                double[][] q = { { k, p0 + .03, 0 }, { k, p1 + .97, 180 }, { p0 + .03, k, -90 }, { p1 + .97, k, 90 } }; for (double[] o : q) { var e = m.cartel(loc(o[0], y, o[1]), "<" + COL[n] + "><bold>" + m.est(NOM[n]) + "</bold>", s); e.setBillboard(io.livetok.mc.entity.Display.Billboard.FIXED); Location l = e.getLocation(); l.setYaw((float) o[2]); e.teleport(l); rotulos.add(e); } }
        }
        void cuenta(boolean avisa) {
            int n = 0; for (int y = 0; y < h; y++) { int k = 0; for (int x = p0; x <= p1; x++) for (int z = p0; z <= p1; z++) if (!aire(bl(x, y, z))) k++; fila[y] = k; n += k; boolean ok = k == a * a; if (ok && !hecha[y] && avisa) lista(y); hecha[y] = ok; } llenos = n; total = a * a * h;
        }
        /** Una fila entera terminada: brillo por el borde, nota más aguda cuanto más arriba y aviso al completar el mineral. */
        void lista(int y) {
            int n = nivel(y); Location c = loc(c(), y + 1.05, c()); U.son(c, "block.amethyst_block.chime", 2, .7 + .9 * y / h); U.son(c, "block.note_block.chime", 1.4, .7 + .9 * y / h); double r = a / 2.0;
            for (int i = 0; i < a * 4; i++) { double q = (i % a) + .5 - r; int l = i / a; U.polvo(c.clone().add(l == 0 ? q : l == 1 ? r - .2 : l == 2 ? q : .2 - r, .1, l == 0 ? r - .2 : l == 1 ? q : l == 2 ? .2 - r : q), U.color(COL[n]), 1.6, 2, .05); }
            Red.onda(c, r * 1.2, 16, COL[n]); boolean todo = true; for (int k = 0; k < h; k++) if (nivel(k) == n && fila[k] < a * a) todo = false;
            if (todo && m.cuenta < 0) { for (Player p : m.jugs()) { m.titulo(p, "<" + COL[n] + "><bold>" + NOM[n].toUpperCase() + "</bold>", "<white>" + m.est("completo"), 2, 26, 8); U.sonP(p, "entity.player.levelup", 1, 1 + n * .15); } U.par(c, "firework", 60, r * .5, .12); }
        }
        @Override void tick() {
            if (t % Math.max(4, total / 2500) == 0) cuenta(true); if (pincel > 0) pincel--;
            if (t % 5 == 0) rotulo("n", loc(c(), h + 4.5, c()), m.cuenta >= 0 ? "<#ff5a5a><bold>" + (m.num + 1) + "</bold>" : m.grad("<bold>" + (listo() ? 100 : total == 0 ? 0 : (int) (llenos * 100L / total)) + "%</bold>"), Math.min(9, 4 + a * .15));
            for (Player p : m.jugs()) { Location l = p.getLocation(); double x = l.getX() - X, z = l.getZ() - Z, y = l.getY() - Y; if (x < p0 - .3 || x > p1 + 1.3 || z < p0 - .3 || z > p1 + 1.3 || y < -1 || y > h + 22) { l.setX(X + U.lim(x, p0 + .5, p1 + .5)); l.setZ(Z + U.lim(z, p0 + .5, p1 + .5)); l.setY(Y + U.lim(y, 0, h + 20)); if (y < 0) l = inicio(); m.lleva(p, l); } }
            if (t % 40 == 0) for (Entity e : w.getEntities()) if (e.getType().name().equals("ITEM")) e.remove();
        }
        @Override int limite() { return Y - 6; }
        /** Solo importa la última capa: da igual si más abajo queda algún hueco. */
        @Override boolean listo() { return total > 0 && fila[h - 1] >= a * a; }
        @Override double progreso() { return listo() ? 1 : (double) llenos / Math.max(1, total); }
        @Override String estado() { return llenos + "<gray>/" + total; }
        /** Fila por la que vas: la que sigue a la más alta que tienes completa. */
        int va() { for (int y = h - 1; y >= 0; y--) if (fila[y] >= a * a) return Math.min(y + 1, h - 1); return 0; }
        @Override void lineas(List<String> l) { int y = va(); l.add(m.dato("caja", a + "×" + a + "×" + h)); l.add(m.dato("fila", (y + 1) + "<gray>/" + h + " <" + COL[nivel(y)] + ">" + m.est(NOM[nivel(y)]))); l.add(m.dato("bloques", llenos + "<gray>/" + total)); }
        @Override boolean pone(Player p, Block b) { return en(b); }
        @Override void puesto(Player p, Block b) {
            int x = b.getX() - X, y = b.getY() - Y, z = b.getZ() - Z, g = Math.max(pincel > 0 ? 3 : 1, op("pincel")), k = (g - 1) / 2;
            m.luego(1, () -> {
                for (int i = -k; i < g - k; i++) for (int j = -k; j < g - k; j++) { Block q = bl(x + i, y, z + j); if (en(q) && (aire(q) || i == 0 && j == 0)) q.setBlockData(capa(y), false); }
                for (int[] d : new int[][] { { 1, 0, 0 }, { -1, 0, 0 }, { 0, 1, 0 }, { 0, -1, 0 }, { 0, 0, 1 }, { 0, 0, -1 } }) { Block q = bl(x + d[0], y + d[1], z + d[2]); if (en(q) && !aire(q) && q.getType() != capa(y + d[1]).getMaterial()) q.setBlockData(capa(y + d[1]), false); }
                int n = nivel(y); Location c = b.getLocation().add(.5, .5, .5); U.polvo(c, U.color(COL[n]), 1.1, 6, .45); U.son(c, n == 2 || n == 3 ? "block.amethyst_block.place" : n == 4 ? "block.netherite_block.place" : "block.metal.place", .8, .8 + y * .5 / h); saca();
            });
        }
        /** Si un bloque aparece encima del jugador, lo sube en vez de dejarlo atrapado. */
        void saca() { for (Player p : m.jugs()) { Location l = p.getLocation(); if (aire(l.getBlock()) && aire(l.clone().add(0, 1, 0).getBlock())) continue; int y = l.getBlockY() - Y; while (y < h + 2 && !(aire(bl(l.getBlockX() - X, y, l.getBlockZ() - Z)) && aire(bl(l.getBlockX() - X, y + 1, l.getBlockZ() - Z)))) y++; l.setY(Y + y); m.lleva(p, l); } }
        @Override boolean rompible(Block b) { return en(b) && !aire(b); }
        /** Solo se colocan bloques: ni cubos, ni huevos, ni mecheros. */
        @Override void clic(PlayerInteractEvent e) { if (e.getAction() != Action.RIGHT_CLICK_BLOCK && e.getAction() != Action.RIGHT_CLICK_AIR) return; ItemStack i = e.getPlayer().getInventory().getItemInMainHand(); if (i != null && !i.getType().isAir() && !i.getType().isBlock()) e.setCancelled(true); }
        @Override Location blanco() { Player p = m.jug(); return loc(U.r(p0 + .5, p1 + .5), p == null ? 0 : U.lim(p.getLocation().getY() - Y, 0, h), U.r(p0 + .5, p1 + .5)); }
        @Override Location centro() { return loc(c(), 1, c()); }
        @Override double radioArena() { return a / 2.0; }
        @Override double empuje() { return .55; }
        int filaLibre() { for (int y = 0; y < h; y++) for (int x = p0; x <= p1; x++) for (int z = p0; z <= p1; z++) if (aire(bl(x, y, z))) return y; return -1; }
        int filaAlta() { for (int y = h - 1; y >= 0; y--) for (int x = p0; x <= p1; x++) for (int z = p0; z <= p1; z++) if (!aire(bl(x, y, z))) return y; return -1; }
        void fila(int y, boolean pon) {
            int cada = Math.max(6, a * a / 40); for (int x = p0; x <= p1; x++) for (int z = p0; z <= p1; z++) { Block b = bl(x, y, z); if (pon) { if (aire(b)) b.setBlockData(capa(y), false); } else if (!aire(b)) { if (U.R.nextInt(cada) == 0) m.escombro(b.getLocation().add(.5, .5, .5), b.getBlockData(), loc(c(), y - 1, c())); b.setBlockData(U.AIRE, false); } }
            if (pon) saca(); U.son(loc(c(), y, c()), pon ? "block.amethyst_block.place" : "block.stone.break", 1.6, .7 + .8 * y / h);
        }
        @Override boolean efecto(String e, int n, String by) {
            switch (e) {
                case "llenar": { int[] k = { 0 }; m.cada(4, 4000, q -> { int y = filaLibre(); if (y < 0 || k[0]++ >= n) return false; fila(y, true); return true; }); return true; }
                case "bloques": { int[] k = { 0 }; m.cada(1, 4000, q -> { for (int i = 0; i < Math.max(1, n / 40); i++) { int y = filaLibre(); if (y < 0 || k[0]++ >= n) return false; List<Block> l = new ArrayList<>(); for (int x = p0; x <= p1; x++) for (int z = p0; z <= p1; z++) if (aire(bl(x, y, z))) l.add(bl(x, y, z)); Block b = l.get(U.R.nextInt(l.size())); b.setBlockData(capa(y), false); U.polvo(b.getLocation().add(.5, 1, .5), U.color(COL[nivel(y)]), 1.2, 4, .3); if (k[0] % 3 == 0) U.son(b.getLocation(), "block.metal.place", .7, 1.3); } saca(); return true; }); return true; }
                case "vaciar": { int[] k = { 0 }; m.cada(5, 4000, q -> { int y = filaAlta(); if (y < 0 || k[0]++ >= n) return false; fila(y, false); return true; }); return true; }
                case "reventar": m.cada(2, h * 2 + 2, q -> { int y = h - 1 - q / 2; if (y < 0) return false; fila(y, false); Location c = loc(c(), y, c()); U.par(c, "explosion", 6, a * .25, 0); if (y % 3 == 0) { U.son(c, "entity.generic.explode", 1, 1.3); Red.onda(c, a * .7, 14, "#ff9d2e"); } return true; }); return true;
                case "pincel": pincel = Math.max(pincel, 0) + n * 20; return true;
                case "crecer": case "encoger": {
                    int nh = U.lim(h + (e.equals("crecer") ? n : -n), 1, 60), era = h; if (nh == era) return true; for (int y = nh; y < era; y++) fila(y, false); hueca(p0 - 1, Math.min(nh, era), p0 - 1, p1 + 1, Math.max(nh, era) - 1, p1 + 1, nh > era ? "bedrock" : "barrier");
                    m.forzados.put("alto", nh); mide(nh); for (int y = 0; y < h; y++) for (int x = p0; x <= p1; x++) for (int z = p0; z <= p1; z++) { Block b = bl(x, y, z); if (!aire(b) && b.getType() != capa(y).getMaterial()) b.setBlockData(capa(y), false); }
                    cuenta(false); letreros(); U.son(inicio(), "block.piston.extend", 2, .6); return true;
                }
                default: return false;
            }
        }
        @Override void reiniciar() { super.reiniciar(); rotulos.clear(); for (int y = 0; y < h; y++) for (int x = p0; x <= p1; x++) for (int z = p0; z <= p1; z++) { Block b = bl(x, y, z); if (!aire(b)) b.setBlockData(U.AIRE, false); } pincel = 0; }
    }

    // ====================================================================== CAOS
    /** Tu mundo normal con una ruleta: cada pocos segundos sale un desastre al azar, cada vez más fuerte. */
    static final class Caos extends Modos4.Real {
        /** efecto · cantidad en el nivel 1 · cantidad en el nivel 10 · nivel mínimo */
        static final Object[][] D = { { "tnt", 3, 25, 1 }, { "meteorito", 2, 16, 1 }, { "rayo", 3, 24, 1 }, { "zombie", 3, 14, 1 }, { "skeleton", 2, 10, 1 }, { "creeper", 1, 8, 1 }, { "yunques", 5, 30, 1 }, { "flechas", 6, 40, 1 }, { "telarana", 5, 20, 1 }, { "lanzar", 1, 3, 1 }, { "luna", 8, 20, 1 }, { "lento", 6, 15, 1 }, { "guante", 1, 5, 1 }, { "pelota", 1, 6, 1 }, { "tntpasos", 5, 25, 1 }, { "enderman", 1, 5, 1 }, { "calabaza", 6, 15, 1 },
            { "tornado", 8, 20, 2 }, { "terremoto", 6, 15, 2 }, { "tormenta", 8, 25, 2 }, { "murcielago", 1, 3, 2 }, { "gato", 6, 16, 2 }, { "garra", 2, 8, 2 }, { "witch", 1, 4, 2 }, { "blaze", 1, 5, 2 }, { "supertnt", 6, 20, 2 }, { "gusano", 1, 4, 2 }, { "tiburon", 1, 5, 2 }, { "prision", 5, 12, 2 }, { "ciego", 5, 10, 2 }, { "pisoton", 2, 8, 2 },
            { "volcan", 6, 16, 3 }, { "agujero", 5, 12, 3 }, { "dragon", 1, 3, 3 }, { "megacreeper", 1, 4, 3 }, { "ovni", 8, 16, 3 }, { "ravager", 1, 3, 3 }, { "zeus", 1, 3, 3 }, { "bombardero", 1, 4, 3 }, { "megameteorito", 1, 3, 4 }, { "tsunami", 1, 3, 4 }, { "laser", 1, 4, 4 }, { "nuke", 1, 2, 5 }, { "warden", 1, 1, 6 },
            { "curar", 1, 1, 1 }, { "rapido", 12, 12, 1 }, { "salto", 12, 12, 1 }, { "burbuja", 10, 10, 1 }, { "misteriobueno", 1, 2, 1 }, { "fiesta", 6, 6, 1 } };
        int sig, prisa, calma, dobles, subido, hechos; String va = "", antes = ""; int vaN;
        @Override void empezar() { sig = op("cada") * 20; prisa = calma = dobles = subido = hechos = 0; va = ""; }
        int nivel() { return U.lim(op("nivel") + subido + t / 1500, 1, 10); }
        void elige() { List<Object[]> l = new ArrayList<>(); for (Object[] q : D) if ((int) q[3] <= nivel() && !q[0].equals(antes)) l.add(q); Object[] q = l.get(U.R.nextInt(l.size())); va = antes = (String) q[0]; vaN = (int) Math.round((int) q[1] + ((int) q[2] - (int) q[1]) * (nivel() - 1) / 9.0); }
        @Override void tick() {
            if (prisa > 0) prisa--; if (calma > 0 && va.isEmpty()) { calma--; return; }
            sig -= prisa > 0 && va.isEmpty() ? 3 : 1;
            if (va.isEmpty() && sig <= 60) { sig = 60; elige(); JsonRuleta(); }
            if (!va.isEmpty() && sig > 0) { int k = 60 - sig; if (k < 45 ? k % 3 == 0 : k == 45) { boolean ya = k >= 45; String s = ya ? m.nombre(va) : m.nombre((String) D[U.R.nextInt(D.length)][0]); for (Player p : m.jugs()) { if (!Red.tiene(p)) m.titulo(p, "<" + (ya ? "#ffffff" : "#8a8a8a") + "><bold>" + s + "</bold>", ya && vaN > 1 ? "<white>×" + vaN : "", 0, ya ? 26 : 6, ya ? 6 : 0); U.sonP(p, ya ? "block.note_block.bell" : "block.note_block.hat", .9, ya ? 1.6 : .8 + k * .02); } } }
            if (sig > 0) return; String e = va; int n = vaN; va = ""; hechos++; int v = dobles > 0 ? 2 : 1; if (dobles > 0) dobles--; for (int i = 0; i < v; i++) m.luego(1 + i * 25, () -> m.lanza(e, n, "")); sig = op("cada") * 20;
        }
        private void JsonRuleta() { com.google.gson.JsonObject o = new com.google.gson.JsonObject(); com.google.gson.JsonArray a = new com.google.gson.JsonArray(); for (int i = 0; i < 24; i++) a.add(i == 20 ? m.nombre(va) : m.nombre((String) D[U.R.nextInt(D.length)][0])); o.add("l", a); o.addProperty("i", 20); o.addProperty("n", vaN); o.addProperty("t", 45); o.addProperty("c1", m.c1()); o.addProperty("c2", m.c2()); for (Player p : m.jugs()) Red.manda(p, "ruleta", o); }
        int seg() { return Math.max(0, op("minutos") * 60 - t / 20); }
        @Override boolean listo() { return op("minutos") > 0 && seg() <= 0; }
        @Override double progreso() { return 1 - U.lim(sig / (op("cada") * 20.0), 0, 1); }
        @Override String estado() { return calma > 0 && va.isEmpty() ? m.est("calma") + " " + (calma / 20 + 1) + " s" : !va.isEmpty() ? m.est("¡ahí viene!") : m.est("desastre en") + " <white>" + (sig / (prisa > 0 ? 60 : 20) + 1) + " s"; }
        @Override void lineas(List<String> l) { l.add(m.dato("nivel", nivel() + "<gray>/10")); l.add(m.dato("desastres", hechos)); l.add(op("minutos") > 0 ? m.dato("faltan", U.reloj(seg())) : m.dato("vivo", U.reloj(t / 20))); }
        @Override boolean efecto(String e, int n, String by) {
            switch (e) {
                case "desastre": for (int i = 0; i < U.lim(n, 1, 20); i++) m.luego(1 + i * 30, () -> { String era = va; int k = vaN; elige(); String q = va; int c = vaN; va = era; vaN = k; m.lanza(q, c, by); }); return true;
                case "prisa": prisa += n * 20; U.sonP(m.jug(), "block.note_block.bell", 1, 2); return true; case "calma": calma += n * 20; U.sonP(m.jug(), "block.amethyst_block.chime", 1, 1); return true;
                case "doble": dobles += n; m.fx.num("×2", "#ff5edb"); return true; case "subirnivel": subido += n; m.fx.num("NIVEL " + nivel(), "#ff6b6b"); return true; case "bajarnivel": subido -= n; m.fx.num("NIVEL " + nivel(), "#7dff8a"); return true;
                case "criaturas": for (int i = 0; i < U.lim(n, 1, 40); i++) { int q = i; m.luego(1 + i * 3, () -> { LivingEntity x = mob(U.uno("zombie", "skeleton", "spider", "creeper", "husk", "stray", "slime", "vindicator", "pillager"), lado(1, 2.6), q == 0 ? by : ""); objetivo(x, m.jug()); }); } return true;
                default: return false;
            }
        }
    }

    // ====================================================================== TNTBOX
    /** Un mundo entero de TNT: si explota una sola, explota todo y la ronda vuelve a empezar sola. */
    static final class TntBox extends Modo {
        static final int PASO = 704; static int zona = (int) (System.currentTimeMillis() / 1000 % 5000);
        int capas, estallada, sigX; boolean detonado; final List<Chunk> prox = new ArrayList<>(); final Map<Block, BlockData> isla = new LinkedHashMap<>(); final Map<java.util.UUID, Integer> salto = new HashMap<>();
        static int nueva() { zona = (zona + 1) % 9000; return 320 + zona * PASO; }
        @Override World mundo() { return Bukkit.getWorld("livetok:tntbox"); }
        @Override boolean conPaisaje() { return false; }
        @Override int carga() { return 6; }
        @Override String textoObra() { return "cargando"; }
        @Override void medidas() { capas = op("capas"); Mundos.tntCapas = capas; X = nueva(); Y = Mundos.TNT_ALTO + 1; Z = 0; ax = az = 14; }
        @Override void construir() {}
        @Override int limite() { return detonado ? Y - 400 : Y - capas - 12; }
        @Override int pausaPerder() { return detonado ? 70 : 50; }
        @Override Location inicio() { return sitio(loc(.5, 0, .5)); }
        boolean tnt(int x, int y, int z) { return w.getBlockAt(x, y, z).getType() == Material.TNT; }
        /** El suelo entero más cercano a un punto, para reaparecer sin caer en un agujero. */
        Location sitio(Location c) {
            for (int r = 0; r < 90; r += 3) for (int k = 0, n = r == 0 ? 1 : 10; k < n; k++) { double g = U.r(0, 6.283); int x = c.getBlockX() + (int) (Math.cos(g) * r), z = c.getBlockZ() + (int) (Math.sin(g) * r); boolean ok = true; for (int i = -3; i <= 3 && ok; i += 3) for (int j = -3; j <= 3 && ok; j += 3) if (!tnt(x + i, Y - 1, z + j)) ok = false; if (ok && aire(w.getBlockAt(x, Y, z)) && aire(w.getBlockAt(x, Y + 1, z))) return new Location(w, x + .5, Y, z + .5, c.getYaw(), 0); }
            return new Location(w, X + .5, Y + 1, Z + .5);
        }
        @Override void equipar(Player p) {
            rellena(p, 0, U.it("netherite_sword", 1, m.grad("<bold>Fuera de aquí</bold>"), "KNOCKBACK:2", "SHARPNESS/DAMAGE_ALL:5")); rellena(p, 1, U.it("bow", 1, m.grad("<bold>Arco sin fin</bold>"), "INFINITY/ARROW_INFINITE:1", "POWER/ARROW_DAMAGE:4", "PUNCH/ARROW_KNOCKBACK:1")); rellena(p, 2, U.it("feather", 1, m.grad("<bold>Impulso</bold>") + " <gray>(clic derecho)")); rellena(p, 9, U.it("arrow", 1)); U.atr(p, "STEP_HEIGHT", 1.1);
        }
        @Override void empezar() { detonado = false; estallada = 0; salto.clear(); isla.clear(); sigX = 0; m.luego(40, this::precarga); for (Player p : m.jugs()) m.burbuja.put(p.getUniqueId(), m.tick + 60); }
        /** La zona de la siguiente ronda se prepara mientras juegas, así volver a empezar es inmediato. */
        void precarga() { sigX = nueva(); int k = carga(); for (int i = -k; i <= k; i++) for (int j = -k; j <= k; j++) w.getChunkAtAsync((sigX >> 4) + i, j).whenComplete((c, e) -> { if (c != null && m.modo == this) { c.fija(); trozos.add(c); prox.add(c); } }); }
        @Override void reiniciar() { super.reiniciar(); detonado = false; isla.clear(); for (Chunk c : new ArrayList<>(trozos)) if (!prox.contains(c)) { c.suelta(); trozos.remove(c); } prox.clear(); X = sigX == 0 ? nueva() : sigX; }
        int seg() { return Math.max(0, op("minutos") * 60 - t / 20); }
        @Override boolean listo() { return op("minutos") > 0 && seg() <= 0; }
        @Override double progreso() { return op("minutos") > 0 ? 1 - seg() / (op("minutos") * 60.0) : 1; }
        @Override String estado() { return op("minutos") > 0 ? U.reloj(seg()) : U.reloj(t / 20); }
        int vivos() { int n = 0; for (Entity e : m.ents) if (e instanceof LivingEntity && !(e instanceof Player) && e.isValid()) n++; return n; }
        @Override void lineas(List<String> l) { l.add(m.dato(op("minutos") > 0 ? "aguanta" : "vivo", estado())); l.add(m.dato("tnt explotada", String.format("%,d", estallada).replace(',', '.'))); l.add(m.dato("criaturas", vivos())); }
        @Override void caer(Player p) {
            Location l = p.getLocation(); U.sonP(p, "entity.player.attack.sweep", 1, .5); if (m.pierdeVida("caíste al vacío")) { m.lleva(p, sitio(l)); return; } m.lleva(p, sitio(l)); m.burbuja.put(p.getUniqueId(), m.tick + 70); U.par(p.getLocation().add(0, 1, 0), "totem_of_undying", 50, .4, .4);
        }
        @Override boolean rompible(Block b) { return b.getType() == Material.TNT; }
        @Override boolean rompe(Player p, Block b) { return false; }
        @Override double empuje() { return .95; }
        @Override double radioArena() { return 13; }
        @Override Location blanco() { Player p = m.jug(); Location l = p == null ? inicio() : p.getLocation(); l.add(U.r(-4, 4), 0, U.r(-4, 4)); return l; }
        /** Punto a cierta distancia del jugador, siempre sobre suelo que aún existe. */
        Location lado(double a, double b) { Player p = m.jug(); Location c = p == null ? inicio() : p.getLocation(); for (int i = 0; i < 24; i++) { double g = U.r(0, 6.283), r = U.r(a, b); Location l = c.clone().add(Math.cos(g) * r, 0, Math.sin(g) * r); if (tnt(l.getBlockX(), Y - 1, l.getBlockZ())) { l.setY(Y); return l; } } return sitio(c); }
        // ---------- explosiones ----------
        static final int VUELO = 36;
        /** Abre un cráter irregular. Un golpe pequeño solo rompe el suelo; si es fuerte enciende la TNT, y con una que explote se va el mundo entero. */
        @Override int impacto(Location c, double r, String by) {
            int q = (int) Math.ceil(r) + 1, n = 0; List<Location> rotos = new ArrayList<>(); double s = U.r(0, 99);
            for (int x = -q; x <= q; x++) for (int z = -q; z <= q; z++) { double g = r * (.8 + .35 * U.ruido(s + x * .55, s + z * .55)); for (int y = Math.max(-q, Y - capas - c.getBlockY()); y <= q; y++) { if (x * x + y * y * 1.3 + z * z > g * g) continue; Block b = w.getBlockAt(c.getBlockX() + x, c.getBlockY() + y, c.getBlockZ() + z); if (b.getType() != Material.TNT) continue; b.setBlockData(U.AIRE, false); n++; if (rotos.size() < 400) rotos.add(b.getLocation().add(.5, .5, .5)); } }
            estallada += n; if (n > 0) { for (int i = 0; i < Math.min(8, n / 6 + 1); i++) m.escombro(rotos.get(U.R.nextInt(rotos.size())), U.b("tnt"), c); if (r >= 2.2) for (int i = 0, k = Math.min((int) (r * 1.2), VUELO - m.tnts.size()); i < k; i++) { Location l = rotos.get(U.R.nextInt(rotos.size())); l.setY(Math.max(l.getY(), c.getY())); Vector v = U.plano(l.toVector().subtract(c.toVector())).multiply(U.r(.12, .34)).setY(U.r(.35, .75)); TNTPrimed t = m.tnt(l, "", U.ri(20, 48), r * .6, ""); t.setVelocity(v); } }
            empujar(c, r + 2.6, .5 + r * .1, by); if (n > 0 && r >= 2.2) detona(c); return n;
        }
        @Override void revienta(Location c, double r, String by) { if (impacto(c, r, by) > 0) detona(c); }
        static final int CERCA = 40, LEJOS = 88; static List<int[]> orden;
        /** Columnas de alrededor, de la más cercana a la más lejana y con el borde irregular. */
        static List<int[]> orden() {
            if (orden != null) return orden; List<int[]> l = new ArrayList<>(); for (int x = -CERCA; x <= CERCA; x++) for (int z = -CERCA; z <= CERCA; z++) { double q = Math.sqrt(x * x + z * z); if (q <= CERCA) l.add(new int[] { x, z, (int) (100 * (q + 5 * U.ruido(x * .3, z * .3))) }); }
            l.sort(Comparator.comparingInt(q -> q[2])); return orden = l;
        }
        /** Ha explotado una TNT: la explosión se extiende por todo el mundo, lanza a los jugadores por los aires y la ronda se reinicia. */
        void detona(Location c) {
            if (detonado || m.estado != Motor.E.JUGANDO) return; detonado = true; m.perder(); int cx = c.getBlockX(), cz = c.getBlockZ(); Location f = new Location(w, cx + .5, Y + .2, cz + .5); List<int[]> l = orden(), g = new ArrayList<>(); int[] i = { 0, 0 };
            // Cerca se deshace columna a columna; a lo lejos, por trozos enteros, para no cargar el juego.
            for (int x = (cx - LEJOS) >> 4; x <= (cx + LEJOS) >> 4; x++) for (int z = (cz - LEJOS) >> 4; z <= (cz + LEJOS) >> 4; z++) { double a = Math.abs(x * 16 + 8 - cx), b = Math.abs(z * 16 + 8 - cz); if (Math.hypot(a + 8, b + 8) > CERCA) g.add(new int[] { x, z, (int) (100 * Math.max(CERCA, Math.hypot(a, b))) }); }
            g.sort(Comparator.comparingInt(q -> q[2]));
            for (Player p : m.jugs()) { m.vuelo.remove(p.getUniqueId()); p.setFlying(false); U.vel(p, U.plano(p.getLocation().toVector().subtract(f.toVector())).multiply(.45).setY(1.9)); Red.sacude(p, 2, 60); Red.destello(p, "#ffb060", .7, 14); U.sonP(p, "entity.generic.explode", 2, .5); }
            Red.esfera(f, 30, 24, "#ffd9a0"); Red.onda(f, LEJOS, 62, "#ff8a2e"); U.par(f, "explosion_emitter", 4, 2, 0);
            m.cada(1, 66, k -> {
                double q = 4 + k * .25 + k * k * .0165; long fin = System.nanoTime() + 14000000L; while (i[0] < l.size() && l.get(i[0])[2] <= q * 100) { int[] o = l.get(i[0]++); estallada += w.columna(cx + o[0], cz + o[1], Y - capas, Y + 2); if ((i[0] & 31) == 0 && System.nanoTime() > fin) break; }
                for (int n = 0; n < 6 && i[1] < g.size() && g.get(i[1])[2] <= q * 100; n++) { int[] o = g.get(i[1]++); estallada += w.arrasa(o[0], o[1], Y - capas, Y + 2); }
                if (k % 2 != 0) return true; Player j = m.jug(); double hacia = j == null ? 0 : Math.atan2(j.getLocation().getZ() - f.getZ(), j.getLocation().getX() - f.getX());
                for (int n = 0; n < 5; n++) { double s = n < 3 ? hacia + U.r(-.9, .9) : U.r(0, 6.283); Location a = f.clone().add(Math.cos(s) * q, U.r(-2, 1), Math.sin(s) * q); U.par(a, n < 2 ? "explosion_emitter" : "explosion", 1, .5, 0); U.par(a, "large_smoke", 6, 1.2, .05); if (n < 2) m.escombro(a, U.b("tnt"), f); if (n == 0 && k % 6 == 0) Red.bola(a, 5, 16, "#ff8a2e"); }
                if (k % 4 == 0) for (Player p : m.jugs()) U.sonP(p, "entity.generic.explode", 1.4f, (float) U.r(.55, .95)); return true;
            });
        }
        @Override boolean explosion(Entity e, Location l) {
            String q = e == null ? "" : e.getType().name(); if (q.endsWith("WIND_CHARGE")) { empujar(l, 4, 1, ""); U.par(l, "gust", 2, .3, 0); return true; } double r = q.equals("CREEPER") ? e instanceof Creeper c && c.isPowered() ? 6.5 : 3.8 : q.equals("FIREBALL") ? mega > m.tick ? 5 : 3 : q.equals("TNT") ? 3 : 2.4; m.boom(l, r, "", ""); if (r > 4) m.fx.onda(l, r); return true;
        }
        int mega;
        /** Las flechas encendidas y las bolas de fuego pequeñas prenden el bloque que tocan. */
        @Override void proyectil(ProjectileHitEvent e) { Block b = e.getHitBlock(); String q = e.getEntity().getType().name(); if (b == null || b.getType() != Material.TNT || !(q.equals("SMALL_FIREBALL") || e.getEntity().h.isOnFire())) return; b.setBlockData(U.AIRE, false); m.tnt(b.getLocation().add(.5, .1, .5), "", 30, 2.3, "").setVelocity(new Vector(0, .3, 0)); U.son(b.getLocation(), "entity.tnt.primed", 1, 1); if (e.getEntity() instanceof io.livetok.mc.entity.AbstractArrow a) a.remove(); }
        @Override void clic(PlayerInteractEvent e) {
            Player p = e.getPlayer(); if (e.getAction() != Action.RIGHT_CLICK_AIR && e.getAction() != Action.RIGHT_CLICK_BLOCK || p.getInventory().getItemInMainHand().getType() != Material.matchMaterial("feather")) return; if (salto.getOrDefault(p.getUniqueId(), 0) > t) return;
            salto.put(p.getUniqueId(), t + 60); Vector v = p.getLocation().getDirection().setY(0); U.vel(p, (v.lengthSquared() < .01 ? new Vector(0, 0, 1) : v.normalize()).multiply(1.35).setY(.55)); p.setCooldown(Material.matchMaterial("feather"), 60); U.par(p.getLocation(), "gust", 1, 0, 0); U.par(p.getLocation(), "cloud", 24, .3, .12); U.sonP(p, "entity.breeze.jump", 1, 1.2);
        }
        @Override void tick() { if (op("auto") > 0 && t > 60 && t % (op("auto") * 20) == 0) m.lanza(U.uno("zombis", "bebes", "creepers", "ghasts", "vindicadores", "arqueros", "murcielagos", "hundir"), U.lim(1 + t / 2400, 1, 5), ""); }
        @Override void segundo() { for (Entity e : new ArrayList<>(m.ents)) if (e instanceof LivingEntity && !(e instanceof Player)) { if (e.getLocation().getY() < limite()) e.remove(); else if (t % 60 == 0) objetivo((LivingEntity) e, m.jug()); } }
        void grupo(String tipo, int n, double a, double b, String by, java.util.function.Consumer<LivingEntity> f) { for (int i = 0; i < n; i++) { int q = i; m.luego(1 + i * 4, () -> { if (vivos() > 60) return; LivingEntity x = mob(tipo, lado(a, b), q == 0 ? by : ""); if (x == null) return; U.atr(x, "FOLLOW_RANGE", 80); U.atr(x, "STEP_HEIGHT", 1.1); if (f != null) f.accept(x); objetivo(x, m.jug()); }); } }
        @Override boolean efecto(String e, int n, String by) {
            Player p = m.jug(); if (p == null) return true; Location c = p.getLocation(); n = Math.max(1, n); int k = Math.min(n, 30);
            switch (e) {
                case "zombis": grupo("zombie", k, 5, 9, by, z -> { U.atr(z, "MOVEMENT_SPEED", .27); U.atr(z, "ATTACK_KNOCKBACK", 1.4); viste(z, U.uno(null, "leather", "golden"), null); }); return true;
                case "bebes": grupo("zombie", k, 6, 10, by, z -> { if (z instanceof Zombie q) q.setBaby(); U.atr(z, "ATTACK_KNOCKBACK", .8); }); return true;
                case "vindicadores": grupo("vindicator", k, 7, 11, by, z -> { viste(z, null, "iron_axe"); U.atr(z, "ATTACK_KNOCKBACK", 2); }); return true;
                case "bestia": grupo("ravager", Math.min(k, 6), 10, 13, by, z -> U.atr(z, "ATTACK_KNOCKBACK", 3)); U.son(c, "entity.ravager.roar", 1.5, .8); return true;
                case "arqueros": grupo("skeleton", k, 9, 14, by, z -> { var i = U.it("bow", 1, null, "FLAME/ARROW_FIRE:1", "PUNCH/ARROW_KNOCKBACK:1"); z.getEquipment().setItemInMainHand(i); }); return true;
                case "creepers": grupo("creeper", k, 7, 11, by, z -> U.atr(z, "MOVEMENT_SPEED", .27)); U.son(c, "entity.creeper.primed", 1, .7); return true;
                case "cargado": grupo("creeper", Math.min(k, 8), 9, 13, by, z -> { if (z instanceof Creeper q) q.setPowered(true); z.setGlowing(true); }); U.son(c, "entity.lightning_bolt.thunder", 1, 1.4); return true;
                case "ghasts": case "megaghast": { boolean g = e.equals("megaghast"); for (int i = 0; i < Math.min(k, 8); i++) { double q = U.r(0, 6.283); Location l = c.clone().add(Math.cos(q) * 18, 11, Math.sin(q) * 18); l.setY(Y + U.r(8, 14)); LivingEntity x = mob("ghast", l, i == 0 ? by : ""); if (g) { U.atr(x, "SCALE", 2.4); U.atr(x, "MAX_HEALTH", 40); mega = m.tick + 1200; } objetivo(x, p); } U.son(c, "entity.ghast.warn", 2, g ? .6 : 1); return true; }
                case "blazes": grupo("blaze", k, 8, 12, by, null); return true; case "breezes": grupo("breeze", Math.min(k, 8), 7, 11, by, null); return true; case "fantasmas": for (int i = 0; i < k; i++) { LivingEntity x = mob("phantom", c.clone().add(U.r(-10, 10), 12, U.r(-10, 10)), i == 0 ? by : ""); U.atr(x, "ATTACK_KNOCKBACK", 1.5); objetivo(x, p); } return true;
                case "murcielagos": for (int i = 0; i < k; i++) { int q = i; m.luego(1 + i * 10, () -> murcielago(q == 0 ? by : "")); } return true;
                case "bombas": for (int i = 0; i < Math.min(n, 60); i++) { int q = i; m.luego(1 + i * 7, () -> bomba(q == 0 ? by : "")); } return true;
                case "meteoritos": m.fx.lanza("meteorito", n, by); return true;
                case "rayos": for (int i = 0; i < Math.min(n, 40); i++) m.luego(1 + i * 8, () -> { Location f = m.fx.suelo(blanco()); m.fx.marca(f, 2.6, 22, "#7df9ff"); m.luego(22, () -> m.fx.rayo(f, 2.8, by)); }); return true;
                case "mecha": for (int i = 0; i < Math.min(k, 8); i++) m.luego(1 + i * 26, () -> mecha(by)); return true;
                case "reaccion": for (int i = 0; i < Math.min(k, 5); i++) m.luego(1 + i * 40, () -> reaccion()); return true;
                case "anillo": for (int i = 0; i < Math.min(k, 5); i++) m.luego(1 + i * 60, this::anillo); return true;
                case "hundir": for (int i = 0; i < Math.min(k, 12); i++) m.luego(1 + i * 18, this::hundir); return true;
                case "reparar": reparar(c, 6 + Math.min(n, 12) * 2); return true;
                case "isla": isla(c, n); return true;
                case "limpiar": for (Entity x : new ArrayList<>(m.ents)) if (x instanceof LivingEntity && !(x instanceof Player)) { U.par(x.getLocation().add(0, 1, 0), "firework", 16, .3, .15); x.remove(); } U.sonP(p, "entity.player.levelup", 1, 1.5); return true;
                case "volar": for (Player q : m.jugs()) { m.vuelo.add(q.getUniqueId()); q.setAllowFlight(true); q.setFlying(true); U.sonP(q, "item.elytra.flying", .5, 1.6); m.luego(n * 20, () -> { m.vuelo.remove(q.getUniqueId()); if (q.isOnline()) { q.setFlying(false); m.burbuja.put(q.getUniqueId(), m.tick + 40); } }); } return true;
                default: return false;
            }
        }
        void bomba(String by) { Location f = m.fx.suelo(blanco()), a = f.clone().add(U.r(-3, 3), 26, U.r(-3, 3)); m.fx.marca(f, 3, 30, "#ff3b3b"); Modelo x = new Modelo(m, a, 1.5f, "a:tnt 0 0 0 1 1 1").llama(by); U.son(f, "entity.tnt.primed", 1, .8); m.fx.vuela(x, a, f, 30, 0, (k, l) -> { if (k % 2 == 0) x.gira("a", k * 14, k * 9, 0).pose(2); U.par(l.clone().add(0, .8, 0), "flame", 3, .1, .03); U.par(l, "smoke", 3, .2, .02); }, () -> { x.quitar(); m.boom(f.clone().add(0, .3, 0), 3, by, ""); }); }
        /** Una línea de mecha apunta al jugador, se enciende y va explotando: basta con apartarse. */
        void mecha(String by) {
            Player p = m.jug(); if (p == null) return; double g = U.r(0, 6.283); Vector d = new Vector(Math.cos(g), 0, Math.sin(g)); Location a = p.getLocation().subtract(d.clone().multiply(15)); a.setY(Y + .1); int largo = 30; U.son(p.getLocation(), "item.flintandsteel.use", 1.6, .8); Red.haz(a, a.clone().add(d.clone().multiply(largo)), .18, 26 + largo, "#ff5a2e");
            m.cada(1, 40 + largo * 2, k -> { if (k < 26) { if (k % 3 == 0) for (int i = 0; i < largo; i += 1) U.polvo(a.clone().add(d.clone().multiply(i)), U.color("#ff5a2e"), 1.3, 1, 0); return true; } double q = (k - 26) * .8; if (q <= largo) { Location l = a.clone().add(d.clone().multiply(q)); U.par(l, "flame", 8, .1, .05); U.par(l, "lava", 2, .1, 0); if (k % 4 == 0) U.son(l, "block.fire.ambient", 1, 1.8); } if (k % 4 == 0 && q >= 5 && q - 5 <= largo) m.boom(a.clone().add(d.clone().multiply(q - 5)), 2.1, by, ""); return q - 5 <= largo; });
        }
        /** Explosiones que persiguen al jugador; corriendo se dejan atrás. */
        void reaccion() { Location l = lado(13, 16); U.son(l, "entity.tnt.primed", 2, .5); m.cada(8, 190, k -> { Player p = m.jug(); if (p == null) return false; if (k < 16) { m.fx.marca(l, 2.6, 10, "#ff9d2e"); return true; } m.boom(l.clone(), 2.4, "", ""); Vector v = U.plano(p.getLocation().toVector().subtract(l.toVector())); l.add(v.multiply(1.75)).add(U.r(-.6, .6), 0, U.r(-.6, .6)); l.setY(Y); return true; }); }
        /** Anillo de explosiones que se cierra sobre el jugador, con dos huecos verdes por donde salir. */
        void anillo() {
            Player p = m.jug(); if (p == null) return; Location c = p.getLocation(); c.setY(Y); double hueco = U.r(0, 6.283); U.son(c, "block.beacon.deactivate", 2, .6); int ini = 34;
            m.cada(1, ini + 60, k -> { double r = k < ini ? 11 : 11 - (k - ini) * .2; if (k < ini && k % 3 == 0 || k >= ini && k % 2 == 0) for (int i = 0; i < 48; i++) { double g = i * Math.PI / 24, f = Math.abs(Math.cos(g - hueco)); boolean libre = f > .86; if (k >= ini && libre) continue; U.polvo(c.clone().add(Math.cos(g) * r, .3, Math.sin(g) * r), U.color(libre ? "#4dff8a" : "#ff3b3b"), 1.6, 1, 0); } if (k >= ini && (k - ini) % 9 == 0) for (int i = 0; i < 12; i++) { double g = i * Math.PI / 6 + k * .1; if (Math.abs(Math.cos(g - hueco)) > .86) continue; m.boom(c.clone().add(Math.cos(g) * r, 0, Math.sin(g) * r), 1.7, "", ""); } return r > 3; });
        }
        /** El suelo tiembla, avisa y se hunde entero hasta el vacío. */
        void hundir() { Location f = m.fx.suelo(blanco()); f.setY(Y); double r = U.r(3, 4.6); m.fx.marca(f, r, 44, "#b06bff"); m.cada(4, 44, k -> { U.trozos(f.clone().add(0, .2, 0), U.b("tnt"), 14, r * .5); U.son(f, "block.gravel.break", 1, .5); return true; }); m.luego(45, () -> { int q = (int) Math.ceil(r); for (int x = -q; x <= q; x++) for (int z = -q; z <= q; z++) if (x * x + z * z <= r * r) for (int y = 1; y <= capas; y++) { Block b = w.getBlockAt(f.getBlockX() + x, Y - y, f.getBlockZ() + z); if (aire(b)) continue; if (y == 1 && U.R.nextInt(3) == 0) m.cae(b.getLocation().add(.5, 0, .5), "tnt"); b.setBlockData(U.AIRE, false); } U.son(f, "entity.warden.dig", 1.6, .7); U.par(f, "large_smoke", 50, r * .5, .03); }); }
        void murcielago(String by) {
            Player p = m.jug(); if (p == null) return; Location a = p.getLocation().add(U.r(-13, 13), 9, U.r(-13, 13)); LivingEntity b = mob("bat", a, by); if (b == null) return; b.setAI(false); U.atr(b, "SCALE", 2); BlockDisplay d = m.marca(w.spawn(a, BlockDisplay.class, q -> { q.setBlock(U.b("tnt")); q.setPersistent(false); q.setTransformation(Motor.tr(-.4, -1.6, -.4, .8, 0)); })); b.addPassenger(d);
            Location l = a.clone(); m.cada(1, 260, k -> { Player j = m.jug(); if (!b.isValid() || j == null) { d.remove(); if (b.isDead()) m.boom(l, 2.6, by, ""); else b.remove(); return false; } Location o = j.getLocation().add(0, 1.4, 0); Vector v = U.dir(l, o); l.add(v.multiply(.24)).add(0, Math.sin(k * .4) * .06, 0); l.setDirection(o.toVector().subtract(l.toVector())); b.teleport(l); if (k % 8 == 0) U.son(l, "entity.bat.loop", .6, 1.3); U.par(l.clone().subtract(0, .3, 0), "smoke", 1, .05, 0); if (l.distance(o) < 1.5 || k > 250) { d.remove(); b.remove(); m.boom(l, 3.2, by, ""); return false; } return true; });
        }
        void reparar(Location c, int r) { U.son(c, "block.beacon.activate", 1.4, 1.2); m.cada(1, r + 1, k -> { for (int x = -r; x <= r; x++) for (int z = -r; z <= r; z++) { double q = Math.sqrt(x * x + z * z); if (q > r || q < k - 1 || q >= k) continue; boolean h = false; for (int y = 1; y <= capas; y++) { Block b = w.getBlockAt(c.getBlockX() + x, Y - y, c.getBlockZ() + z); if (aire(b)) { b.setBlockData(U.b("tnt"), false); h = true; } } if (h) U.par(new Location(w, c.getBlockX() + x + .5, Y + .2, c.getBlockZ() + z + .5), "happy_villager", 1, .2, 0); } for (Player p : m.jugs()) if (p.getLocation().getY() < Y && !aire(p.getLocation().getBlock())) { Location l = p.getLocation(); l.setY(Y); m.lleva(p, l); } if (k % 3 == 0) U.son(c, "block.grass.place", 1, .8 + k * .04); return true; }); }
        void isla(Location c, int s) { List<Block> l = new ArrayList<>(); for (int x = -3; x <= 3; x++) for (int z = -3; z <= 3; z++) if (x * x + z * z <= 11) { Block b = w.getBlockAt(c.getBlockX() + x, Y - 1, c.getBlockZ() + z); if (isla.putIfAbsent(b, U.b("tnt")) == null) { b.setBlockData(U.b(x * x + z * z > 7 ? "crying_obsidian" : "obsidian"), false); l.add(b); } } U.son(c, "block.anvil.land", 1, .7); Location q = c.clone(); q.setY(Math.max(Y, c.getY())); for (Player p : m.jugs()) if (p.getLocation().distance(c) < 1) m.lleva(p, q); m.luego(U.lim(s, 2, 120) * 20, () -> { for (Block b : l) { isla.remove(b); b.setBlockData(U.b("tnt"), false); } U.son(c, "block.glass.break", 1, .6); }); }
    }
}
