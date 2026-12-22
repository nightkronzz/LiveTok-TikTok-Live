package io.livetok.modos;

import io.livetok.mod.*;
import java.util.HashMap;
import java.util.Locale;
import java.util.Map;
import java.util.Random;

import io.livetok.mc.Bukkit;
import io.livetok.mc.Color;
import io.livetok.mc.Location;
import io.livetok.mc.Material;
import io.livetok.mc.Particle;
import io.livetok.mc.SoundCategory;
import io.livetok.mc.World;
import io.livetok.mc.block.data.BlockData;
import io.livetok.mc.entity.Entity;
import io.livetok.mc.entity.EntityType;
import io.livetok.mc.entity.LivingEntity;
import io.livetok.mc.entity.Player;
import io.livetok.mc.inventory.ItemStack;
import io.livetok.mc.potion.PotionEffect;
import io.livetok.mc.potion.PotionEffectType;
import io.livetok.mc.util.Vector;

import io.livetok.mc.text.Component;
import io.livetok.mc.text.MiniMessage;

/** Utilidades de los modos. Los bloques, criaturas y sonidos se buscan por su nombre. */
final class U {
    private U() {}
    static final Random R = new Random();
    static final MiniMessage MM = MiniMessage.miniMessage();
    static final BlockData AIRE = Material.AIR.createBlockData();
    private static final Map<String, BlockData> BD = new HashMap<>();
    private static final Map<String, Particle> PT = new HashMap<>();
    private static final String[][] CAMBIOS = { { "chain", "iron_chain" }, { "grass", "short_grass" }, { "tnt", "tnt" } };

    static BlockData b(String id) {
        return BD.computeIfAbsent(id, k -> {
            try { return Bukkit.createBlockData("minecraft:" + k); } catch (Throwable e) { /* otra versión */ }
            String base = k.contains("[") ? k.substring(0, k.indexOf('[')) : k, resto = k.substring(base.length());
            for (String[] c : CAMBIOS) for (int i = 0; i < 2; i++) if (c[i].equals(base)) try { return Bukkit.createBlockData("minecraft:" + c[1 - i] + resto); } catch (Throwable e) { /* sigue */ }
            Material m = Material.matchMaterial(base);
            return (m == null || !m.isBlock() ? Material.STONE : m).createBlockData();
        });
    }
    static Material mat(String id) { Material m = Material.matchMaterial(id); return m == null ? b(id).getMaterial() : m; }
    static ItemStack it(String id, int n) { Material m = Material.matchMaterial(id); return new ItemStack(m == null ? Material.STONE : m, Math.max(1, n)); }
    /** Objeto con nombre, irrompible y con encantamientos «NOMBRE:nivel». */
    static ItemStack it(String id, int n, String nombre, String... enc) {
        ItemStack i = it(id, n);
        for (String e : enc) { String[] x = e.split(":"); var en = Compat.enchant(x[0].split("/")); if (en != null) i.addUnsafeEnchantment(en, Integer.parseInt(x[1])); }
        var me = i.getItemMeta();
        if (me != null) { if (nombre != null) me.displayName(mm("<!i>" + nombre)); me.setUnbreakable(true); try { me.addItemFlags(io.livetok.mc.inventory.ItemFlag.HIDE_UNBREAKABLE, io.livetok.mc.inventory.ItemFlag.HIDE_ATTRIBUTES); } catch (Throwable e) { /* nada */ } i.setItemMeta(me); }
        return i;
    }
    static Component mm(String s) { try { return MM.deserialize(s); } catch (Throwable e) { return Component.text(s); } }
    static String limpia(String s) { return s == null ? "" : s.replace("<", "").replace(">", "").replace("\\", "").replace('§', ' '); }
    /** Letra pequeña de Minecraft. */
    static String mini(String s) {
        String a = "abcdefghijklmnopqrstuvwxyz", z = "ᴀʙᴄᴅᴇꜰɢʜɪᴊᴋʟᴍɴᴏᴘǫʀѕᴛᴜᴠᴡхʏᴢ"; StringBuilder o = new StringBuilder(); boolean tag = false;
        for (char c : s.toCharArray()) { if (c == '<') tag = true; int i = tag ? -1 : a.indexOf(Character.toLowerCase(quita(c))); o.append(i >= 0 ? z.charAt(i) : c); if (c == '>') tag = false; }
        return o.toString();
    }
    private static char quita(char c) { int i = "áéíóúüÁÉÍÓÚÜ".indexOf(c); return i < 0 ? c : "aeiouuaeiouu".charAt(i); }

    private static double az(int i, int j) { long n = i * 374761393L + j * 668265263L; n = (n ^ (n >> 13)) * 1274126177L; return ((n ^ (n >> 16)) & 0xffff) / 65535.0; }
    /** Ruido suave entre 0 y 1. */
    static double ruido(double u, double v) { int i = (int) Math.floor(u), j = (int) Math.floor(v); double p = u - i, q = v - j; p = p * p * (3 - 2 * p); q = q * q * (3 - 2 * q); return (az(i, j) * (1 - p) + az(i + 1, j) * p) * (1 - q) + (az(i, j + 1) * (1 - p) + az(i + 1, j + 1) * p) * q; }
    static double r(double a, double b) { return a + R.nextDouble() * (b - a); }
    static int ri(int a, int b) { return b <= a ? a : a + R.nextInt(b - a + 1); }
    static <T> T uno(T... v) { return v[R.nextInt(v.length)]; }
    static int lim(int v, int a, int b) { return Math.max(a, Math.min(b, v)); }
    static double lim(double v, double a, double b) { return Math.max(a, Math.min(b, v)); }
    static Vector dir(Location de, Location a) { Vector v = a.toVector().subtract(de.toVector()); return v.lengthSquared() < 1e-6 ? new Vector(0, 1, 0) : v.normalize(); }
    static Vector plano(Vector v) { v = v.clone().setY(0); return v.lengthSquared() < 1e-6 ? new Vector(1, 0, 0) : v.normalize(); }

