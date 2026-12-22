package io.livetok.modos;

import io.livetok.mod.*;
import java.util.ArrayList;
import java.util.Collections;
import java.util.HashMap;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;

import io.livetok.mc.Bukkit;
import io.livetok.mc.HeightMap;
import io.livetok.mc.Location;
import io.livetok.mc.Material;
import io.livetok.mc.block.Block;
import io.livetok.mc.block.data.BlockData;
import io.livetok.mc.entity.Entity;
import io.livetok.mc.entity.LivingEntity;
import io.livetok.mc.entity.Minecart;
import io.livetok.mc.entity.Player;
import io.livetok.mc.entity.Projectile;
import io.livetok.mc.entity.Sheep;
import io.livetok.mc.entity.Snowball;
import io.livetok.mc.event.entity.EntityDamageByEntityEvent;
import io.livetok.mc.event.entity.EntityDamageEvent;
import io.livetok.mc.event.entity.ProjectileHitEvent;
import io.livetok.mc.inventory.ItemStack;
import io.livetok.mc.util.Vector;

/** Cuarto grupo: efectos sin modo, supervivencia, borde, rieles, escalera, tiro, batalla, vasijas, combate y carrera. */
final class Modos4 {
    private Modos4() {}

    // ====================================================================== EN EL MUNDO DEL JUGADOR
    abstract static class Real extends Modo {
        final Map<Block, BlockData> viejo = new LinkedHashMap<>();
        @Override boolean mundoReal() { return true; }
        @Override void construir() {}
        @Override Location inicio() { Player p = m.jug(); return p == null ? new Location(w, X + .5, Y, Z + .5) : p.getLocation(); }
        @Override double radioArena() { return 10; }
        /** En tu mundo todo aparece encima de ti o a uno o dos bloques. */
        @Override Location blanco() { return cerca2(0, 2); }
        @Override Location centro() { return cerca2(0, 1.2); }
        Location cerca2(double a, double b) { Player p = m.jug(); Location l = p == null ? inicio() : p.getLocation(); double g = U.r(0, 6.283), r = U.r(a, b); return l.add(Math.cos(g) * r, 0, Math.sin(g) * r); }
        /** Sitio libre a esa distancia del jugador, buscando el suelo a su misma altura (también en cuevas). */
        Location lado(double a, double b) { Location q = null; for (int i = 0; i < 14; i++) { Location l = cerca2(a, b); for (int y = 1; y >= -2; y--) { Block c = l.clone().add(0, y, 0).getBlock(); if (!c.getType().isSolid() && !c.getRelative(0, 1, 0).getType().isSolid() && (c.getRelative(0, -1, 0).getType().isSolid() || y == -2)) { l.setY(c.getY()); return l; } } q = l; } Player p = m.jug(); return p == null ? q : p.getLocation(); }
        @Override boolean inmortal() { return d != null && d.op.containsKey("morir") && op("morir") == 0; }
        /** Con más de media vida ningún golpe suelto mata: deja un corazón y un momento para apartarse. */
        void frena(Player p, io.livetok.mc.event.entity.EntityDamageEvent e, String c) { double v = p.getHealth(), f = e.getFinalDamage(); if (v <= 10 || f < v || c.equals("VOID") || c.equals("KILL") || !d.op.containsKey("morir")) return; e.setDamage(e.getDamage() * (v - 2) / f); m.burbuja.put(p.getUniqueId(), m.tick + 30); U.sonP(p, "item.shield.break", .8, .8); }
        boolean rompeMundo() { return op("romper") > 0; }
        @Override int impacto(Location c, double r, String by) { c.getWorld().createExplosion(c, (float) Math.min(6, r * .7), false, rompeMundo()); return 1; }
        /** Cambia un bloque del mundo y lo deja como estaba al cabo de un rato (cofres y bedrock no se tocan). */
        void cambia(Block b, String id, int ticks) { if (b.getState() instanceof io.livetok.mc.block.TileState || b.getType().getHardness() < 0 && !b.getType().isAir() && !b.isLiquid()) return; viejo.putIfAbsent(b, b.getBlockData()); b.setBlockData(U.b(id), false); m.luego(ticks, () -> vuelve(b)); }
        void vuelve(Block b) { BlockData d = viejo.remove(b); if (d != null) b.setBlockData(d, false); saca(); }
        void saca() { for (Player p : m.jugs()) { Location l = p.getLocation(); if (!l.getBlock().getType().isOccluding()) continue; for (int i = 0; i < 30 && l.getBlock().getType().isOccluding(); i++) l.add(0, 1, 0); m.lleva(p, l); } }
        void devuelve() { List<Block> l = new ArrayList<>(viejo.keySet()); for (Block b : l) { BlockData d = viejo.remove(b); if (d != null) b.setBlockData(d, false); } if (!l.isEmpty()) saca(); }
        @Override void terminar() { devuelve(); }
        @Override void reiniciar() { devuelve(); super.reiniciar(); }
        /** Al morir se espera a que reaparezca para contarlo en pantalla. */
        @Override void morir(Player p) { m.cada(5, 2400, u -> { if (!p.isOnline()) return false; if (p.isDead()) return true; m.perder(); return false; }); }
    }
    /** Regalos sin ningún modo en marcha: los efectos caen allí donde esté el jugador. */
    static final class Libre extends Real {
        @Override boolean rompeMundo() { return true; }
        @Override void morir(Player p) {}
    }

    // ====================================================================== SUPERVIVENCIA
    static final class Supervivencia extends Real {
        int bajas, rojas, mejor; Sheep roja;
        @Override void empezar() { bajas = rojas = 0; }
        static ItemStack premio(int n) {
            return n > 1 ? U.uno(U.it("diamond", U.ri(2, 6)), U.it("golden_apple", 3), U.it("enchanted_golden_apple", 1), U.it("totem_of_undying", 1), U.it("netherite_ingot", 1), U.it("ender_pearl", 8), U.it("experience_bottle", 24), U.it("emerald", 12), U.it("diamond_chestplate", 1), U.it("trident", 1))
                : U.uno(U.it("bread", 8), U.it("iron_ingot", U.ri(3, 9)), U.it("cooked_beef", 8), U.it("torch", 24), U.it("arrow", 24), U.it("coal", 12), U.it("gold_ingot", 5), U.it("shield", 1), U.it("iron_pickaxe", 1), U.it("golden_apple", 1), U.it("oak_log", 16), U.it("experience_bottle", 6));
        }
        void da(ItemStack i) { for (Player p : m.jugs()) { for (ItemStack q : p.getInventory().addItem(i.clone()).values()) p.getWorld().dropItem(p.getLocation(), q); U.sonP(p, "entity.item.pickup", 1, 1); } }
        void cofre(Location l, int n) { Block b = m.fx.suelo(l).getBlock(); for (int i = 0; i < 4 && !b.getType().isAir(); i++) b = b.getRelative(0, 1, 0); if (!b.getType().isAir()) { for (int i = 0; i < 6; i++) da(premio(n)); return; } b.setBlockData(U.b("chest"), false); if (b.getState() instanceof io.livetok.mc.block.Chest c) for (int i = 0; i < 7 + n * 3; i++) c.getInventory().setItem(U.R.nextInt(27), premio(n)); Location q = b.getLocation().add(.5, .8, .5); U.par(q, n > 1 ? "totem_of_undying" : "happy_villager", 40, .5, .2); U.son(q, "block.ender_chest.open", 1, 1); }
        @Override void tick() {
            if (op("reto") != 2 || t % 5 != 0) return; Player p = m.jug(); if (p == null) return;
            if (roja == null || !roja.isValid() || roja.getLocation().distance(p.getLocation()) > 90) { if (roja != null) roja.remove(); if (t % 40 != 0) return; double g = U.r(0, 6.28), r = U.r(24, 48); int x = (int) (p.getLocation().getX() + Math.cos(g) * r), z = (int) (p.getLocation().getZ() + Math.sin(g) * r); Block b = p.getWorld().getHighestBlockAt(x, z, HeightMap.MOTION_BLOCKING_NO_LEAVES); if (b.isLiquid()) return; roja = (Sheep) mob("sheep", b.getLocation().add(.5, 1, .5), ""); roja.setColor(io.livetok.mc.DyeColor.RED); roja.setGlowing(true); return; }
            double d = roja.getLocation().distance(p.getLocation()); if (d < 2.6) { rojas++; Location l = roja.getLocation().add(0, .8, 0); U.par(l, "heart", 12, .6, 0); U.son(l, "entity.sheep.ambient", 1, 1.3); U.sonP(p, "entity.player.levelup", 1, 1.4); U.trozos(l, U.b("red_wool"), 50, .4); roja.remove(); roja = null; return; }
            m.barraAccion(p, "<#ff5a5a>" + m.est("oveja roja") + " <white>" + flecha(p, roja.getLocation()) + " <gray>" + (int) d + " m");
        }
        static String flecha(Player p, Location l) { Vector v = l.toVector().subtract(p.getLocation().toVector()); double a = Math.toDegrees(Math.atan2(-v.getX(), v.getZ())) - p.getLocation().getYaw(); int i = Math.floorMod((int) Math.round(a / 45), 8); return "<bold>" + "⬆⬈➡⬊⬇⬋⬅⬉".charAt(i) + "</bold>"; }
        @Override void muerto(LivingEntity e, Player k) { if (k != null && m.esta(k) && enemigo(e)) bajas++; }
        int seg() { return Math.max(0, op("minutos") * 60 - t / 20); }
        @Override boolean listo() { return op("reto") == 3 ? false : op("reto") == 0 ? seg() <= 0 : op("reto") == 1 ? bajas >= op("bajas") : rojas >= op("ovejas"); }
        @Override double progreso() { return op("reto") == 3 ? 1 : op("reto") == 0 ? 1 - seg() / (op("minutos") * 60.0) : op("reto") == 1 ? (double) bajas / op("bajas") : (double) rojas / op("ovejas"); }
        @Override String estado() { return op("reto") == 3 ? m.est("vivo") + " <white>" + U.reloj(t / 20) : op("reto") == 0 ? U.reloj(seg()) : op("reto") == 1 ? bajas + "<gray>/" + op("bajas") + " " + m.est("criaturas") : rojas + "<gray>/" + op("ovejas") + " " + m.est("ovejas rojas"); }
        @Override void lineas(List<String> l) { if (op("reto") != 3) l.add(m.dato(op("reto") == 0 ? "faltan" : "reto", estado())); if (op("reto") != 1) l.add(m.dato("vencidas", bajas)); l.add(m.dato("vivo", U.reloj(t / 20))); mejor = Math.max(mejor, t / 20); if (mejor > t / 20) l.add(m.dato("récord", U.reloj(mejor))); }
        void quita(Location c, int r, int hondo, String fondo, int ticks) { for (int x = -r; x <= r; x++) for (int z = -r; z <= r; z++) for (int y = 1; y <= hondo; y++) cambia(c.getWorld().getBlockAt(c.getBlockX() + x, c.getBlockY() - y, c.getBlockZ() + z), y == hondo && fondo != null ? fondo : "air", ticks); U.son(c, "block.piston.contract", 1.5, .6); U.par(c, "poof", 30, r, .05); }
        void jaula(Location c, int r, int alto, String b, int ticks) { for (int x = -r; x <= r; x++) for (int z = -r; z <= r; z++) for (int y = -1; y <= alto; y++) if (Math.abs(x) == r || Math.abs(z) == r || y == -1 || y == alto) cambia(c.getWorld().getBlockAt(c.getBlockX() + x, c.getBlockY() + y, c.getBlockZ() + z), b, ticks); U.son(c, "block.anvil.land", 1, .8); }
        void centra(Player p) { Location l = p.getLocation(); l.setX(l.getBlockX() + .5); l.setZ(l.getBlockZ() + .5); m.lleva(p, l); }
        @Override boolean efecto(String e, int n, String by) {
            Player p = m.jug(); Location c = p.getLocation(); boolean prot = m.protegido(p);
            switch (e) {
                case "ejercito": for (int i = 0; i < Math.min(n, 40); i++) { int q = i; m.luego(1 + i * 2, () -> { LivingEntity z = mob("zombie", lado(1, 2.4), q % 3 == 0 ? by : ""); viste(z, U.uno(null, "leather", "iron", "golden", "chainmail"), U.uno("wooden_sword", "iron_sword", "stone_axe")); objetivo(z, m.jug()); }); } U.son(c, "event.raid.horn", 2, 1); return true;
                case "jefe": for (int i = 0; i < Math.min(n, 3); i++) { String[] q = U.uno(new String[] { "zombie", "2.4", "160", "netherite" }, new String[] { "skeleton", "2.2", "120", "diamond" }, new String[] { "ravager", "1.4", "180", null }, new String[] { "piglin_brute", "2", "140", "golden" }, new String[] { "spider", "3", "110", null }); LivingEntity j = mob(q[0], lado(2, 2.6), by.isEmpty() ? "Jefe" : by); U.atr(j, "SCALE", Double.parseDouble(q[1])); U.atr(j, "MAX_HEALTH", Double.parseDouble(q[2])); U.atr(j, "FOLLOW_RANGE", 60); if (q[3] != null) viste(j, q[3], q[0].equals("skeleton") ? "bow" : q[3] + "_axe"); objetivo(j, p); j.setGlowing(true); jefes.add(j); m.titulo(p, "<gradient:#ff4d4d:#7a0000><bold>JEFE</bold></gradient>", "<white>" + m.est("de " + (by.isEmpty() ? "LiveTok" : by)), 2, 40, 10); } U.sonP(p, "entity.wither.spawn", .8, 1); return true;
                case "asalto": U.son(c, "event.raid.horn", 3, 1); for (String q : new String[] { "pillager", "pillager", "pillager", "vindicator", "vindicator", "witch", "ravager" }) { LivingEntity j = mob(q, lado(1.4, 2.6), by); viste(j, null, q.equals("pillager") ? "crossbow" : q.equals("vindicator") ? "iron_axe" : null); objetivo(j, p); } return true;
                case "cofre": for (int i = 0; i < Math.min(n, 8); i++) cofre(lado(1.5, 3), 1); return true; case "supercofre": for (int i = 0; i < Math.min(n, 8); i++) cofre(lado(1.5, 3), 2); return true;
                case "caida": for (int i = 0; i < Math.min(n, 5); i++) { Location f = lado(1, 2); Modelo x = new Modelo(m, f.clone().add(0, 34, 0), 1.3f, "spruce_planks 0 .5 0 1 1 1;iron_block 0 .5 0 1.04 .2 1.04;red_wool 0 3.6 0 3 .3 3;white_wool 0 3.8 0 2 .3 2;red_wool 1.5 3.3 0 .3 .5 2.6;red_wool -1.5 3.3 0 .3 .5 2.6;white_wool 0 3.3 1.5 2.6 .5 .3;white_wool 0 3.3 -1.5 2.6 .5 .3;chain .8 2.1 .8 .1 2.4 .1 20 0 -20;chain -.8 2.1 .8 .1 2.4 .1 20 0 20;chain .8 2.1 -.8 .1 2.4 .1 -20 0 -20;chain -.8 2.1 -.8 .1 2.4 .1 -20 0 20").llama(by); m.fx.vuela(x, f.clone().add(0, 34, 0), f, 90, 0, (k, l) -> { if (k % 4 == 0) { x.mira(k * .6, 0, Math.sin(k * .1) * 9); x.pose(4); U.par(f, "end_rod", 4, .2, .1); } }, () -> { x.quitar(); cofre(f, 2); }); } return true;
                case "espada": da(U.it(U.uno("iron_sword", "diamond_sword", "netherite_sword", "netherite_axe"), 1, m.grad("<bold>Regalo de " + (by.isEmpty() ? "LiveTok" : by) + "</bold>"), "SHARPNESS/DAMAGE_ALL:" + U.ri(3, 7), U.uno("FIRE_ASPECT:2", "KNOCKBACK:2", "LOOTING/LOOT_BONUS_MOBS:3"))); return true; case "arco": da(U.it("bow", 1, m.grad("<bold>Arco infinito</bold>"), "INFINITY/ARROW_INFINITE:1", "POWER/ARROW_DAMAGE:4")); da(U.it("arrow", 1)); return true;
                case "armadura": da(U.it(U.uno("diamond", "netherite") + U.uno("_helmet", "_chestplate", "_leggings", "_boots"), 1, null, "PROTECTION/PROTECTION_ENVIRONMENTAL:" + U.ri(2, 4))); return true; case "herramientas": for (String q : new String[] { "pickaxe", "axe", "shovel" }) da(U.it("netherite_" + q, 1, null, "EFFICIENCY/DIG_SPEED:5", "FORTUNE/LOOT_BONUS_BLOCKS:3")); return true;
                case "comida": da(U.it(U.uno("cooked_beef", "golden_carrot", "bread", "cooked_porkchop"), Math.min(n, 640))); return true; case "perlas": da(U.it("ender_pearl", Math.min(n, 128))); return true; case "totem": for (int i = 0; i < Math.min(n, 9); i++) da(U.it("totem_of_undying", 1)); return true; case "manzana": da(U.it("enchanted_golden_apple", Math.min(n, 64))); return true;
                case "perro": for (int i = 0; i < Math.min(n, 10); i++) { LivingEntity q = mob("wolf", lado(1, 3), by); if (q instanceof io.livetok.mc.entity.Wolf z) { z.setTamed(true); z.setOwner(p); U.atr(z, "MAX_HEALTH", 40); U.atr(z, "ATTACK_DAMAGE", 8); } U.par(q.getLocation().add(0, 1, 0), "heart", 6, .4, 0); } return true;
                case "foso": if (prot) return true; centra(p); quita(c, 1, U.lim(n, 2, 20), null, 400); return true; case "fosolava": if (prot) return true; centra(p); quita(c, 1, 5, "lava", 260); return true;
                case "trampa": if (prot) return true; for (int x = -1; x <= 1; x++) for (int z = -1; z <= 1; z++) for (int y = 0; y < 2; y++) m.fx.pon(c.getWorld().getBlockAt(c.getBlockX() + x, c.getBlockY() + y, c.getBlockZ() + z), "cobweb", 400); U.son(c, "entity.spider.ambient", 1, .7); return true;
                case "tntpies": if (prot) return true; for (int i = 0; i < Math.min(n, 40); i++) { int q = i; m.luego(1 + i * 3, () -> m.tnt(q == 0 ? p.getLocation() : cerca2(0, 1.6).add(0, .2, 0), q == 0 ? by : "", 50, 3, "")); } return true; case "abejas": if (prot) return true; for (int i = 0; i < Math.min(Math.max(n, 6), 24); i++) { LivingEntity q = mob("bee", c.clone().add(U.r(-1.6, 1.6), 1.4, U.r(-1.6, 1.6)), i == 0 ? by : ""); if (q instanceof io.livetok.mc.entity.Bee z) z.setAnger(400); objetivo(q, p); } return true; case "encima": for (int i = 0; i < Math.min(n, 20); i++) { int q = i; m.luego(1 + i * 3, () -> { LivingEntity x = mob(U.uno("zombie", "skeleton", "spider", "creeper", "husk", "cave_spider", "witch", "slime"), p.getLocation(), q == 0 ? by : ""); objetivo(x, p); }); } return true;
                case "cubo": { if (prot) return true; ItemStack era = p.getInventory().getItemInMainHand(); int h = p.getInventory().getHeldItemSlot(); p.getInventory().setItem(h, U.it("water_bucket", 1)); Location a = c.clone().add(0, 45, 0); if (p.getWorld().getHighestBlockYAt(c) > c.getBlockY() + 2) a.setY(p.getWorld().getHighestBlockYAt(c) + 45); m.lleva(p, a); m.titulo(p, "<#5eb0ff><bold>¡AGUA!</bold>", "<white>" + m.est("pon el cubo antes de caer"), 0, 40, 10); m.cada(1, 260, u -> { if (u < 5 || !pisa(p) && !p.isInWater() && !p.isDead() && u < 255) return true; Block s = p.getLocation().getBlock(); boolean ok = p.isInWater(); m.luego(20, () -> { for (int x = -3; x <= 3; x++) for (int y = -1; y <= 2; y++) for (int z = -3; z <= 3; z++) { Block q = s.getRelative(x, y, z); if (ok && q.getType() == Material.WATER) q.setBlockData(U.AIRE, true); } if (p.isOnline() && !p.isDead()) { ItemStack k = p.getInventory().getItem(h); if (k != null && k.getType().name().endsWith("BUCKET")) p.getInventory().setItem(h, era); else if (era != null && !era.getType().isAir()) da(era); } }); if (ok) { m.titulo(p, "<#7dff8a><bold>¡PERFECTO!</bold>", "", 0, 24, 8); U.sonP(p, "entity.player.levelup", 1, 1.4); } return false; }); return true; }
                case "portal": { Location f = lado(2.4, 3.4); Vector v = U.plano(c.toVector().subtract(f.toVector())); Modelo x = new Modelo(m, f, 1, "obsidian 0 .5 0 4 1 1;obsidian 0 4.5 0 4 1 1;obsidian 1.5 2.5 0 1 3 1;obsidian -1.5 2.5 0 1 3 1;crying_obsidian 1.52 3 0 1 1 1.02;crying_obsidian -.5 .48 0 1 1.02 1.02;v:purple_stained_glass 0 2.5 0 2 3 .3;v:magenta_stained_glass 0 2.5 0 1.5 2.4 .34").llama(by); x.hacia(v); x.pose(0); U.son(f, "block.portal.trigger", 1.4, 1); int k = Math.min(n, 30); m.cada(1, 60 + k * 12, u -> { if (u % 3 == 0) U.par(f.clone().add(0, 2.4, 0), "portal", 20, .8, .6); if (u % 10 == 0) { x.g("v").s = u % 20 == 0 ? 1.04f : .96f; x.pose(10); } if (u > 30 && (u - 30) % 12 == 0 && (u - 30) / 12 < k) { LivingEntity j = mob(U.uno("blaze", "piglin_brute", "wither_skeleton", "hoglin", "magma_cube", "zombified_piglin"), f.clone().add(v.clone().multiply(1.4)).add(0, 1, 0), (u - 30) % 36 == 0 ? by : ""); if (j instanceof io.livetok.mc.entity.Hoglin h) h.setImmuneToZombification(true); U.vel(j, v.clone().multiply(.5).setY(.2)); objetivo(j, m.jug()); U.son(f, "entity.blaze.shoot", 1, .7); } if (u >= 56 + k * 12) { x.quitar(); U.trozos(f.clone().add(0, 2.5, 0), U.b("obsidian"), 120, 1.2); U.son(f, "block.glass.break", 1.5, .5); return false; } return true; }); return true; }
                case "soltar": if (prot) return true; for (int i = 0; i < 36; i++) { ItemStack q = p.getInventory().getItem(i); if (q == null) continue; p.getInventory().setItem(i, null); var d = p.getWorld().dropItem(p.getLocation().add(0, 1, 0), q); d.setPickupDelay(50); d.setVelocity(new Vector(U.r(-.4, .4), .35, U.r(-.4, .4))); } U.sonP(p, "entity.item.break", 1, .7); return true;
                default: return false;
            }
        }
        final Set<LivingEntity> jefes = new HashSet<>();
        @Override void segundo() { jefes.removeIf(e -> { if (e.isValid()) return false; if (e.isDead()) { cofre(e.getLocation(), 2); m.fx.celebra(e.getLocation(), 2); } return true; }); }
        @Override void reiniciar() { super.reiniciar(); jefes.clear(); roja = null; }
    }