    static void son(Location l, String key, double vol, double tono) { try { l.getWorld().playSound(l, "minecraft:" + key, SoundCategory.MASTER, (float) vol, (float) tono); } catch (Throwable e) { /* nada */ } }
    static void sonP(Player p, String key, double vol, double tono) { try { p.playSound(p.getLocation(), "minecraft:" + key, SoundCategory.MASTER, (float) vol, (float) tono); } catch (Throwable e) { /* nada */ } }

    static Particle part(String n) {
        return PT.computeIfAbsent(n, k -> {
            String[][] eq = { { "dust", "REDSTONE" }, { "block", "BLOCK_CRACK", "BLOCK_DUST" }, { "explosion_emitter", "EXPLOSION_HUGE" }, { "explosion", "EXPLOSION_LARGE" }, { "poof", "EXPLOSION_NORMAL" },
                { "firework", "FIREWORKS_SPARK" }, { "large_smoke", "SMOKE_LARGE" }, { "smoke", "SMOKE_NORMAL" }, { "splash", "WATER_SPLASH" }, { "bubble", "WATER_BUBBLE" }, { "happy_villager", "VILLAGER_HAPPY" },
                { "totem_of_undying", "TOTEM" }, { "enchanted_hit", "CRIT_MAGIC" }, { "witch", "SPELL_WITCH" }, { "dripping_water", "DRIP_WATER" }, { "item_snowball", "SNOWBALL" }, { "enchant", "ENCHANTMENT_TABLE" }, { "angry_villager", "VILLAGER_ANGRY" } };
            try { return Particle.valueOf(k.toUpperCase(Locale.ROOT)); } catch (Throwable e) { /* nombre antiguo */ }
            for (String[] q : eq) if (q[0].equals(k)) for (int i = 1; i < q.length; i++) try { return Particle.valueOf(q[i]); } catch (Throwable e) { /* sigue */ }
            return Particle.CLOUD;
        });
    }
    static void par(Location l, String n, int c, double d, double v) { par(l, n, c, d, d, d, v); }
    static void par(Location l, String n, int c, double dx, double dy, double dz, double v) { try { l.getWorld().spawnParticle(part(n), l, c, dx, dy, dz, v); } catch (Throwable e) { /* pide datos */ } }
    static void polvo(Location l, Color c, double tam, int n, double d) { try { l.getWorld().spawnParticle(part("dust"), l, n, d, d, d, 0, new Particle.DustOptions(c, (float) tam)); } catch (Throwable e) { /* nada */ } }
    static void trozos(Location l, BlockData b, int n, double d) { if (b.getMaterial().isAir()) return; try { l.getWorld().spawnParticle(part("block"), l, n, d, d, d, .05, b); } catch (Throwable e) { /* nada */ } }
    static Color color(String hex) { try { return Color.fromRGB(Integer.parseInt(hex.replace("#", ""), 16)); } catch (Throwable e) { return Color.WHITE; } }

    static PotionEffectType poc(String n) { return LiveTok.effectType(n); }
    static void poc(LivingEntity e, String n, double seg, int nivel) { var t = poc(n); if (t != null) e.addPotionEffect(new PotionEffect(t, (int) (seg * 20), Math.max(0, nivel - 1), false, false, true)); }
    static void sinPoc(LivingEntity e, String n) { var t = poc(n); if (t != null) e.removePotionEffect(t); }

    static EntityType ent(String n) { EntityType t = LiveTok.mobType(n); return t == null ? EntityType.ZOMBIE : t; }
    /** Atributo por nombre (cambió de enum a registro en 1.21.3). */
    static void atr(LivingEntity e, String n, double v) {
        for (String k : new String[] { n, "GENERIC_" + n, "PLAYER_" + n }) {
            Object a = Compat.staticField(io.livetok.mc.attribute.Attribute.class, k);
            if (a instanceof io.livetok.mc.attribute.Attribute at) try { var i = e.getAttribute(at); if (i == null) { e.registerAttribute(at); i = e.getAttribute(at); } if (i != null) { i.setBaseValue(v); if (n.equals("MAX_HEALTH")) e.setHealth(v); } return; } catch (Throwable x) { return; }
        }
    }

    static void vel(Entity e, Vector v) { if (Double.isFinite(v.getX()) && Double.isFinite(v.getY()) && Double.isFinite(v.getZ())) { if (v.length() > 3.8) v = v.clone().normalize().multiply(3.8); e.setVelocity(v); } }
    static String reloj(int s) { return s >= 3600 ? String.format("%d:%02d:%02d", s / 3600, s / 60 % 60, s % 60) : String.format("%d:%02d", s / 60, s % 60); }
    static final String[] LANA = { "white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray", "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black" };
}