    // ====================================================================== BORDE MISTERIOSO
    static final class Borde extends Real {
        io.livetok.mc.WorldBorder wb; double tam; int hall, meta, rastro; Block gema; BlockData era; Location cen; final Map<java.util.UUID, ItemStack> pico = new HashMap<>();
        @Override void medidas() { cen = new Location(w, X + .5, Y, Z + .5); }
        @Override void equipar(Player p) {
            if (wb == null) { wb = Bukkit.createWorldBorder(); wb.setCenter(cen); wb.setWarningDistance(0); wb.setDamageAmount(0); wb.setSize(op("tamano")); tam = op("tamano"); }
            p.setWorldBorder(wb); if (p.getWorld() != w || Math.abs(p.getLocation().getX() - cen.getX()) > tam / 2 || Math.abs(p.getLocation().getZ() - cen.getZ()) > tam / 2) p.teleport(cen);
            boolean hay = false; for (ItemStack i : p.getInventory().getContents()) if (i != null && i.getType().name().endsWith("_PICKAXE")) hay = true; if (!hay && !pico.containsKey(p.getUniqueId())) { ItemStack i = U.it("iron_pickaxe", 1, m.grad("<bold>Pico de explorador</bold>"), "EFFICIENCY/DIG_SPEED:4"); pico.put(p.getUniqueId(), i); p.getInventory().addItem(i); }
        }
        @Override void empezar() { hall = 0; rastro = 0; meta = op("esmeraldas"); mide(op("tamano"), 0); esconde(); }
        void mide(double t, int seg) { tam = U.lim(t, 4, 400); if (wb != null) wb.setSize(tam, seg); }
        void quitaGema() { if (gema != null && era != null && gema.getType() == Material.EMERALD_ORE) gema.setBlockData(era, false); gema = null; era = null; }
        void esconde() {
            quitaGema(); double r = tam / 2 - 1; for (int i = 0; i < 120; i++) { int x = (int) Math.floor(cen.getX() + U.r(-r, r)), z = (int) Math.floor(cen.getZ() + U.r(-r, r)); Block b = w.getHighestBlockAt(x, z, HeightMap.MOTION_BLOCKING_NO_LEAVES); b = b.getRelative(0, -U.ri(0, op("hondo")), 0); if (!b.getType().isOccluding() || b.getState() instanceof io.livetok.mc.block.TileState || b.getType().getHardness() < 0 || b.getY() <= w.getMinHeight() + 1) continue; Player p = m.jug(); if (i < 60 && p != null && p.getLocation().distance(b.getLocation()) < r * .5) continue; gema = b; era = b.getBlockData(); break; }
            if (gema == null) { Player p = m.jug(); gema = (p == null ? cen : p.getLocation()).clone().add(U.r(-r, r), 1, U.r(-r, r)).getBlock(); era = gema.getBlockData(); } gema.setBlockData(U.b("emerald_ore"), false);
        }
        @Override boolean rompe(Player p, Block b) { return true; }
        @Override void roto(Player p, Block b) { if (!b.equals(gema)) return; gema = null; era = null; halla(b.getLocation().add(.5, .5, .5), 1); }
        void halla(Location l, int n) { hall += n; U.par(l, "totem_of_undying", 60, .5, .4); U.son(l, "entity.player.levelup", 1, 1.4); U.son(l, "block.amethyst_block.chime", 2, 1); m.fx.num("+" + n, "#5effa1"); mide(tam + 2 * n, 2); if (hall < meta) esconde(); else quitaGema(); }
        @Override void tick() {
            if (gema == null) return; if (rastro > 0) rastro--; Location g = gema.getLocation().add(.5, .5, .5);
            if (rastro > 0 && t % 4 == 0) { Player p = m.jug(); Vector v = g.toVector().subtract(p.getEyeLocation().toVector()); for (int i = 1; i < 16; i++) U.polvo(p.getEyeLocation().add(v.clone().multiply(i / 16.0)).subtract(0, .4, 0), U.color("#5effa1"), 1.2, 1, 0); for (int y = 0; y < 12; y++) U.par(g.clone().add(0, y, 0), "happy_villager", 1, .1, 0); }
            if (gema.getType() != Material.EMERALD_ORE && t % 20 == 0) { era = null; gema = null; esconde(); return; }
            if (t % 5 == 0) for (Player p : m.jugs()) { double d = p.getLocation().add(0, .8, 0).distance(g), q = d / Math.max(6, tam * .7); int i = d < 2.6 ? 4 : q < .22 ? 3 : q < .42 ? 2 : q < .7 ? 1 : 0; String[][] f = { { "#7db8ff", "congelado" }, { "#9fe0ff", "frío" }, { "#ffe45e", "tibio" }, { "#ff9a3d", "caliente" }, { "#ff4a3d", "¡te quemas!" } }; int b = U.lim((int) (10 * (1 - q)) + 1, 1, 10); m.barraAccion(p, "<" + f[i][0] + "><bold>" + m.est(f[i][1]) + "</bold> " + "█".repeat(b) + "<dark_gray>" + "█".repeat(10 - b)); int k = i == 4 ? 5 : i == 3 ? 10 : i == 2 ? 20 : 40; if (t % k == 0) U.sonP(p, "block.note_block.hat", .6, .6 + i * .3); }
        }
        @Override boolean listo() { return hall >= meta; }
        @Override double progreso() { return (double) hall / Math.max(1, meta); }
        @Override String estado() { return "<#5effa1>◆ <white>" + hall + "<gray>/" + meta; }
        @Override void lineas(List<String> l) { l.add(m.dato("esmeraldas", hall + "<gray>/" + meta)); l.add(m.dato("borde", (int) tam + " bloques")); }
        @Override boolean efecto(String e, int n, String by) {
            switch (e) {
                case "agrandar": mide(tam + 2 * n, 2); U.sonP(m.jug(), "block.beacon.activate", 1, 1.3); return true; case "encoger": mide(Math.max(5, tam - 2 * n), 3); U.sonP(m.jug(), "block.beacon.deactivate", 1, .8); if (gema != null && (Math.abs(gema.getX() + .5 - cen.getX()) > tam / 2 || Math.abs(gema.getZ() + .5 - cen.getZ()) > tam / 2)) esconde(); m.cada(5, 70, u -> { for (Player p : m.jugs()) { Location l = p.getLocation(); double r = tam / 2 - .4; if (Math.abs(l.getX() - cen.getX()) > r + 1 || Math.abs(l.getZ() - cen.getZ()) > r + 1) { l.setX(U.lim(l.getX(), cen.getX() - r, cen.getX() + r)); l.setZ(U.lim(l.getZ(), cen.getZ() - r, cen.getZ() + r)); l.setY(Math.max(l.getY(), w.getHighestBlockYAt(l) + 1)); m.lleva(p, l); } } return true; }); return true;
                case "cambiar": esconde(); U.sonP(m.jug(), "entity.enderman.teleport", 1, .8); return true; case "rastro": rastro = n * 20; return true; case "mas": quitaGema(); halla(m.jug().getLocation().add(0, 1, 0), n); return true; case "maspedido": meta += n; m.fx.num("META +" + n, "#ff6b6b"); return true;
                case "cofre": { Block b = m.fx.suelo(m.jug().getLocation().add(U.r(-2, 2), 1, U.r(-2, 2))).getBlock(); if (!aire(b)) return true; b.setBlockData(U.b("chest"), false); if (b.getState() instanceof io.livetok.mc.block.Chest c) for (int i = 0; i < 9; i++) c.getInventory().setItem(U.R.nextInt(27), Supervivencia.premio(1)); U.son(b.getLocation(), "block.chest.open", 1, 1); return true; } default: return false;
            }
        }
        @Override void morir(Player p) { m.cada(5, 2400, u -> { if (!p.isOnline()) return false; if (p.isDead()) return true; p.teleport(cen); equipar(p); m.derrotas++; m.titulo(p, "<#ff6b6b><bold>" + m.txt("pierde") + "</bold>", "", 0, 30, 10); return false; }); }
        @Override void reiniciar() { quitaGema(); super.reiniciar(); }
        @Override void terminar() { quitaGema(); super.terminar(); for (Player p : m.jugs()) { p.setWorldBorder(null); ItemStack i = pico.get(p.getUniqueId()); if (i != null) for (int k = 0; k < 36; k++) { ItemStack q = p.getInventory().getItem(k); if (q != null && q.getType() == i.getType() && q.getItemMeta().isUnbreakable() && q.getItemMeta().hasDisplayName()) p.getInventory().setItem(k, null); } } }
    }

    // ====================================================================== CARRERA EN RIELES
    static final class Rieles extends Modo {
        Minecart carro; final List<Minecart> carros = new ArrayList<>(); int L, turbo, freno, sup, bajas; double empuja, z; boolean para;
        @Override void medidas() { L = op("largo"); ax = 9; az = Math.min(L / 2, 150) + 8; acz = Math.min(L / 2, 150); ay = -6; }
        static int al(int z) { return z < 8 ? 0 : (int) Math.round(3 * Math.sin((z - 8) / 26.0) + 1.6 * Math.sin((z - 8) / 11.0)); }
        @Override void construir() { for (int z = -6; z <= L + 8; z++) via(z); estacion(0, false); estacion(L, true); }
        void via(int z) {
            int h = al(Math.min(z, L)); caja(-3, h - 3, z, 3, h - 2, z, "red_sandstone,terracotta,orange_terracotta"); caja(-2, h - 1, z, 2, h - 1, z, z % 2 == 0 ? "gravel,coarse_dirt" : "spruce_planks"); if (z >= -4 && z <= L + 4) { int a = al(Math.min(z + 1, L)), b = al(Math.min(z - 1, L)); String s = a > h ? "ascending_south" : b > h ? "ascending_north" : "north_south"; pon(0, h, z, (z % 7 == 0 && s.equals("north_south") ? "powered_rail[powered=true,shape=" : "rail[shape=") + s + "]"); }
            if (z % 12 == 0 && z > 6 && z < L - 6) { for (int s = -1; s <= 1; s += 2) { caja(s * 3, h - 1, z, s * 3, h + 4, z, "dark_oak_log"); pon(s * 2, h + 4, z, "lantern[hanging=true]"); } caja(-3, h + 5, z, 3, h + 5, z, "dark_oak_planks"); } if (z % 40 > 24 && z > 20 && z < L - 20) { caja(-4, h - 1, z, -4, h + 5, z, "red_terracotta,terracotta,brown_terracotta"); caja(4, h - 1, z, 4, h + 5, z, "red_terracotta,terracotta,brown_terracotta"); if (z % 12 != 0) caja(-3, h + 6, z, 3, h + 6, z, "orange_terracotta,terracotta,red_terracotta"); }
        }
        void estacion(int z, boolean fin) { int h = al(z); for (int s = -1; s <= 1; s += 2) { caja(s * 2, h, z - 4, s * 5, h, z + 4, "smooth_stone"); caja(s * 5, h + 1, z - 4, s * 5, h + 4, z - 4, "dark_oak_log"); caja(s * 5, h + 1, z + 4, s * 5, h + 4, z + 4, "dark_oak_log"); caja(s * 2, h + 5, z - 5, s * 6, h + 5, z + 5, "dark_oak_planks"); pon(s * 4, h + 4, z, "lantern[hanging=true]"); pon(s * 4, h + 1, z + 2, "barrel[facing=up]"); } if (fin) { for (int x = -1; x <= 1; x++) pon(x, h + 5, z, (x & 1) == 0 ? "black_concrete" : "white_concrete"); caja(-1, h, z + 6, 1, h + 1, z + 6, "red_wool"); for (int s = -1; s <= 1; s += 2) pon(s * 2, h + 1, z, "gold_block"); } }
        @Override Location inicio() { return loc(.5, .2, 1.5); }
        @Override int limite() { return Y - 30; }
        @Override void equipar(Player p) { rellena(p, 0, U.it("bow", 1, m.grad("<bold>Arco</bold>"), "INFINITY/ARROW_INFINITE:1", "POWER/ARROW_DAMAGE:5")); rellena(p, 1, U.it("netherite_sword", 1, "<white>Espada", "SHARPNESS/DAMAGE_ALL:6")); rellena(p, 2, U.it("crossbow", 1, "<white>Ballesta", "QUICK_CHARGE:3", "MULTISHOT:1", "INFINITY/ARROW_INFINITE:1")); rellena(p, 9, U.it("arrow", 64)); rellena(p, 10, U.it("arrow", 64)); }
        @Override void empezar() { bajas = 0; empuja = 0; rotulo("m", loc(.5, al(L) + 8, L), m.grad("<bold>" + m.est("última estación") + "</bold>"), 4); int k = 0; for (int q = 30; q < L - 10; q += U.ri(22, 34)) pon1(k++ % 4 == 3 ? "skeleton" : "zombie", q, "", null); }
        boolean esCarro(Entity e) { return carros.contains(e); }
        void sube() { carros.removeIf(c -> !c.isValid()); List<Player> ps = m.jugs(); while (carros.size() < ps.size()) { double q = carros.isEmpty() ? Math.max(1, z) : cz(carros.get(0)) - 3 * carros.size(); q = Math.max(-3, q); Minecart c = m.marca(w.spawn(loc(.5, al((int) q) + .1, Math.floor(q) + .5), Minecart.class)); c.setPersistent(false); c.setInvulnerable(true); c.setSlowWhenEmpty(false); carros.add(c); } if (!carros.isEmpty()) carro = carros.get(0); for (int i = 0; i < ps.size(); i++) if (ps.get(i).getVehicle() != carros.get(i)) { carros.get(i).eject(); if (ps.get(i).getLocation().distance(carros.get(i).getLocation()) > 6) ps.get(i).teleport(carros.get(i).getLocation()); carros.get(i).addPassenger(ps.get(i)); } }
        double cz(Entity e) { return e.getLocation().getZ() - Z; }
        @Override void tick() {
            if (t % 5 == 1 || carros.isEmpty()) sube(); if (carro == null || !carro.isValid()) return; if (turbo > 0) turbo--; if (freno > 0) freno--; if (sup > 0) sup--; z = cz(carro);
            double v = op("velocidad") / 20.0 * (turbo > 0 ? 2.4 : 1) * (freno > 0 ? .25 : 1); para = false; if (empuja != 0) { v = 1.3 * Math.signum(empuja); double k = Math.min(Math.abs(empuja), 1.3); empuja -= Math.signum(empuja) * k; if (Math.abs(empuja) < .05) empuja = 0; if (empuja < 0 && z < 1) empuja = 0; }
            for (Entity e : m.ents) if (e instanceof LivingEntity && e.isValid()) { double d = cz(e) - z; if (v > 0 && d > -.4 && d < 2.4 && Math.abs(e.getLocation().getX() - X - .5) < 1.5) { if (empuja > 0 || turbo > 0) { ((LivingEntity) e).damage(30); U.vel(e, new Vector(U.r(-1, 1), .8, .6)); } else para = true; } }
            if (para) { v = 0; if (t % 15 == 0) { U.son(carro.getLocation(), "block.anvil.place", .6, 1.6); for (Player p : m.jugs()) m.barraAccion(p, "<#ff5a5a><bold>" + m.est("¡vía bloqueada!") + "</bold>"); } } if (z >= L - .5 && v > 0 || z < .5 && v < 0) v = 0;
            for (int i = 0; i < carros.size(); i++) { Minecart c = carros.get(i); c.setMaxSpeed(Math.max(.05, Math.abs(v))); double dv = i == 0 ? v : v + U.lim((cz(carros.get(0)) - 3 * i - cz(c)) * .2, -.2, .2); c.setVelocity(new Vector(0, 0, dv)); }
            if (v != 0 && t % 7 == 0) U.son(carro.getLocation(), "entity.minecart.riding", .35, .6 + Math.abs(v)); if (turbo > 0) U.par(carro.getLocation().subtract(0, 0, 1), "flame", 5, .2, .03); if (Math.abs(v) > .3 && t % 2 == 0) U.par(carro.getLocation(), "electric_spark", 2, .3, .1);
        }
        void pon1(String q, double z, String by, String mat) { z = U.lim(z, 8, L - 3); LivingEntity e = mob(q, loc(.5 + U.r(-.4, .4), al((int) z) + .2, z), by); if (e == null) return; e.setCollidable(false); U.atr(e, "FOLLOW_RANGE", 40); if (mat != null) viste(e, mat, mat + "_sword"); else if (q.equals("skeleton")) viste(e, null, "bow"); else if (q.equals("vindicator")) viste(e, null, "iron_axe"); objetivo(e, m.jug()); Location l = e.getLocation(); l.setYaw(180); e.teleport(l); }
        @Override void segundo() { if (t % 60 == 0) for (Entity e : new ArrayList<>(m.ents)) if (e instanceof LivingEntity l) { if (cz(e) < z - 8 || e.getLocation().getY() < Y - 25) e.remove(); else if (cz(e) - z < 34) objetivo(l, m.jug()); } }
        @Override void muerto(LivingEntity e, Player k) { bajas++; if (k != null) U.sonP(k, "entity.experience_orb.pickup", 1, 1.3); }
        @Override void proyectil(ProjectileHitEvent e) { if (sup > 0 && e.getEntity().getShooter() instanceof Player) { m.boom(e.getEntity().getLocation(), 4, "", ""); e.getEntity().remove(); } }
        @Override int impacto(Location c, double r, String by) { for (Entity x : new ArrayList<>(m.ents)) if (x instanceof LivingEntity l && x.getLocation().distance(c) < r + 1) { l.damage(24); U.vel(x, U.dir(c, x.getLocation()).multiply(.8).setY(.5)); } if (!by.isEmpty() && carro != null && carro.getLocation().distance(c) < r + 1 && !m.protegido(m.jug())) empuja = -Math.min(12, 3 + r * 2); return 1; }
        @Override boolean listo() { return z >= L - 1.6; }
        @Override double progreso() { return U.lim(z / L, 0, 1); }
        @Override String estado() { return Math.max(0, (int) (L - z)) + " m <gray>" + m.est("para llegar"); }
        @Override void lineas(List<String> l) { l.add(m.dato("vía", Math.max(0, (int) z) + "<gray>/" + L + " m")); l.add(m.dato("velocidad", para ? "<#ff5a5a>0" : (int) (op("velocidad") * (turbo > 0 ? 2.4 : 1) * (freno > 0 ? .25 : 1)) + " m/s")); l.add(m.dato("vencidas", bajas)); }
        @Override Location blanco() { double q = z + U.r(4, 14); return loc(.5 + U.r(-1.5, 1.5), al((int) q), q); }
        @Override Location centro() { double q = z + 6; return loc(.5, al((int) q), q); }
        @Override double radioArena() { return 6; }
        @Override void caer(Player p) { sube(); }
        @Override boolean efecto(String e, int n, String by) {
            int k = Math.min(n, 20); String q = null, mat = null;
            switch (e) {
                case "zombis": q = "zombie"; break; case "zombisarmados": q = "zombie"; mat = U.uno("iron", "diamond"); break; case "enderman": q = "enderman"; break; case "piglins": q = "piglin_brute"; break; case "devastador": q = "ravager"; break; case "vindicadores": q = "vindicator"; break; case "withersqueletos": q = "wither_skeleton"; break;
                case "frenar": freno = n * 20; U.sonP(m.jug(), "block.piston.contract", 1, .6); return true; case "turbo": turbo = n * 20; U.sonP(m.jug(), "entity.firework_rocket.launch", 1, 1); return true; case "atras": if (!m.protegido(m.jug())) { empuja = -n; m.fx.num("-" + n, "#ff6b6b"); } return true; case "adelante": empuja = n; m.fx.num("+" + n, "#7dff8a"); return true;
                case "masvia": case "menosvia": { int v = L, u = U.lim(e.equals("masvia") ? L + n : L - n, Math.max(40, (int) z + 10), 2400); int a = Math.min(v, u) - 6, b = Math.max(v, u) + 9; for (int y = -12; y <= 14; y++) for (int x = -6; x <= 6; x++) for (int s = a; s <= b; s++) { Block f = bl(x, y, s); if (!aire(f)) f.setBlockData(U.AIRE, false); } L = u; for (int s = a; s <= L + 8; s++) via(s); estacion(L, true); rotulo("m", loc(.5, al(L) + 8, L), m.grad("<bold>" + m.est("última estación") + "</bold>"), 4); m.fx.num((u > v ? "+" : "") + (u - v) + " m", u > v ? "#ff6b6b" : "#7dff8a"); return true; }
                case "superarco": sup = n * 20; for (Player p : m.jugs()) U.sonP(p, "item.crossbow.loading_end", 1, 1); return true; default: return false;
            }
            for (int i = 0; i < k; i++) pon1(q, z + 16 + i * 3 + U.r(0, 3), by, mat); return true;
        }
        @Override void terminar() { for (Minecart c : carros) c.eject(); }
        @Override void reiniciar() { for (Minecart c : carros) c.eject(); super.reiniciar(); carros.clear(); carro = null; z = 1; turbo = freno = sup = 0; }
    }

    // ====================================================================== ESCALERA INFINITA
    static final class Escalera extends Modo {
        int h, grasa, rec; final Map<java.util.UUID, Integer> alas = new HashMap<>(), pend = new HashMap<>(); final Map<Block, BlockData> rotas = new HashMap<>();
        @Override void medidas() { h = op("altura"); Y = U.lim(285 - h, -40, 100); ax = az = 8; ay = 0; }
        @Override void construir() { caja(-6, -12, -7, 6, -1, -1, "air"); hueca(-7, -12, -8, 7, -1, 0, "stone_bricks,mossy_stone_bricks,cracked_stone_bricks"); caja(-7, -13, -8, 7, -13, 0, "stone_bricks,mossy_cobblestone"); for (int x = -6; x <= 6; x += 6) { pon(x, -12, -7, "lantern"); pon(x, -4, 0, "shroomlight"); } hueca(-7, 0, -8, 7, 0, 0, "spruce_fence"); torre(-12, h); cima(); }
        void torre(int a, int b) { for (int y = a; y < b; y++) { String q = y % 25 == 0 && y > 0 ? "gold_block" : y % 5 == 0 ? "stripped_dark_oak_wood" : (y / 25 & 1) == 0 ? "oak_planks" : "spruce_planks"; caja(-2, y, 0, 2, y, 1, q); for (int x = -1; x <= 1; x++) pon(x, y, -1, "ladder[facing=north]"); if (y % 12 == 6) { pon(-2, y, -1, "lantern[hanging=false]"); pon(2, y, -1, "lantern[hanging=false]"); pon(-2, y - 1, -1, "spruce_planks"); pon(2, y - 1, -1, "spruce_planks"); } } }
        void cima() { caja(-3, h, 0, 3, h, 5, "gold_block,yellow_concrete"); for (int s = -1; s <= 1; s += 2) { caja(s * 3, h + 1, 0, s * 3, h + 1, 5, "oak_fence"); caja(s * 3, h + 2, 5, s * 3, h + 5, 5, "purple_wool"); pon(s * 3, h + 2, 0, "lantern"); } caja(-2, h + 1, 5, 2, h + 1, 5, "oak_fence"); }
        @Override Location inicio() { Location l = loc(.5, -12, -4); l.setYaw(0); l.setPitch(-40); return l; }
        @Override int limite() { return Y - 14; }
        Location en(int y) { Location l = y >= h ? loc(.5, h + 1, 2.5) : y <= -11 ? inicio() : loc(.5, y, -.6); l.setYaw(0); return l; }
        int al(Player p) { return U.lim((int) Math.floor(p.getLocation().getY() - Y), -12, h); }
        @Override void empezar() { rotulo("m", loc(.5, h + 6, 3), m.grad("<bold>" + m.est("cima") + "</bold>"), 5); for (int y = 25; y < h; y += 25) rotulo("h" + y, loc(3.6, y + .5, -.6), "<white><bold>" + y, 3); }
        @Override void tick() {
            if (grasa > 0) { grasa--; for (Player p : m.jugs()) if (p.isClimbing() && !m.protegido(p)) { U.vel(p, new Vector(0, -.42, 0)); if (t % 4 == 0) U.par(p.getLocation().add(0, 1, .3), "dripping_honey", 4, .3, 0); } }
            for (Player p : m.jugs()) { rec = Math.max(rec, al(p)); Integer a = alas.get(p.getUniqueId()); if (a != null) { if (a <= 0 || al(p) >= h) { alas.remove(p.getUniqueId()); m.vuelo.remove(p.getUniqueId()); p.setFlying(false); } else { alas.put(p.getUniqueId(), a - 1); if (!p.isFlying()) p.setFlying(true); } } }
        }
        @Override boolean listo() { for (Player p : m.jugs()) if (!viajando(p) && p.getLocation().getY() >= Y + h + .9 && p.getLocation().getZ() > Z - .5) return true; return false; }
        @Override double progreso() { Player p = m.jug(); return p == null ? 0 : (al(p) + 12.0) / (h + 12); }
        @Override String estado() { Player p = m.jug(); return Math.max(0, p == null ? 0 : al(p)) + "<gray>/" + h + " m"; }
        @Override void lineas(List<String> l) { l.add(m.dato("altura", estado())); l.add(m.dato("récord", Math.max(0, rec) + " m")); }
        @Override Location blanco() { return m.jug().getLocation().add(U.r(-1, 1), 0, U.r(-1.5, 0)); }
        @Override Location centro() { Location l = m.jug().getLocation(); l.setZ(Z - 3); return l; }
        @Override double radioArena() { return 6; }
        void va(int n, String by, String def, double esc, double dy) { for (Player p : m.jugs()) { if (n < 0 && m.protegido(p)) continue; int a = viajando(p) ? pend.getOrDefault(p.getUniqueId(), al(p)) : al(p), b = U.lim(a + n, -12, h); pend.put(p.getUniqueId(), b); viaja(p, en(b), 0, def, esc, dy, by, null, () -> pend.remove(p.getUniqueId())); m.fx.num((n > 0 ? "+" : "") + n, n > 0 ? "#7dff8a" : "#ff6b6b"); U.sonP(p, n > 0 ? "entity.firework_rocket.launch" : "entity.phantom.swoop", 1, 1); } }
        void suelta(Player p, double f) { if (!m.protegido(p) && !viajando(p)) U.vel(p, new Vector(U.r(-.2, .2), .1, -f)); }
        @Override boolean efecto(String e, int n, String by) {
            Player p = m.jug();
            switch (e) {
                case "subir": va(n, by, Mo.COHETE, .8, -1.6); return true; case "bajar": va(-n, by, Mo.GARRA, .9, 1.4); return true; case "cima": va(h + 12, by, Mo.COHETE, 1, -1.8); return true; case "alsuelo": va(-h - 12, by, Mo.GARRA, 1, 1.4); return true;
                case "alas": for (Player j : m.jugs()) { m.vuelo.add(j.getUniqueId()); j.setAllowFlight(true); j.setFlying(true); alas.put(j.getUniqueId(), n * 20); U.sonP(j, "item.armor.equip_elytra", 1, 1); } { Modelo x = new Modelo(m, p.getLocation(), 1, "@i .1 1.3 -.3;@d -.1 1.3 -.3;i:white_concrete .9 1.5 -.35 1.5 .35 .12;i:light_gray_concrete 1 1.15 -.35 1.2 .35 .1;i:white_concrete .8 .85 -.35 .8 .3 .1;d:white_concrete -.9 1.5 -.35 1.5 .35 .12;d:light_gray_concrete -1 1.15 -.35 1.2 .35 .1;d:white_concrete -.8 .85 -.35 .8 .3 .1").llama(by); m.cada(1, n * 20, u -> { if (!alas.containsKey(p.getUniqueId())) { x.quitar(); return false; } x.va(p.getLocation()); if (u % 3 == 0) { x.yaw = -p.getLocation().getYaw(); double k = Math.sin(u * .45) * 38; x.gira("i", 0, k, 0).gira("d", 0, -k, 0).pose(3); U.par(p.getLocation(), "end_rod", 2, .3, .02); } return true; }); } return true;
                case "flechaespectral": for (int i = 0; i < Math.min(n, 20); i++) m.luego(1 + i * 14, () -> { Location a = p.getLocation().add(0, -10, -3); Modelo x = new Modelo(m, a, .9f, Mo.FLECHA); x.brilla(io.livetok.mc.Color.YELLOW); m.fx.vuela(x, a, p.getLocation().add(0, 1, 0), 6, 0, (k, l) -> U.par(l, "end_rod", 4, .1, .02), () -> { x.quitar(); va(6, "", null, 1, 0); U.par(p.getLocation(), "totem_of_undying", 20, .3, .3); }); }); return true;
                case "flechazos": for (int i = 0; i < Math.min(n, 60); i++) m.luego(1 + i * 8, () -> { Location a = p.getLocation().add(U.r(-4, 4), U.r(2, 6), -12); Modelo x = new Modelo(m, a, .8f, Mo.FLECHA); m.fx.vuela(x, a, p.getLocation().add(0, 1, 0), 7, 0, (k, l) -> U.par(l, "crit", 2, .05, 0), () -> { x.quitar(); U.son(p.getLocation(), "entity.arrow.hit_player", 1, 1); suelta(p, .55); }); }); return true;
                case "fantasma": for (int i = 0; i < Math.min(n, 8); i++) { LivingEntity f = mob("phantom", p.getLocation().add(8, 5, -8), by); Modos2.sinIA(f); double g = U.r(0, 6); m.cada(1, 260, u -> { if (!f.isValid()) return false; Location l = p.getLocation().add(Math.cos(g + u * .07) * 7, 3 + Math.sin(u * .1) * 2, -5 + Math.sin(g + u * .07) * 4); if (u % 65 > 50) { double k = (u % 65 - 50) / 14.0; l.add(p.getLocation().add(0, 1, 0).toVector().subtract(l.toVector()).multiply(k)); if (u % 65 == 64) { suelta(p, .7); U.son(l, "entity.phantom.bite", 1.4, 1); } } l.setDirection(p.getLocation().toVector().subtract(l.toVector())); f.teleport(l); if (u % 65 == 48) U.son(l, "entity.phantom.swoop", 2, 1); if (u >= 256) f.remove(); return true; }); } return true;
                case "zombi": for (int i = 0; i < Math.min(n, 10); i++) { int q = i; m.luego(1 + i * 16, () -> { double x = p.getLocation().getX() - X; LivingEntity f = mob("zombie", loc(U.lim(x, -.6, 1.6), al(p) + 14, -.7), by); if (f == null) return; Modos2.sinIA(f); f.setGravity(false); Location l = f.getLocation(); l.setYaw(180); m.cada(1, 200, u -> { if (!f.isValid()) return false; l.subtract(0, .22, 0); f.teleport(l); if (u % 12 == 0) U.son(l, "block.ladder.step", 1, .8); if (l.distance(p.getLocation()) < 1.5) { suelta(p, .6); U.son(l, "entity.zombie.attack_iron_door", .6, 1.4); f.remove(); return false; } if (u > 190) f.remove(); return true; }); }); } return true;
                case "romper": { int y = al(p); for (int i = 0; i < Math.min(n, 40); i++) { Block b = bl(U.ri(-1, 1), y + U.ri(2, 7 + n / 4), -1); if (es(b, "LADDER")) { rotas.put(b, b.getBlockData()); U.trozos(b.getLocation().add(.5, .5, .8), b.getBlockData(), 20, .3); U.son(b.getLocation(), "block.ladder.break", 1.2, 1); b.setBlockData(U.AIRE, false); m.luego(300, () -> { BlockData d = rotas.remove(b); if (d != null) b.setBlockData(d, false); }); } } return true; }
                case "engrasar": grasa = n * 20; U.sonP(p, "block.honey_block.slide", 1, 1); return true;
                case "mastorre": { int v = h; h = Math.min(300 - Y, h + n); for (int x = -4; x <= 4; x++) for (int y = v; y <= v + 6; y++) for (int z = -1; z <= 6; z++) bl(x, y, z).setBlockData(U.AIRE, false); torre(v, h); cima(); rotulo("m", loc(.5, h + 6, 3), m.grad("<bold>" + m.est("cima") + "</bold>"), 5); for (Player j : m.jugs()) if (j.getLocation().getY() > Y + v - .5) m.lleva(j, en(v - 1)); m.fx.num("+" + (h - v), "#ff6b6b"); U.son(p.getLocation(), "block.piston.extend", 2, .6); return true; }
                default: return false;
            }
        }
        @Override int impacto(Location c, double r, String by) { for (Player p : m.jugs()) if (p.getLocation().distance(c) < r + 2) suelta(p, .35 + r * .08); return 0; }
        @Override void golpe(Entity e, Player p, EntityDamageByEntityEvent ev) { if (p != null) { U.par(e.getLocation(), "poof", 14, .3, .05); m.luego(1, e::remove); } }
        @Override void terminar() { m.vuelo.clear(); }
        @Override void reiniciar() { super.reiniciar(); grasa = 0; alas.clear(); pend.clear(); m.vuelo.clear(); rotas.forEach((b, d) -> b.setBlockData(d, false)); rotas.clear(); }
    }

    // ====================================================================== GALERÍA DE TIRO
    static final class Tiro extends Modo {
        static final class Di { Modelo x; int est, hp = 1; double p, s; char q; } final List<Di> ds = new ArrayList<>(); final java.util.ArrayDeque<String[]> esp = new java.util.ArrayDeque<>(); final Map<Entity, Location> balas = new HashMap<>();
        int A, dadas, rapida, chica, metra, expl, alm; final double[] ultimo = new double[4]; static final int Z0 = 5, Z1 = 10, FO = -5, ZE = 15;
        static final String DI = "white_concrete 0 0 0 2 2 .3;red_concrete 0 0 .1 1.5 1.5 .3;white_concrete 0 0 .2 1 1 .3;red_concrete 0 0 .3 .5 .5 .3;oak_log 0 -1.4 -.1 .25 1 .2", ZO = "green_terracotta 0 0 0 1.8 1.8 1.4;black_concrete .4 .15 .72 .4 .22 .05;black_concrete -.4 .15 .72 .4 .22 .05;green_concrete 0 -.4 .72 1 .2 .05;lime_terracotta 0 .85 0 1.82 .3 1.42", ES = "bone_block 0 0 0 1.8 1.8 1.4;black_concrete .42 .1 .72 .45 .35 .05;black_concrete -.42 .1 .72 .45 .35 .05;gray_concrete 0 -.25 .72 .2 .2 .05;black_concrete 0 -.6 .72 1.2 .14 .05", MU = "bricks 0 0 0 5 2.4 .6;stone_bricks 0 1.25 0 5.2 .3 .8;stone_bricks 0 -1.25 0 5.2 .3 .8";
        @Override void medidas() { A = op("ancho") / 2; ax = A + 4; az = 13; acz = 6; }
        @Override void construir() {
            caja(-A - 2, -1, -5, A + 2, -1, 3, "spruce_planks,spruce_planks,dark_oak_planks"); hueca(-A - 2, 0, -5, A + 2, 0, 3, "barrier"); hueca(-A - 2, 1, -5, A + 2, 5, 3, "barrier"); caja(-A - 1, 0, 3, A + 1, 5, 3, "air"); caja(-A - 1, 0, 3, A + 1, 0, 3, "spruce_slab[type=bottom]");
            caja(-A - 1, FO, Z0 - 1, A + 1, -1, Z1 + 1, "stripped_spruce_wood"); caja(-A, FO, Z0, A, 14, Z1, "air"); caja(-A, FO - 1, Z0, A, FO - 1, Z1, "dark_oak_planks,spruce_planks"); caja(-A - 2, -1, 4, A + 2, -1, 4, "dark_oak_planks"); caja(-A - 2, -1, Z1 + 1, A + 2, -1, ZE + 3, "dark_oak_planks"); caja(-A, -1, 4, A, 0, 4, "air"); caja(-A, -2, 4, A, -2, 4, "dark_oak_planks");
            for (int x = -A - 2; x <= A + 2; x++) for (int y = 0; y <= 13; y++) pon(x, y, ZE + 2, (Math.floorDiv(x, 2) & 1) == 0 ? "red_wool" : "white_wool"); for (int e = 0; e < 4; e++) { caja(-A - 2, e * 3, ZE - 1, A + 2, e * 3, ZE + 1, "stripped_oak_wood"); for (int x = -A; x <= A; x += 4) pon(x, e * 3, ZE - 2, "lantern[hanging=false]"); caja(-A - 2, e * 3, ZE - 2, A + 2, e * 3 - 1, ZE - 2, "air"); }
            for (int s = -1; s <= 1; s += 2) { caja(s * (A + 2), 0, ZE - 2, s * (A + 2), 14, ZE + 2, "dark_oak_log"); caja(s * (A + 1), 0, ZE - 2, s * (A + 1), 13, ZE - 2, "stripped_oak_log"); } for (int x = -A - 3; x <= A + 3; x++) for (int k = 0; k < 4; k++) pon(x, 15 - k / 2, ZE + 1 - k, (Math.floorDiv(x, 2) & 1) == 0 ? "red_wool" : "white_wool"); caja(-A - 2, 14, ZE + 2, A + 2, 15, ZE + 2, "dark_oak_planks");
        }
        @Override Location inicio() { Location l = loc(.5, 0, -.5); l.setYaw(0); return l; }
        @Override void equipar(Player p) { for (int i = 0; i < 9; i++) rellena(p, i, U.it("snowball", 16)); }
        @Override void empezar() { ds.clear(); esp.clear(); balas.clear(); dadas = 0; java.util.Arrays.fill(ultimo, -99); for (int i = 0; i < op("inicio"); i++) esp.add(new String[] { "d", "" }); }
        void sale(String q, String by) {
            int e = -1; List<Integer> l = new ArrayList<>(List.of(0, 1, 2, 3)); Collections.shuffle(l); for (int i : l) if (t - ultimo[i] > (q.equals("m") ? 130 : 48) / (rapida > 0 ? 2 : 1)) { e = i; break; } if (e < 0) { esp.addFirst(new String[] { q, by }); return; } ultimo[e] = t + (q.equals("m") ? 70 : 0);
            Di d = new Di(); d.q = q.charAt(0); d.est = e; d.s = q.equals("p") ? .55 : 1; d.p = 0; if (d.q == 'm') d.hp = 12; if (d.q == 'z' || d.q == 's') d.hp = 3; d.x = new Modelo(m, pos(d), (float) d.s * .95f, d.q == 'z' ? ZO : d.q == 's' ? ES : d.q == 'm' ? MU : DI).fija().llama(by); d.x.yaw = 180; d.x.pose(0); ds.add(d); U.son(d.x.pos, "block.wood.place", 1, 1.2);
        }
        int sen(int e) { return (e & 1) == 0 ? 1 : -1; }
        Location pos(Di d) { return loc(.5 + sen(d.est) * (d.p - A - 1), d.est * 3 + 1.2 + d.s * .95, ZE - (d.q == 'm' ? 1.6 : 0) + .4); }
        double med(Di d) { return (d.q == 'm' ? 1.25 : .95) * d.s * (chica > 0 && d.q != 'm' ? .6 : 1); }
        @Override void tick() {
            if (rapida > 0) rapida--; if (chica > 0 && --chica == 0) escala(); if (metra > 0) metra--; if (expl > 0) expl--;
            if (!esp.isEmpty() && t % 5 == 0) { String[] q = esp.poll(); sale(q[0], q[1]); } double v = op("velocidad") / 160.0 * (rapida > 0 ? 1.9 : 1);
            for (Di d : new ArrayList<>(ds)) { d.p += d.q == 'm' ? v * .6 : v; if (d.p > 2 * A + 2) { ds.remove(d); d.x.quitar(); if (d.q == 'm') continue; int k = d.q == 'd' || d.q == 'p' ? 1 : 3; for (int i = 0; i < k; i++) almacen(d.q == 'z' || d.q == 's' ? "melon" : "pumpkin"); U.son(d.x.pos, "entity.villager.no", 1, 1); continue; } d.x.va(pos(d)); if (t % 6 == 0) { d.x.roll = (float) Math.sin(t * .12 + d.est) * 7; d.x.pose(6); } }
            if (metra > 0 && t % 2 == 0) for (Player p : m.jugs()) { Snowball s = p.launchProjectile(Snowball.class, p.getEyeLocation().getDirection().multiply(2.1)); m.marca(s); if (t % 4 == 0) U.sonP(p, "entity.snowball.throw", .5, 1.4); }
            for (Entity e : w.getNearbyEntities(loc(0, 4, 8), A + 6, 16, 18, x -> x instanceof Snowball)) { Location l = e.getLocation(), a = balas.getOrDefault(e, l); balas.put(e, l); if (l.getZ() < Z + 10) continue; for (Di d : new ArrayList<>(ds)) { Location c = d.x.pos; double z0 = a.getZ(), z1 = l.getZ(); if (z1 < c.getZ() - .8 || z0 > c.getZ() + .8) continue; double f = Math.abs(z1 - z0) < 1e-6 ? 1 : U.lim((c.getZ() - z0) / (z1 - z0), 0, 1), x = a.getX() + (l.getX() - a.getX()) * f, y = a.getY() + (l.getY() - a.getY()) * f, r = med(d) + .15; if (Math.abs(x - c.getX()) < (d.q == 'm' ? 2.6 : r) && Math.abs(y - c.getY()) < r) { e.remove(); balas.remove(e); if (expl > 0) boom2(c); else da(d); break; } } } if (t % 20 == 0) balas.keySet().removeIf(e -> !e.isValid());
            for (Player p : m.jugs()) if (p.getLocation().getZ() > Z + 3.1) U.vel(p, new Vector(0, .1, -.45)); if (t % 10 == 0) { alm = 0; for (int x = -A; x <= A; x++) for (int z = Z0; z <= Z1; z++) for (int y = FO; y < 4; y++) if (es(bl(x, y, z), "PUMPKIN") || es(bl(x, y, z), "MELON")) alm++; for (Player p : m.jugs()) if (t % 20 == 0) equipar(p); rotulo("n", loc(.5, 17.5, ZE), m.cuenta >= 0 ? "<#ff5a5a><bold>" + (m.num + 1) : m.grad("<bold>" + (ds.size() + esp.size() + alm) + "</bold>"), 6); }
        }
        void da(Di d) { d.hp--; Location l = d.x.pos; U.trozos(l, U.b(d.q == 'm' ? "bricks" : d.q == 'z' ? "green_concrete" : d.q == 's' ? "bone_block" : "red_concrete"), 24, .6); if (d.hp > 0) { U.son(l, "block.stone.hit", 1.6, 1); d.x.pitch = -14; d.x.pose(2); m.luego(3, () -> { d.x.pitch = 0; d.x.pose(3); }); return; } ds.remove(d); dadas++; U.son(l, "block.bell.use", 1.4, 1.2 + (dadas % 8) * .08); U.sonP(m.jug(), "entity.arrow.hit_player", .7, 1.2); d.x.pitch = -88; d.x.pose(5); if (d.x.nombre != null) d.x.nombre.remove(); m.luego(7, d.x::quitar); }
        void boom2(Location c) { U.par(c, "explosion", 2, .4, 0); U.son(c, "entity.generic.explode", 1.2, 1.5); for (Di d : new ArrayList<>(ds)) if (d.x.pos.distance(c) < 4.2) { d.hp = Math.min(d.hp, d.q == 'm' ? 5 : 1); da(d); } }
        void escala() { for (Di d : ds) if (d.q != 'm') { d.x.esc = (float) (d.s * .95 * (chica > 0 ? .6 : 1)); d.x.pose(8); } }
        /** Una calabaza o sandía cae al almacén. */
        void almacen(String b) { int x = U.ri(-A, A), z = U.ri(Z0, Z1); m.cae(loc(x + .5, 6 + U.r(0, 3), z + .5), b); }
        @Override boolean aterriza(io.livetok.mc.entity.FallingBlock f, Block b) { return b.getZ() - Z >= Z0 && b.getZ() - Z <= Z1 && b.getY() - Y < 3; }
        @Override boolean rompible(Block b) { return es(b, "PUMPKIN") || es(b, "MELON"); }
        void come(Block b) { if (!rompible(b)) return; Location l = b.getLocation().add(.5, .5, .5); U.trozos(l, b.getBlockData(), 30, .3); U.son(l, "block.pumpkin.carve", 1, 1.2); boolean s = es(b, "MELON"); b.setBlockData(s ? U.b("carved_pumpkin") : U.AIRE, false); if (!s) for (int y = b.getY() + 1; y < Y + 5; y++) { Block q = w.getBlockAt(b.getX(), y, b.getZ()); if (!rompible(q)) break; BlockData d = q.getBlockData(); q.setBlockData(U.AIRE, false); m.cae(q.getLocation().add(.5, 0, .5), d); } }
        @Override void proyectil(ProjectileHitEvent e) { if (!(e.getEntity() instanceof Snowball) || e.getHitBlock() == null) return; if (expl > 0) { Location c = e.getEntity().getLocation(); if (c.getZ() > Z + 11) { boom2(c); return; } U.par(c, "explosion", 1, 0, 0); U.son(c, "entity.generic.explode", 1, 1.6); for (int x = -1; x <= 1; x++) for (int y = 1; y >= -1; y--) for (int z = -1; z <= 1; z++) come(e.getHitBlock().getRelative(x, y, z)); } else come(e.getHitBlock()); }
        @Override boolean listo() { return t > 60 && ds.isEmpty() && esp.isEmpty() && alm == 0 && m.ents.stream().noneMatch(e -> e instanceof io.livetok.mc.entity.FallingBlock && e.isValid()); }
        @Override double progreso() { int q = ds.size() + esp.size() + alm; return (double) dadas / Math.max(1, dadas + q); }
        @Override String estado() { return (ds.size() + esp.size()) + " <gray>" + m.est("dianas") + " <white>" + alm + " <gray>" + m.est("en el almacén"); }
        @Override void lineas(List<String> l) { l.add(m.dato("dianas", ds.size() + esp.size())); l.add(m.dato("almacén", alm)); l.add(m.dato("acertadas", dadas)); }
        @Override Location blanco() { return loc(U.r(-A, A), 0, U.r(-3, 2)); }
        @Override Location centro() { return loc(.5, 0, 0); }
        @Override double radioArena() { return A; }
        @Override int impacto(Location c, double r, String by) { empujar(c, r + 2.5, .4, by); return 0; }
        @Override boolean efecto(String e, int n, String by) {
            int k = Math.min(n, 150);
            switch (e) {
                case "dianas": for (int i = 0; i < k; i++) esp.add(new String[] { "d", by }); return true; case "pequenas": for (int i = 0; i < k; i++) esp.add(new String[] { "p", by }); return true; case "zombicabeza": for (int i = 0; i < k; i++) esp.add(new String[] { "z", by }); return true; case "esqueletocabeza": for (int i = 0; i < k; i++) esp.add(new String[] { "s", by }); return true; case "muralla": for (int i = 0; i < Math.min(k, 8); i++) esp.addFirst(new String[] { "m", by }); return true;
                case "calabazas": for (int i = 0; i < k; i++) m.luego(1 + i, () -> almacen("pumpkin")); return true; case "sandias": for (int i = 0; i < k; i++) m.luego(1 + i, () -> almacen("melon")); return true; case "acelerar": rapida = n * 20; return true; case "encogerlas": chica = n * 20; escala(); return true; case "metralleta": metra = n * 20; return true; case "explosivas": expl = n * 20; return true;
                case "lepisma": for (int i = 0; i < Math.min(k, 30); i++) { LivingEntity q = mob("silverfish", loc(U.r(-A, A), FO + 6, U.r(Z0, Z1)), i == 0 ? by : ""); Modos2.sinIA(q); U.atr(q, "SCALE", 2); m.cada(1, 400, u -> { Block b = null; double d = 1e9; if (u % 14 == 0) { for (int x = -A; x <= A; x++) for (int z = Z0; z <= Z1; z++) for (int y = 3; y >= FO; y--) { Block o = bl(x, y, z); if (rompible(o)) { double g = o.getLocation().distanceSquared(q.getLocation()) + U.r(0, 9); if (g < d) { d = g; b = o; } break; } } if (b != null) { q.teleport(b.getLocation().add(.5, 1, .5)); come(b); } else if (u > 60) { q.remove(); return false; } } if (u > 390) q.remove(); return q.isValid(); }); } return true;
                case "guardian": { LivingEntity g = mob("guardian", loc(0, 9, 4), by); Modos2.sinIA(g); g.setGravity(false); U.atr(g, "SCALE", 2); m.cada(16, k * 16 + 40, u -> { if (u / 16 >= k) { g.remove(); return false; } Location a = g.getLocation().add(0, 1, 0), b; if (!ds.isEmpty()) { Di d = ds.get(U.R.nextInt(ds.size())); b = d.x.pos; d.hp = Math.min(d.hp, 1); da(d); } else if (alm > 0) { b = a; for (int i = 0; i < 200; i++) { Block o = bl(U.ri(-A, A), U.ri(FO, 2), U.ri(Z0, Z1)); if (rompible(o)) { b = o.getLocation(); come(o); break; } } } else return true; Location z = g.getLocation(); z.setDirection(b.toVector().subtract(a.toVector())); g.teleport(z); for (int i = 0; i < 30; i++) U.polvo(a.clone().add(b.toVector().subtract(a.toVector()).multiply(i / 30.0)), U.color(i % 2 == 0 ? "#b45eff" : "#5ef2ff"), 1.6, 1, 0); U.son(a, "entity.guardian.attack", 2, 1.4); return true; }); return true; }
                case "limpiar": esp.clear(); for (Di d : new ArrayList<>(ds)) { d.hp = 1; m.luego(U.ri(1, 20), () -> { if (ds.contains(d)) da(d); }); } m.cada(1, 40, u -> { for (int x = -A; x <= A; x++) for (int z = Z0; z <= Z1; z++) { Block b = bl(x, 3 - u / 2, z); if (rompible(b)) { if (U.R.nextInt(4) == 0) m.escombro(b.getLocation().add(.5, .5, .5), b.getBlockData(), centro()); b.setBlockData(U.AIRE, false); } } return 3 - u / 2 > FO; }); return true;
                default: return false;
            }
        }
        @Override void reiniciar() { super.reiniciar(); ds.clear(); esp.clear(); balas.clear(); rapida = chica = metra = expl = alm = 0; for (int x = -A; x <= A; x++) for (int z = Z0; z <= Z1; z++) for (int y = FO; y < 6; y++) { Block b = bl(x, y, z); if (!aire(b)) b.setBlockData(U.AIRE, false); } }
    }

    // ====================================================================== CAMPO DE BATALLA
    static final class Batalla extends Modo {
        static final int A = 21, B = 13; final int[] puntos = new int[2], cola = new int[2], lento = new int[2]; final List<Set<LivingEntity>> eq = List.of(new HashSet<>(), new HashSet<>()); int gan = -1, bajas; static final String[] NO = { "Desierto", "Bosque" }, CO = { "#ffc83d", "#3ddc6b" };
        @Override void medidas() { ax = A + 2; az = B + 2; }
        @Override void construir() {
            for (int x = -A; x <= A; x++) for (int z = -B; z <= B; z++) { int q = x + U.ri(-1, 1); mez(x, -1, z, Math.abs(x) <= 0 ? "white_concrete" : q < 0 ? "sand,sand,smooth_sandstone,red_sand" : "grass_block,grass_block,moss_block,podzol"); mez(x, -2, z, "dirt"); }
            hueca(-A - 1, -1, -B - 1, A + 1, 1, B + 1, "polished_andesite,stone_bricks"); hueca(-A - 1, 2, -B - 1, A + 1, 9, B + 1, "barrier"); for (int s = -1; s <= 1; s += 2) { String b = s < 0 ? "yellow_wool,orange_wool" : "green_wool,lime_wool"; for (int z = -B; z <= B; z++) mez(s * (A + 1), 1, z, b); for (int z = -B + 1; z <= B; z += 6) { caja(s * (A + 1), 2, z, s * (A + 1), 5, z, s < 0 ? "cut_sandstone" : "dark_oak_log"); pon(s * (A + 1), 6, z, s < 0 ? "gold_block" : "shroomlight"); } }
            for (int[] c : new int[][] { { -16, -9 }, { -12, 8 }, { -18, 5 }, { -7, -10 } }) caja(c[0], 0, c[1], c[0], U.ri(1, 2), c[1], "cactus"); for (int[] c : new int[][] { { -15, 0 }, { -10, -4 } }) { caja(c[0], 0, c[1], c[0] + 1, 1, c[1] + 1, "sandstone_wall"); }
            for (int[] c : new int[][] { { 16, -8 }, { 12, 9 }, { 18, 6 } }) { caja(c[0], 0, c[1], c[0], 4, c[1], "oak_log"); for (int x = -2; x <= 2; x++) for (int z = -2; z <= 2; z++) for (int y = 3; y <= 6; y++) if (Math.abs(x) + Math.abs(z) + Math.max(0, y - 4) * 1.4 < 3.6 && !(x == 0 && z == 0 && y < 5)) pon(c[0] + x, y, c[1] + z, "oak_leaves[persistent=true]"); } for (int[] c : new int[][] { { 9, -4 }, { 14, 1 } }) { pon(c[0], 0, c[1], "mossy_cobblestone"); pon(c[0] + 1, 0, c[1], "mossy_cobblestone"); pon(c[0], 1, c[1], "moss_carpet"); }
            for (int s = -1; s <= 1; s += 2) { caja(-1, -1, s * (B + 3), 1, 3, s * (B + 3), "polished_andesite"); caja(-1, 3, s * (B + 2), 1, 3, s * (B + 4), "smooth_quartz"); }
        }
        @Override Location inicio() { Location l = loc(.5, 0, -B + 1.5); l.setYaw(0); return l; }
        @Override void equipar(Player p) { rellena(p, 0, U.it("diamond_sword", 1, m.grad("<bold>Espada del árbitro</bold>"), "SHARPNESS/DAMAGE_ALL:3")); rellena(p, 1, U.it("bow", 1, "<white>Arco", "INFINITY/ARROW_INFINITE:1", "POWER/ARROW_DAMAGE:3")); rellena(p, 9, U.it("arrow", 1)); U.poc(p, "speed", 99999, 2); }
        @Override void empezar() { gan = -1; cola[0] = cola[1] = 0; for (int i = 0; i < op("tropas"); i++) for (int k = 0; k < 2; k++) tropa(k, "", false); }
        int vivos(int k) { eq.get(k).removeIf(e -> !e.isValid()); return eq.get(k).size(); }
        void tropa(int k, String by, boolean jefe) {
            if (!jefe && vivos(k) >= op("maximo")) { cola[k]++; return; } double s = k == 0 ? -1 : 1; boolean arq = !jefe && U.R.nextInt(4) == 0; LivingEntity e = mob(k == 0 ? (arq ? "skeleton" : "husk") : (arq ? "stray" : "zombie"), loc(.5 + s * U.r(9, A - 2), .1, U.r(-B + 2, B - 2)), by); if (e == null) return; eq.get(k).add(e);
            viste(e, k == 0 ? "golden" : null, arq ? "bow" : jefe ? (k == 0 ? "golden_axe" : "netherite_axe") : k == 0 ? "golden_sword" : "iron_sword"); if (k == 1) { String[] p = { "_helmet", "_chestplate", "_leggings", "_boots" }; ItemStack[] a = new ItemStack[4]; for (int i = 0; i < 4; i++) { a[i] = U.it("leather" + p[i], 1); if (a[i].getItemMeta() instanceof io.livetok.mc.inventory.meta.LeatherArmorMeta q) { q.setColor(U.color("#2f8f3f")); a[i].setItemMeta(q); } } e.getEquipment().setHelmet(a[0]); e.getEquipment().setChestplate(a[1]); e.getEquipment().setLeggings(a[2]); e.getEquipment().setBoots(a[3]); }
            U.atr(e, "FOLLOW_RANGE", 60); U.atr(e, "MAX_HEALTH", jefe ? 160 : 20); if (jefe) { U.atr(e, "SCALE", 2.3); U.atr(e, "ATTACK_DAMAGE", 12); U.atr(e, "KNOCKBACK_RESISTANCE", .8); } if (by.isEmpty()) { e.customName(U.mm("<" + CO[k] + ">" + NO[k])); e.setCustomNameVisible(false); } U.polvo(e.getLocation().add(0, 1, 0), U.color(CO[k]), 2, 14, .5); apunta(e, k);
        }
        void apunta(LivingEntity e, int k) { LivingEntity o = null; double d = 1e9; for (LivingEntity x : eq.get(1 - k)) if (x.isValid()) { double q = x.getLocation().distanceSquared(e.getLocation()); if (q < d) { d = q; o = x; } } if (o != null) objetivo(e, o); else if (e instanceof io.livetok.mc.entity.Mob q) q.setTarget(null); }
        @Override void golpe(Entity e, Player p, EntityDamageByEntityEvent ev) { Entity a = ev.getDamager(); if (a instanceof Projectile x && x.getShooter() instanceof Entity s) a = s; for (int k = 0; k < 2; k++) if (eq.get(k).contains(e) && eq.get(k).contains(a)) ev.setCancelled(true); }
        @Override void tick() { for (int k = 0; k < 2; k++) { if (lento[k] > 0) lento[k]--; if (t % 20 == k * 10) for (LivingEntity e : new ArrayList<>(eq.get(k))) { if (!e.isValid()) continue; if (!(e instanceof io.livetok.mc.entity.Mob q) || q.getTarget() == null || !q.getTarget().isValid() || q.getTarget() instanceof Player || t % 60 < 20) apunta(e, k); if (lento[k] > 0) { U.poc(e, "slowness", 2, 5); U.par(e.getLocation().add(0, 1, 0), "item_snowball", 4, .3, 0); } } if (cola[k] > 0 && t % 10 == 0 && vivos(k) < op("maximo")) { cola[k]--; tropa(k, "", false); } } if (t % 10 == 0) rotulo("n", loc(.5, 9, .5), "<" + CO[0] + "><bold>" + puntos[0] + "</bold> <white>-</white> <" + CO[1] + "><bold>" + puntos[1] + "</bold>", 6); }
        @Override void muerto(LivingEntity e, Player k) { bajas++; Location l = e.getLocation().add(0, 1, 0); for (int i = 0; i < 2; i++) if (eq.get(i).remove(e)) U.polvo(l, U.color(CO[i]), 2, 16, .5); }
        @Override boolean listo() { int a = vivos(0) + cola[0], b = vivos(1) + cola[1]; gan = a > 0 && b == 0 ? 0 : b > 0 && a == 0 ? 1 : -1; return t > 100 && gan >= 0; }
        @Override int gano(int v) { if (gan >= 0) puntos[gan]++; return Math.max(puntos[0], puntos[1]); }
        @Override String textoGana() { return gan < 0 ? null : "¡GANA EL " + NO[gan].toUpperCase() + "!"; }
        @Override void metaCumplida() { puntos[0] = puntos[1] = 0; }
        @Override double progreso() { int a = vivos(0), b = vivos(1); return a + b == 0 ? .5 : (double) a / (a + b); }
        @Override String estado() { return "<" + CO[0] + ">" + vivos(0) + " <gray>" + m.est("contra") + " <" + CO[1] + ">" + vivos(1); }
        @Override void lineas(List<String> l) { for (int k = 0; k < 2; k++) l.add("<" + CO[k] + ">▪ " + m.est(NO[k]) + " <white>" + puntos[k] + " <gray>(" + vivos(k) + (cola[k] > 0 ? "+" + cola[k] : "") + ")"); l.add(m.dato("caídos", bajas)); }
        @Override Location blanco() { List<LivingEntity> l = new ArrayList<>(eq.get(0)); l.addAll(eq.get(1)); return l.isEmpty() ? loc(U.r(-A, A), 0, U.r(-B, B)) : l.get(U.R.nextInt(l.size())).getLocation(); }
        @Override Location centro() { return loc(.5, 0, .5); }
        @Override double radioArena() { return B; }
        @Override int impacto(Location c, double r, String by) { for (int k = 0; k < 2; k++) for (LivingEntity e : new ArrayList<>(eq.get(k))) if (e.isValid() && e.getLocation().distance(c) < r + 1) { e.damage(14); U.vel(e, U.dir(c, e.getLocation()).multiply(.7).setY(.45)); } empujar(c, r + 2, .5, by); return 1; }
        @Override boolean efecto(String e, int n, String by) {
            int k = e.contains("bosque") ? 1 : 0;
            switch (e) {
                case "desierto": case "bosque": for (int i = 0; i < Math.min(n, 60); i++) m.luego(1 + i * 2, () -> tropa(k, by, false)); return true; case "jefedesierto": case "jefebosque": for (int i = 0; i < Math.min(n, 4); i++) tropa(k, by.isEmpty() ? "Jefe" : by, true); U.son(centro(), "entity.ravager.roar", 2, .8); return true;
                case "dragondesierto": case "dragonbosque": { int o = 1 - k; Location c = loc(.5 + (o == 0 ? -A / 2.0 : A / 2.0), 0, .5); m.fx.dragonDe(c, new Vector(0, 0, 1), B, by, (f, u) -> { U.par(f, "flame", 24, 1.2, .05); if (u % 4 == 0) for (LivingEntity x : new ArrayList<>(eq.get(o))) if (x.isValid() && Math.abs(x.getLocation().getZ() - f.getZ()) < 4) { x.damage(9); x.setFireTicks(60); } }); return true; }
                case "frenardesierto": case "frenarbosque": lento[k] = n * 20; U.son(centro(), "block.powder_snow.place", 2, .7); return true; case "curardesierto": case "curarbosque": for (LivingEntity x : eq.get(k)) if (x.isValid()) { var a = x.getAttribute(vida()); x.setHealth(a == null ? 20 : a.getValue()); U.par(x.getLocation().add(0, 2, 0), "heart", 3, .3, 0); } U.son(centro(), "block.beacon.power_select", 2, 1.4); return true;
                case "puntodesierto": case "puntobosque": puntos[k] += n; m.fx.num("+" + n + " " + NO[k].toUpperCase(), CO[k]); U.son(centro(), "entity.player.levelup", 2, 1); if (op("meta") > 0 && puntos[k] >= op("meta")) { puntos[k]--; gan = k; m.ganar(); } return true;
                case "abejas": for (int i = 0; i < Math.min(n, 30); i++) { LivingEntity b = mob("bee", loc(U.r(-A, A), 3, U.r(-B, B)), i == 0 ? by : ""); m.cada(20, 400, u -> { if (!b.isValid()) return false; if (b instanceof io.livetok.mc.entity.Bee q) { q.setAnger(200); if (q.getTarget() == null || !q.getTarget().isValid()) { List<LivingEntity> l = new ArrayList<>(eq.get(0)); l.addAll(eq.get(1)); if (!l.isEmpty()) q.setTarget(l.get(U.R.nextInt(l.size()))); } } if (u >= 380) b.remove(); return true; }); } return true;
                case "trampas": for (int i = 0; i < 26; i++) { int x = U.ri(-A + 1, A - 1), z = U.ri(-B + 1, B - 1); String q = U.uno("magma_block", "powder_snow", "packed_ice"); for (int a = 0; a <= 1; a++) for (int b = 0; b <= 1; b++) { Block o = bl(x + a, -1, z + b); if (suelo.containsKey(o)) continue; suelo.put(o, o.getBlockData()); o.setBlockData(U.b(q), false); m.luego(n * 20, () -> { BlockData d = suelo.remove(o); if (d != null) o.setBlockData(d, false); }); } } for (int i = 0; i < n; i++) m.luego(20 * i + 5, () -> { for (int k2 = 0; k2 < 2; k2++) for (LivingEntity x : eq.get(k2)) if (x.isValid() && x.getLocation().subtract(0, .4, 0).getBlock().getType() == Material.MAGMA_BLOCK) x.damage(3); }); U.son(centro(), "block.lava.pop", 2, .8); return true;
                case "limpiar": for (int i = 0; i < 2; i++) { cola[i] = 0; for (LivingEntity x : new ArrayList<>(eq.get(i))) { U.par(x.getLocation(), "poof", 14, .3, .05); x.remove(); } eq.get(i).clear(); } m.luego(40, () -> { for (int i = 0; i < op("tropas"); i++) for (int q = 0; q < 2; q++) tropa(q, "", false); }); return true; default: return false;
            }
        }
        final Map<Block, BlockData> suelo = new HashMap<>();
        static io.livetok.mc.attribute.Attribute vida() { Object a = Compat.staticField(io.livetok.mc.attribute.Attribute.class, "MAX_HEALTH"); if (a == null) a = Compat.staticField(io.livetok.mc.attribute.Attribute.class, "GENERIC_MAX_HEALTH"); return (io.livetok.mc.attribute.Attribute) a; }
        @Override void reiniciar() { super.reiniciar(); eq.get(0).clear(); eq.get(1).clear(); lento[0] = lento[1] = 0; suelo.forEach((b, d) -> b.setBlockData(d, false)); suelo.clear(); }
    }

    // ====================================================================== ARENA DE VASIJAS
    static final class Vasijas extends Modo {
        static final String[][] ES = { { "packed_mud,mud_bricks,mud_bricks", "mud_bricks", "terracotta" }, { "smooth_sandstone,sandstone,cut_sandstone", "cut_sandstone", "chiseled_sandstone" }, { "prismarine,prismarine_bricks", "dark_prismarine", "sea_lantern" }, { "nether_bricks,red_nether_bricks", "polished_blackstone_bricks", "shroomlight" } };
        static final String[] TR = { "angler", "archer", "arms_up", "blade", "brewer", "burn", "danger", "explorer", "friend", "heart", "heartbreak", "howl", "miner", "mourner", "plenty", "prize", "sheaf", "shelter", "skull", "snort" };
        static final class Bi { LivingEntity e; int hp, vida; double v; boolean aliado, creeper; Object[] d; } final List<Bi> bi = new ArrayList<>(); final List<Object[]> hu = new ArrayList<>(); final Map<Block, Object[]> ix = new HashMap<>(); int a, f, llenas, agua;
        @Override void medidas() { a = op("ancho") / 2; f = op("alto"); ax = az = a + f + 2; }
        @Override void construir() {
            String[] q = ES[op("estilo") - 1]; hu.clear(); ix.clear(); caja(-a, -1, -a, a, -1, a, q[0]); for (int k = 1; k <= f; k++) { int r = a + k; for (int x = -r; x <= r; x++) for (int z = -r; z <= r; z++) if (Math.abs(x) == r || Math.abs(z) == r) { caja(x, -1, z, x, k - 1, z, q[0]); boolean es = Math.abs(x) == r && Math.abs(z) == r, col = (x + 60) % 6 == 0 && Math.abs(z) == r || (z + 60) % 6 == 0 && Math.abs(x) == r; if (es) { pon(x, k, z, q[1]); pon(x, k + 1, z, q[2]); } else if (col && k == f) { pon(x, k - 1, z, q[2]); } if (!es) { String s = Math.abs(x) == r ? (x > 0 ? "west" : "east") : z > 0 ? "north" : "south"; int ix0 = x - (Math.abs(x) == r ? Integer.signum(x) : 0), iz0 = z - (Math.abs(z) == r ? Integer.signum(z) : 0); hu.add(new Object[] { bl(x, k, z), s, loc(ix0 + .5, k - 1, iz0 + .5) }); } } }
            int r = a + f + 1; for (int x = -r; x <= r; x++) for (int z = -r; z <= r; z++) if (Math.abs(x) == r || Math.abs(z) == r) { caja(x, -1, z, x, f + 1, z, q[1]); if ((x + z & 1) == 0) pon(x, f + 2, z, q[1]); caja(x, f + 3, z, x, f + 7, z, "barrier"); } for (int[] e : new int[][] { { 1, 1 }, { 1, -1 }, { -1, 1 }, { -1, -1 } }) { caja(e[0] * r, 0, e[1] * r, e[0] * r, f + 5, e[1] * r, q[1]); pon(e[0] * r, f + 6, e[1] * r, "campfire"); } for (Object[] h : hu) ix.put((Block) h[0], h);
        }
        @Override Location inicio() { return loc(.5, 0, .5); }
        @Override void equipar(Player p) { rellena(p, 0, U.it("decorated_pot", 64)); rellena(p, 1, U.it("diamond_sword", 1, m.grad("<bold>Espada</bold>"), "SHARPNESS/DAMAGE_ALL:4", "KNOCKBACK:1")); U.poc(p, "speed", 99999, 2); U.poc(p, "jump_boost", 99999, 1); }
        boolean es2(Block b) { return b.getType() == Material.DECORATED_POT; }
        @Override boolean pone(Player p, Block b) { return ix.containsKey(b) && p.getInventory().getItemInMainHand().getType() == Material.DECORATED_POT; }
        @Override void puesto(Player p, Block b) { m.luego(1, () -> { pinta(b); rellena(p, 0, U.it("decorated_pot", 64)); }); }
        void pinta(Block b) { Object[] h = ix.get(b); if (h == null) return; b.setBlockData(U.b("decorated_pot[facing=" + h[1] + "]"), false); if (b.getState() instanceof io.livetok.mc.block.DecoratedPot d) { try { for (var s : io.livetok.mc.block.DecoratedPot.Side.values()) d.setSherd(s, U.mat(U.uno(TR) + "_pottery_sherd")); d.update(true, false); } catch (Throwable x) { /* adorno */ } } Location l = b.getLocation().add(.5, .6, .5); U.son(l, "block.decorated_pot.place", 1, .8 + U.R.nextDouble() * .5); U.par(l, "dust_plume", 6, .3, .02); }
        void rompeV(Block b) { if (!es2(b)) return; Location l = b.getLocation().add(.5, .5, .5); b.setBlockData(U.AIRE, false); U.trozos(l, U.b("terracotta"), 26, .3); U.son(l, "block.decorated_pot.shatter", 1.2, U.r(.8, 1.2)); }
        @Override boolean rompible(Block b) { return ix.containsKey(b) && es2(b); }
        @Override boolean rompe(Player p, Block b) { return false; }
        List<Object[]> lista(boolean llena) { List<Object[]> l = new ArrayList<>(); for (Object[] h : hu) if (es2((Block) h[0]) == llena) l.add(h); Collections.shuffle(l); return l; }
        void mete(String q, int n, int hp, double v, String by, boolean ali) { for (int i = 0; i < Math.min(n, 30); i++) { LivingEntity e = mob(q, loc(U.r(-3, 4), 0, U.r(-3, 4)), by); if (e == null) return; Modos2.sinIA(e); if (q.equals("skeleton")) viste(e, null, "bow"); if (q.equals("zombie")) viste(e, null, "iron_pickaxe"); Bi b = new Bi(); b.e = e; b.hp = hp; b.v = v; b.aliado = ali; b.creeper = q.equals("creeper"); b.vida = ali ? 800 : 99999; bi.add(b); } }
        void hiere(Bi b, int n, Location de) { if (b.aliado) return; b.hp -= n; b.e.playEffect(io.livetok.mc.EntityEffect.HURT); Location l = b.e.getLocation(); if (b.hp <= 0) { bi.remove(b); U.par(l.clone().add(0, .8, 0), "poof", 18, .3, .05); U.son(l, "entity.experience_orb.pickup", 1, 1.2); b.e.remove(); return; } l.add(U.plano(l.toVector().subtract(de.toVector())).multiply(1.3)); l.setX(U.lim(l.getX(), X - a, X + a + 1)); l.setZ(U.lim(l.getZ(), Z - a, Z + a + 1)); l.setY(Y); b.e.teleport(l); b.d = null; }
        @Override void golpe(Entity e, Player p, EntityDamageByEntityEvent ev) { ev.setCancelled(true); if (p != null) for (Bi b : new ArrayList<>(bi)) if (b.e == e) hiere(b, 1, p.getLocation()); }
        @Override void tick() {
            for (Bi b : new ArrayList<>(bi)) { if (!b.e.isValid() || b.vida-- <= 0) { bi.remove(b); b.e.remove(); continue; } if (b.aliado) { Bi o = null; double d = 1e9; for (Bi q : bi) if (!q.aliado && q.e.getLocation().distanceSquared(b.e.getLocation()) < d) { d = q.e.getLocation().distanceSquared(b.e.getLocation()); o = q; } if (o != null && Modos2.paso(b.e, o.e.getLocation(), b.v) && t % 8 == 0) { hiere(o, 2, b.e.getLocation()); U.son(b.e.getLocation(), "entity.iron_golem.attack", 1, 1); } continue; } if (b.d == null || !es2((Block) b.d[0])) { List<Object[]> l = lista(true); b.d = l.isEmpty() ? null : l.get(0); if (b.d == null) { if (t % 60 == 0) Modos2.paso(b.e, loc(U.r(-a, a), 0, U.r(-a, a)), 1); continue; } } if (Modos2.paso(b.e, (Location) b.d[2], b.v)) { if (b.creeper) { bi.remove(b); Location l = b.e.getLocation(); b.e.remove(); m.boom(l.add(0, 1, 0), 3, "", ""); } else { b.e.swingMainHand(); rompeV((Block) b.d[0]); b.d = null; } } }
            if (t % 5 == 0) { llenas = 0; for (Object[] h : hu) if (es2((Block) h[0])) llenas++; rotulo("n", loc(.5, f + 6, .5), m.cuenta >= 0 ? "<#ff5a5a><bold>" + (m.num + 1) : m.grad("<bold>" + llenas + "</bold>") + "<gray>/" + hu.size(), 5); }
        }
        @Override boolean listo() { return t > 20 && llenas >= hu.size(); }
        @Override double progreso() { return (double) llenas / Math.max(1, hu.size()); }
        @Override String estado() { return llenas + "<gray>/" + hu.size() + " " + m.est("vasijas"); }
        @Override void lineas(List<String> l) { l.add(m.dato("vasijas", llenas + "<gray>/" + hu.size())); l.add(m.dato("criaturas", bi.stream().filter(b -> !b.aliado).count())); }
        @Override Location blanco() { List<Object[]> l = lista(true); return l.isEmpty() || U.R.nextInt(3) == 0 ? loc(U.r(-a, a), 0, U.r(-a, a)) : ((Block) l.get(0)[0]).getLocation().add(.5, .5, .5); }
        @Override Location centro() { return loc(.5, 0, .5); }
        @Override double radioArena() { return a + f; }
        @Override int impacto(Location c, double r, String by) { int n = 0; for (Object[] h : hu) { Block b = (Block) h[0]; if (es2(b) && b.getLocation().add(.5, .5, .5).distance(c) < r) { rompeV(b); n++; } } for (Bi b : new ArrayList<>(bi)) if (b.e.getLocation().distance(c) < r) hiere(b, 3, c); empujar(c, r + 2.5, .5 + r * .1, by); return n; }
        @Override boolean efecto(String e, int n, String by) {
            switch (e) {
                case "poner": { List<Object[]> l = lista(false); for (int i = 0; i < Math.min(n, l.size()); i++) { Block b = (Block) l.get(i)[0]; m.luego(1 + i * 2, () -> pinta(b)); } return true; } case "romper": { List<Object[]> l = lista(true); for (int i = 0; i < Math.min(n, l.size()); i++) { Block b = (Block) l.get(i)[0]; m.luego(1 + i * 2, () -> rompeV(b)); } return true; }
                case "zombis": mete("zombie", n, 4, .13, by, false); return true; case "creepers": mete("creeper", n, 3, .12, by, false); return true; case "lobo": mete("wolf", n, 9, .34, by, true); return true; case "golem": mete("iron_golem", n, 9, .24, by, true); return true;
                case "esqueletos": for (int i = 0; i < Math.min(n, 12); i++) { LivingEntity s = mob("skeleton", loc(U.r(-a + 1, a), 0, U.r(-a + 1, a)), by); Modos2.sinIA(s); viste(s, null, "bow"); Bi b = new Bi(); b.e = s; b.hp = 4; b.aliado = false; b.vida = 0; m.cada(30, 900, u -> { if (!s.isValid()) return false; List<Object[]> l = lista(true); if (!l.isEmpty()) { Block o = (Block) l.get(0)[0]; Location p = s.getEyeLocation(), q = o.getLocation().add(.5, .5, .5), z = s.getLocation(); z.setDirection(q.toVector().subtract(p.toVector())); s.teleport(z); Modelo x = new Modelo(m, p, .6f, Mo.FLECHA); U.son(p, "entity.skeleton.shoot", 1, 1); m.fx.vuela(x, p, q, 8, .4, null, () -> { x.quitar(); rompeV(o); }); } if (u >= 870) s.remove(); return true; }); esq.put(s, 4); } return true;
                case "cabra": for (int i = 0; i < Math.min(n, 6); i++) m.luego(1 + i * 40, () -> { List<Object[]> l = lista(true); if (l.isEmpty()) return; Object[] h = l.get(0); Block o = (Block) h[0]; LivingEntity c = mob("goat", loc(.5, 0, .5), by); Modos2.sinIA(c); U.atr(c, "SCALE", 1.5); U.son(c.getLocation(), "entity.goat.prepare_ram", 2, 1); m.cada(1, 120, u -> { if (u < 20) return true; if (Modos2.paso(c, (Location) h[2], .55)) { U.son(c.getLocation(), "entity.goat.ram_impact", 2, 1); m.fx.tiembla(c.getLocation(), 10, 1); for (Object[] q : hu) { Block b = (Block) q[0]; if (((String) h[1]).equals(q[1]) && (((String) h[1]).matches("north|south") ? Math.abs(b.getX() - o.getX()) <= 1 : Math.abs(b.getZ() - o.getZ()) <= 1)) rompeV(b); } U.par(c.getLocation(), "poof", 14, .3, .05); c.remove(); return false; } return true; }); }); return true;
                case "dragonfuego": { int[] k = { n * 2 }; m.fx.dragonDe(centro(), m.fx.azar(), a, by, (q, u) -> { U.par(q, "flame", 20, 1, .05); if (u % 3 == 0 && k[0]-- > 0) { List<Object[]> l = lista(true); if (!l.isEmpty()) rompeV((Block) l.get(0)[0]); } }); return true; }
                case "sorpresa": { Location c = m.jug().getLocation().add(U.plano(m.jug().getLocation().getDirection()).multiply(3)); Modelo x = new Modelo(m, c.clone().add(0, 5, 0), 1.4f, "terracotta 0 .5 0 1 1 1;brown_terracotta 0 1.1 0 .5 .25 .5;terracotta 0 1.25 0 .7 .1 .7;orange_terracotta 0 .5 0 1.03 .3 1.03").llama(by); m.fx.vuela(x, c.clone().add(0, 5, 0), c, 14, 0, null, () -> m.luego(14, () -> { x.quitar(); U.trozos(c, U.b("terracotta"), 60, .5); U.son(c, "block.decorated_pot.shatter", 2, 1); String q = U.uno("poner", "poner", "golem", "zombis", "romper", "creepers"); efecto(q, q.equals("poner") ? 12 : q.equals("romper") ? 8 : q.equals("golem") ? 1 : 2, by); })); return true; }
                case "llenar": { List<Object[]> l = lista(false); m.cada(1, 80, u -> { int k = Math.max(2, hu.size() / 40); for (int i = u * k; i < (u + 1) * k; i++) { if (i >= l.size()) return false; Block b = (Block) l.get(i)[0]; if (aire(b)) pinta(b); } return true; }); return true; } case "vaciar": { List<Object[]> l = lista(true); m.cada(1, 80, u -> { int k = Math.max(2, hu.size() / 30); for (int i = u * k; i < (u + 1) * k; i++) { if (i >= l.size()) return false; rompeV((Block) l.get(i)[0]); } return true; }); return true; }
                case "inundar": for (int x = -a; x <= a; x++) for (int z = -a; z <= a; z++) m.fx.pon(bl(x, 0, z), "water", n * 20); U.son(centro(), "entity.generic.splash", 2, .6); return true; default: return false;
            }
        }
        final Map<Entity, Integer> esq = new HashMap<>();
        @Override void segundo() { esq.keySet().removeIf(e -> !e.isValid()); for (Entity e : new ArrayList<>(esq.keySet())) { Player p = cerca(e.getLocation(), 2.2); if (p != null) { U.par(e.getLocation().add(0, 1, 0), "poof", 16, .3, .05); U.son(e.getLocation(), "entity.skeleton.death", 1, 1); e.remove(); } } }
        @Override void reiniciar() { super.reiniciar(); bi.clear(); esq.clear(); for (Object[] h : hu) ((Block) h[0]).setBlockData(U.AIRE, false); llenas = 0; }
    }

    // ====================================================================== ARENA DE COMBATE
    static final class Pvp extends Modo {
        int a, bajas, meta, nivel; final Set<Entity> ali = new HashSet<>(); static final String[] MA = { "iron", "diamond", "netherite" };
        @Override void medidas() { a = op("ancho") / 2; ax = az = a + 2; }
        @Override void construir() { for (int x = -a; x <= a; x++) for (int z = -a; z <= a; z++) { double q = Math.hypot(x, z); if (q > a + .5) continue; mez(x, -1, z, q < 3 ? "red_concrete" : q < 4.2 ? "white_concrete" : q > a - 1.4 ? "polished_blackstone" : "smooth_sandstone,sandstone,smooth_sandstone,cut_sandstone"); } for (int i = 0; i < 360; i += 2) { double g = Math.toRadians(i); int x = (int) Math.round(Math.cos(g) * (a + 1)), z = (int) Math.round(Math.sin(g) * (a + 1)); caja(x, -1, z, x, 2, z, "polished_blackstone_bricks"); caja(x, 3, z, x, 9, z, "barrier"); if (i % 30 == 0) { caja(x, 3, z, x, 5, z, "polished_blackstone"); pon(x, 6, z, "campfire"); } } for (int[] c : new int[][] { { a / 2, a / 2 }, { -a / 2, a / 2 }, { a / 2, -a / 2 }, { -a / 2, -a / 2 } }) { caja(c[0], 0, c[1], c[0], 2, c[1], "chiseled_sandstone"); pon(c[0], 3, c[1], "lantern"); } }
        @Override Location inicio() { return loc(.5, 0, .5); }
        @Override void equipar(Player p) { String q = MA[nivel]; var i = p.getInventory(); ItemStack[] ar = { U.it(q + "_boots", 1, null, "PROTECTION/PROTECTION_ENVIRONMENTAL:2"), U.it(q + "_leggings", 1, null, "PROTECTION/PROTECTION_ENVIRONMENTAL:2"), U.it(q + "_chestplate", 1, null, "PROTECTION/PROTECTION_ENVIRONMENTAL:2"), U.it(q + "_helmet", 1, null, "PROTECTION/PROTECTION_ENVIRONMENTAL:2") }; i.setArmorContents(ar); rellena(p, 0, U.it(q + "_sword", 1, m.grad("<bold>Espada</bold>"), "SHARPNESS/DAMAGE_ALL:" + (2 + nivel), "SWEEPING_EDGE:2")); rellena(p, 1, U.it("bow", 1, "<white>Arco", "INFINITY/ARROW_INFINITE:1", "POWER/ARROW_DAMAGE:2")); if (i.getItem(2) == null) { rellena(p, 2, U.it("golden_apple", 6)); } rellena(p, 9, U.it("arrow", 1)); i.setItemInOffHand(U.it("shield", 1)); }
        @Override void empezar() { bajas = 0; meta = op("bajas"); for (int i = 0; i < op("inicio"); i++) lucha("cuero", ""); }
        long vivos() { return m.ents.stream().filter(e -> e instanceof LivingEntity && e.isValid() && !ali.contains(e)).count(); }
        LivingEntity lucha(String q, String by) {
            if (m.ents.size() > 200) return null; double g = U.r(0, 6.28); boolean arq = q.equals("arquero"); LivingEntity e = mob(arq ? "skeleton" : U.uno("zombie", "husk"), loc(.5 + Math.cos(g) * (a - 2), .1, .5 + Math.sin(g) * (a - 2)), by); if (e == null) return null; String mat = q.equals("cuero") || arq ? "leather" : q.equals("hierro") ? "iron" : q.equals("diamante") ? "diamond" : q.equals("netherite") || q.equals("campeon") ? "netherite" : null; viste(e, mat, arq ? "bow" : mat == null ? "wooden_sword" : mat.equals("leather") ? "stone_sword" : mat + (q.equals("campeon") ? "_axe" : "_sword"));
            U.atr(e, "FOLLOW_RANGE", 60); U.atr(e, "MOVEMENT_SPEED", q.equals("campeon") ? .22 : .29); U.atr(e, "MAX_HEALTH", q.equals("campeon") ? 160 : 20); if (q.equals("campeon")) { U.atr(e, "SCALE", 2.4); U.atr(e, "KNOCKBACK_RESISTANCE", .8); e.setGlowing(true); U.son(e.getLocation(), "entity.ravager.roar", 2, .7); m.fx.tiembla(centro(), a, 1); } objetivo(e, m.jug()); U.son(e.getLocation(), "entity.player.attack.sweep", 1, .8); return e;
        }
        @Override void segundo() { for (Entity e : new ArrayList<>(m.ents)) if (e instanceof LivingEntity l && e.isValid()) { if (ali.contains(e)) { LivingEntity o = null; double d = 1e9; for (Entity x : m.ents) if (x instanceof LivingEntity y && !ali.contains(x) && x.isValid()) { double q = x.getLocation().distanceSquared(e.getLocation()); if (q < d) { d = q; o = y; } } if (o != null) objetivo(l, o); } else if (t % 40 == 0) objetivo(l, m.jug()); } rotulo("n", loc(.5, 7, .5), m.grad("<bold>" + bajas + "</bold>") + "<gray>/" + meta, 5); }
        @Override void muerto(LivingEntity e, Player k) { if (ali.remove(e)) return; bajas++; Location l = e.getLocation().add(0, 1, 0); U.par(l, "crit", 30, .4, .4); if (k != null) { U.sonP(k, "entity.player.levelup", .6, 1.6); k.setHealth(Math.min(20, k.getHealth() + 3)); m.barraAccion(k, "<#ff5a5a><bold>⚔</bold> <white>" + bajas + "<gray>/" + meta); } }
        @Override boolean danio(Player p, EntityDamageEvent e) { return e.getCause().name().matches("ENTITY_ATTACK|ENTITY_SWEEP_ATTACK|PROJECTILE"); }
        @Override void morir(Player p) { U.par(p.getLocation(), "explosion", 2, .3, 0); if (op("vidas") > 0) { if (m.pierdeVida("te han vencido")) return; } else { m.derrotas++; m.titulo(p, "<gradient:#ff6b6b:#a30000><bold>" + m.txt("pierde") + "</bold></gradient>", "", 0, 30, 10); } m.lleva(p, inicio()); U.poc(p, "resistance", 3, 5); U.poc(p, "regeneration", 4, 3); for (Entity x : m.ents) if (x instanceof LivingEntity && x.getLocation().distance(inicio()) < 6) U.vel(x, U.plano(x.getLocation().toVector().subtract(inicio().toVector())).multiply(1.2).setY(.4)); }
        @Override boolean listo() { return bajas >= meta; }
        @Override double progreso() { return (double) bajas / Math.max(1, meta); }
        @Override String estado() { return bajas + "<gray>/" + meta + " " + m.est("vencidos"); }
        @Override void lineas(List<String> l) { l.add(m.dato("vencidos", bajas + "<gray>/" + meta)); l.add(m.dato("en la arena", vivos())); }
        @Override Location blanco() { double g = U.r(0, 6.28), q = Math.sqrt(U.R.nextDouble()) * a; return loc(.5 + Math.cos(g) * q, 0, .5 + Math.sin(g) * q); }
        @Override Location centro() { return loc(.5, 0, .5); }
        @Override double radioArena() { return a; }
        @Override int impacto(Location c, double r, String by) { for (Entity x : new ArrayList<>(m.ents)) if (x instanceof LivingEntity l && x.getLocation().distance(c) < r + 1) { l.damage(12); U.vel(x, U.dir(c, x.getLocation()).multiply(.8).setY(.45)); } for (Player p : m.jugs()) if (p.getLocation().distance(c) < r && !m.protegido(p)) { double v = p.getHealth() - Math.min(7, 2 + r); if (v <= 0) { p.setHealth(20); morir(p); } else { p.setHealth(v); p.playEffect(io.livetok.mc.EntityEffect.HURT); } } empujar(c, r + 2.5, .5 + r * .1, by); return 1; }
        @Override boolean efecto(String e, int n, String by) {
            switch (e) {
                case "luchador": case "cuero": case "hierro": case "diamante": case "netherite": case "arquero": for (int i = 0; i < Math.min(n, 40); i++) m.luego(1 + i * 4, () -> lucha(e, by)); return true; case "campeon": for (int i = 0; i < Math.min(n, 4); i++) lucha(e, by.isEmpty() ? "Campeón" : by); m.titulo(m.jug(), "<gradient:#ff4d4d:#ffb03d><bold>¡CAMPEÓN!</bold></gradient>", "<white>" + m.est(by), 2, 40, 10); return true;
                case "mejorarme": nivel = Math.min(2, nivel + n); for (Player p : m.jugs()) { equipar(p); U.sonP(p, "item.armor.equip_netherite", 1, 1); U.par(p.getLocation().add(0, 1, 0), "enchant", 60, .5, .8); } return true; case "pociones": for (Player p : m.jugs()) { for (ItemStack q : p.getInventory().addItem(U.it("golden_apple", Math.min(64, n))).values()) q.getAmount(); p.setHealth(20); U.par(p.getLocation().add(0, 1.6, 0), "heart", 8, .5, 0); } return true;
                case "fuerza": m.fx.pocion("strength", n, 2, "entity.ravager.roar"); return true; case "maspedido": meta += n; m.fx.num("META +" + n, "#ff6b6b"); return true; case "menospedido": meta = Math.max(1, meta - n); m.fx.num("META -" + n, "#7dff8a"); return true;
                case "aliado": for (int i = 0; i < Math.min(n, 6); i++) { LivingEntity g = mob("iron_golem", loc(U.r(-3, 3), 0, U.r(-3, 3)), by); ali.add(g); m.luego(900, () -> { ali.remove(g); U.par(g.getLocation(), "poof", 20, .5, .05); g.remove(); }); } return true; default: return false;
            }
        }
        @Override void reiniciar() { super.reiniciar(); ali.clear(); nivel = 0; }
    }

    // ====================================================================== CARRERA DEL DIAMANTE
    static final class Carrera extends Modo {
        static final String[] FA = { "dirt,coarse_dirt", "sandstone,gravel,sand", "stone,andesite,cobblestone", "stone,iron_ore,diorite", "deepslate,tuff", "deepslate,polished_deepslate,deepslate_gold_ore", "blackstone,netherrack,basalt" }; static final int R = 7;
        int L, turbo, freno, pico, malo; double rz; LivingEntity ri; Modelo dia, dia2; int zj;
        @Override void medidas() { L = op("largo"); ax = 13; az = Math.min(L / 2, 150) + 8; acx = 3; acz = Math.min(L / 2, 150); ay = -1; }
        String capa(int z) { return FA[U.lim(z * FA.length / Math.max(1, L), 0, FA.length - 1)]; }
        @Override void construir() {
            for (int c = 0; c < 2; c++) { int cx = c * R; for (int z = -5; z <= L + 9; z++) { caja(cx - 2, -1, z, cx + 2, -1, z, z % 6 == 0 ? "sea_lantern" : "polished_deepslate"); boolean vid = z % 8 > 1; caja(cx - 2, 0, z, cx - 2, 2, z, c == 1 || vid ? "light_blue_stained_glass" : "packed_ice"); caja(cx + 2, 0, z, cx + 2, 2, z, c == 0 || vid ? "light_blue_stained_glass" : "packed_ice"); caja(cx - 2, 3, z, cx + 2, 3, z, z % 6 == 0 ? "packed_ice" : "light_blue_stained_glass"); } for (int z = 0; z < L; z++) llena(cx, z, capa(z)); caja(cx - 2, 0, -5, cx + 2, 3, -5, "packed_ice"); sala(cx); }
        }
        void sala(int cx) { for (int z = L + 1; z <= L + 9; z++) { caja(cx - 1, 0, z, cx + 1, 2, z, "air"); } caja(cx - 3, 3, L + 1, cx + 3, 8, L + 9, "air"); hueca(cx - 3, 3, L + 1, cx + 3, 8, L + 9, "light_blue_stained_glass"); caja(cx - 1, 3, L + 2, cx + 1, 3, L + 8, "air"); caja(cx - 1, -1, L, cx + 1, -1, L + 9, "diamond_block,light_blue_concrete"); caja(cx - 2, 0, L + 9, cx + 2, 3, L + 9, "packed_ice"); }
        void llena(int cx, int z, String q) { for (int x = -1; x <= 1; x++) for (int y = 0; y < 3; y++) mez(cx + x, y, z, q); }
        @Override Location inicio() { Location l = loc(.5, 0, -2.5); l.setYaw(0); return l; }
        @Override void equipar(Player p) { rellena(p, 0, malo > 0 ? U.it("wooden_pickaxe", 1, "<white>Pico de madera") : U.it("diamond_pickaxe", 1, m.grad("<bold>Pico</bold>"), "EFFICIENCY/DIG_SPEED:" + (pico > 0 ? 10 : 3))); rellena(p, 1, U.it(malo > 0 ? "wooden_shovel" : "diamond_shovel", 1, "<white>Pala", "EFFICIENCY/DIG_SPEED:" + (pico > 0 ? 9 : malo > 0 ? 0 : 3))); rellena(p, 2, U.it("iron_sword", 1, "<white>Espada", "SHARPNESS/DAMAGE_ALL:4", "KNOCKBACK:2")); U.poc(p, "haste", 99999, pico > 0 ? 3 : 1); U.poc(p, "night_vision", 99999, 1); }
        @Override void empezar() {
            rz = -2; turbo = freno = 0; String g = "diamond_block 0 0 0 1.5 1.5 1.5 45 0 35;light_blue_concrete 0 0 0 1.2 2.4 1.2 0 45 0;diamond_block 0 0 0 1 1 1 0 20 45;white_concrete .5 .8 .4 .3 .3 .3 20 30 0"; dia = new Modelo(m, loc(.5, 4, L + 5), 1.6f, g).fija(); if (op("rival") > 0) { dia2 = new Modelo(m, loc(R + .5, 4, L + 5), 1.6f, g).fija(); ri = mob("zombie", loc(R + .5, 0, -2), ""); viste(ri, "chainmail", "iron_pickaxe"); Modos2.sinIA(ri); ri.setInvulnerable(true); ri.customName(U.mm("<#ff6b6b><bold>RIVAL")); ri.setCustomNameVisible(true); }
        }
        @Override void tick() {
            if (turbo > 0) turbo--; if (freno > 0) freno--; if (pico > 0 && --pico == 0 || malo > 0 && --malo == 0) for (Player p : m.jugs()) equipar(p); if (t % 5 == 0) { for (Modelo d : new Modelo[] { dia, dia2 }) if (d != null && d.vivo) { d.yaw = t * 3; d.pose(5); } U.par(loc(.5, 4, L + 5), "end_rod", 3, 1.2, .02); }
            Player p = m.jug(); if (p != null) zj = (int) Math.floor(p.getLocation().getZ() - Z);
            if (ri != null && ri.isValid()) { int k = Math.max(4, 260 / Math.max(1, op("rival"))); double v = 1.0 / k * (turbo > 0 ? 2.6 : 1) * (freno > 0 ? .15 : 1); rz += v; int f = (int) Math.floor(rz + 1.2); if (f >= 0 && f < L && !aire(bl(R, 0, f))) { if (t % 5 == 0) { ri.swingMainHand(); U.trozos(loc(R + .5, 1.2, f), bl(R, 1, f).getBlockData(), 8, .4); U.son(loc(R + .5, 1, f), "block.stone.hit", .8, 1); } if (rz + 1.2 - f > .75) { for (int x = -1; x <= 1; x++) for (int y = 0; y < 3; y++) bl(R + x, y, f).setBlockData(U.AIRE, false); U.son(loc(R + .5, 1, f), "block.stone.break", 1, 1); } } Location l = loc(R + .5, 0, rz); l.setYaw(0); l.setPitch(t % 10 < 5 ? 20 : -5); ri.teleport(l); if (rz > L + 3) m.perder(); }
            if (t % 10 == 0) { rotulo("a", loc(.5, 9.6, L + 5), m.cuenta >= 0 ? "<#ff5a5a><bold>" + (m.num + 1) : "<#7dfcff><bold>" + Math.max(0, L - zj) + " m", 4); if (ri != null) rotulo("b", loc(R + .5, 9.6, L + 5), "<#ff6b6b><bold>" + Math.max(0, (int) (L - rz)) + " m", 4); }
        }
        @Override boolean rompible(Block b) { int x = b.getX() - X, y = b.getY() - Y, z = b.getZ() - Z; return x >= -1 && x <= 1 && y >= 0 && y < 3 && z >= 0 && z < L && !aire(b); }
        @Override boolean aterriza(io.livetok.mc.entity.FallingBlock f, Block b) { int x = b.getX() - X, y = b.getY() - Y, z = b.getZ() - Z; return x >= -1 && x <= 1 && y >= 0 && y < 3 && z >= -4 && z < L; }
        @Override void roto(Player p, Block b) { U.sonP(p, "entity.experience_orb.pickup", .25, 1.7); }
        @Override boolean listo() { for (Player p : m.jugs()) if (p.getLocation().getZ() - Z > L + 2.6 && Math.abs(p.getLocation().getX() - X - .5) < 3) return true; return false; }
        @Override double progreso() { return U.lim((double) zj / L, 0, 1); }
        @Override String estado() { return Math.max(0, L - zj) + " m" + (ri == null ? "" : " <gray>" + m.est("rival") + " <#ff6b6b>" + Math.max(0, (int) (L - rz)) + " m"); }
        @Override void lineas(List<String> l) { l.add(m.dato("tú", U.lim(zj, 0, L) + "<gray>/" + L)); if (ri != null) l.add(m.dato("rival", "<#ff6b6b>" + U.lim((int) rz, 0, L) + "<gray>/" + L)); }
        @Override Location blanco() { Player p = m.jug(); return loc(U.r(-.5, 1.5), 0, U.lim(p.getLocation().getZ() - Z + U.r(-2, 2), -3, L + 4)); }
        @Override Location centro() { return loc(.5, 0, zj); }
        @Override double radioArena() { return 3; }
        void atras(int n) { for (Player p : m.jugs()) { if (m.protegido(p)) continue; Location l = p.getLocation(); double z = Math.max(-3, l.getZ() - Z - n); viaja(p, loc(.5, 0, z), 0, null, 1, 0, "", null, null); U.sonP(p, "entity.phantom.swoop", 1, 1); } }
        /** Mete n capas nuevas justo delante: el jugador retrocede y el hueco se rellena. */
        void capas(int n, String q) { Player p = m.jug(); int z = U.lim(zj, 0, L), d = z; while (d < L && aire(bl(0, 0, d)) && aire(bl(0, 1, d))) d++; int a = Math.max(0, d - n), k = Math.min(n, L); atras(n + 1); int fin = d; m.luego(24, () -> { for (int i = Math.max(a, 0); i < Math.min(L, Math.max(fin, a + k)); i++) { int y = i; m.luego(1 + (i - a) * 2, () -> { llena(0, y, q == null ? capa(y) : q); U.son(loc(.5, 1, y), "block.deepslate.place", 1.2, .8); for (Player j : m.jugs()) if (Math.floor(j.getLocation().getZ() - Z) == y) m.lleva(j, loc(.5, 0, y - .7)); }); } }); }
        @Override boolean efecto(String e, int n, String by) {
            Player p = m.jug();
            switch (e) {
                case "capa": capas(Math.min(n, 20), null); m.fx.num("+" + n, "#ff6b6b"); return true; case "capaobsidiana": capas(Math.min(n, 10), "obsidian,crying_obsidian"); m.fx.num("+" + n, "#a25bff"); return true;
                case "quitarcapa": { int k = 0; for (int z = Math.max(0, zj); z < L && k < n; z++) { boolean hay = false; for (int x = -1; x <= 1; x++) for (int y = 0; y < 3; y++) { Block b = bl(x, y, z); if (!aire(b)) { hay = true; } } if (hay) { int q = z; m.luego(1 + k * 3, () -> { for (int x = -1; x <= 1; x++) for (int y = 0; y < 3; y++) { Block b = bl(x, y, q); if (!aire(b)) { m.escombro(b.getLocation().add(.5, .5, .5), b.getBlockData(), p.getLocation()); b.setBlockData(U.AIRE, false); } } U.son(loc(.5, 1, q), "entity.generic.explode", 1, 1.6); }); k++; } } return true; }
                case "turborival": turbo = n * 20; freno = 0; U.son(loc(R, 1, rz), "entity.firework_rocket.launch", 2, 1); return true; case "frenarrival": freno = n * 20; turbo = 0; U.son(loc(R, 1, rz), "block.powder_snow.place", 2, .7); return true; case "picobueno": pico = n * 20; malo = 0; for (Player j : m.jugs()) equipar(j); return true; case "picomalo": malo = n * 20; pico = 0; for (Player j : m.jugs()) equipar(j); U.sonP(p, "entity.item.break", 1, .8); return true;
                case "lava": for (int i = 0; i < Math.min(n, 5); i++) { int z = zj + 1 + i; for (int x = -1; x <= 1; x++) for (int y = 0; y < 3; y++) if (z > 0 && z < L + 2) m.fx.pon(bl(x, y, z), y == 0 ? "lava" : "orange_stained_glass", 120); } U.sonP(p, "block.lava.extinguish", 1, .7); return true;
                case "zombis": for (int i = 0; i < Math.min(n, 10); i++) { LivingEntity z = mob("zombie", loc(.5, .1, Math.max(-3, zj - 4 - i)), by); viste(z, null, "wooden_sword"); objetivo(z, p); } return true; case "atras": atras(n); m.fx.num("-" + n, "#ff6b6b"); return true; case "rivalatras": rz = Math.max(-2, rz - n); m.fx.num("RIVAL -" + n, "#7dff8a"); U.son(loc(R, 1, rz), "entity.phantom.swoop", 2, 1); return true; default: return false;
            }
        }
        @Override void reiniciar() { super.reiniciar(); pico = malo = 0; zj = 0; for (int c = 0; c < 2; c++) for (int z = 0; z < L; z++) llena(c * R, z, capa(z)); }
    }
}
