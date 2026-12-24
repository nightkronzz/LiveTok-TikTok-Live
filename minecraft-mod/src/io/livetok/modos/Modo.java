package io.livetok.modos;

import io.livetok.mod.*;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.TreeMap;
import java.util.function.Predicate;

import io.livetok.mc.Location;
import io.livetok.mc.Material;
import io.livetok.mc.World;
import io.livetok.mc.block.Block;
import io.livetok.mc.block.data.BlockData;
import io.livetok.mc.entity.Entity;
import io.livetok.mc.entity.LivingEntity;
import io.livetok.mc.entity.Mob;
import io.livetok.mc.entity.Player;
import io.livetok.mc.event.entity.EntityDamageByEntityEvent;
import io.livetok.mc.event.entity.EntityDamageEvent;
import io.livetok.mc.event.entity.ProjectileHitEvent;
import io.livetok.mc.event.player.PlayerInteractEvent;
import io.livetok.mc.inventory.ItemStack;
import io.livetok.mc.util.Vector;

/** Base de todos los modos: construcción relativa a un origen, reglas por defecto y puntos de enganche. */
abstract class Modo {
    Motor m; Motor.Def d; World w; int X, Y = 100, Z;
    int ax = 8, az = 8, acx, acz, ay;            // media anchura de la arena, su centro y la altura del terreno de alrededor
    TreeMap<Integer, Map<Long, BlockData>> obra; // plano mientras se construye
    int x1 = 99999999, y1 = 9999, z1 = 99999999, x2 = -99999999, y2 = -9999, z2 = -99999999;
    int t;                                       // ticks de partida
    final java.util.Set<io.livetok.mc.Chunk> trozos = new java.util.HashSet<>(); // trozos de mundo que se mantienen cargados

    int op(String k) { return m.op(k); }
    boolean mundoReal() { return false; }
    World mundo() { return m.arena; }
    /** Trozos de mundo alrededor del centro que se cargan antes de empezar (0 = solo lo construido). */
    int carga() { return 0; }
    boolean conPaisaje() { return true; }
    boolean creativo() { return false; }
    String textoObra() { return "construyendo"; }
    /** En tu mundo: ¿se evita la muerte? */
    boolean inmortal() { return false; }
    void salvado(Player p) {}
    /** Explosión de una criatura del modo; true si el modo ya se encargó. */
    boolean explosion(Entity e, Location l) { return false; }
    /** Una explosión de verdad (no un golpe ni un pisotón). */
    void revienta(Location c, double r, String by) { impacto(c, r, by); }
    /** Ticks entre perder y volver a empezar. */
    int pausaPerder() { return 50; }
    static boolean enemigo(Entity e) { return e != null && e.h instanceof net.minecraft.world.entity.monster.Enemy; }
    void medidas() {}
    abstract void construir();
    abstract Location inicio();
    void equipar(Player p) {}
    void empezar() {}
    void tick() {}
    void segundo() {}
    void terminar() {}
    boolean listo() { return false; }
    double progreso() { return 0; }
    String estado() { return ""; }
    void lineas(List<String> l) {}
    int limite() { return Y - 12; }
    void caer(Player p) { m.lleva(p, inicio()); U.sonP(p, "entity.enderman.teleport", .7, 1); }
    void morir(Player p) { m.perder(); }
    /** ¿Este daño le quita vida de verdad? Si no, solo empuja. */
    boolean danio(Player p, EntityDamageEvent e) { return false; }
    boolean rompe(Player p, Block b) { return rompible(b); }
    void roto(Player p, Block b) {}
    boolean pone(Player p, Block b) { return false; }
    void puesto(Player p, Block b) {}
    boolean rompible(Block b) { return false; }
    boolean aterriza(io.livetok.mc.entity.FallingBlock f, Block b) { return dentro(b); }
    void golpe(Entity e, Player p, EntityDamageByEntityEvent ev) {}
    void muerto(LivingEntity e, Player k) {}
    void proyectil(ProjectileHitEvent e) {}
    void clic(PlayerInteractEvent e) {}
    boolean clicEntidad(Player p, Entity e, ItemStack it) { return false; }
    boolean efecto(String e, int n, String by) { return false; }
    /** Suma la victoria al marcador propio del modo y devuelve el total que se compara con la meta. */
    int gano(int v) { return v; }
    String textoGana() { return null; }
    void metaCumplida() {}
    void avanzar(int n, String by) {}
    double empuje() { return 1; }
    /** Rehace la arena para otra ronda. */
    void reiniciar() { viajes.clear(); m.limpiaEntidades(); }
    boolean agua() { return false; }

    // ---------- construcción ----------
    static long k(int x, int z) { return ((long) x << 32) | (z & 0xffffffffL); }
    void pon(int x, int y, int z, BlockData b) {
        int gx = X + x, gy = Y + y, gz = Z + z;
        if (gy < w.getMinHeight() || gy >= w.getMaxHeight()) return;
        x1 = Math.min(x1, gx); x2 = Math.max(x2, gx); y1 = Math.min(y1, gy); y2 = Math.max(y2, gy); z1 = Math.min(z1, gz); z2 = Math.max(z2, gz);
        if (obra != null) obra.computeIfAbsent(gy, q -> new HashMap<>()).put(k(gx, gz), b); else w.getBlockAt(gx, gy, gz).setBlockData(b, false);
    }
    void pon(int x, int y, int z, String b) { pon(x, y, z, U.b(b)); }
    /** Bloque al azar de una mezcla «piedra,piedra,musgo». */
    void mez(int x, int y, int z, String mezcla) {
        String[] s = mezcla.split(","); if (s.length > 1 && s[0].matches("grass_block|mycelium|crimson_nylium|black_concrete")) { pon(x, y, z, U.b(mancha(x, z, s))); return; }
        pon(x, y, z, U.b(s[U.R.nextInt(s.length)]));
    }
    /** El primer material domina y los demás salen en manchas suaves, como en un prado de verdad. */
    static String mancha(int x, int z, String[] s) {
        double v = U.ruido(x * .17 + 31, z * .17) * .86 + U.R.nextDouble() * .14; if (v < .66) return s[0];
        List<String> o = new ArrayList<>(); for (String q : s) if (!q.equals(s[0]) && !o.contains(q)) o.add(q); return o.isEmpty() ? s[0] : o.get(U.lim((int) ((U.ruido(x * .06 + 7, z * .06 + 90) * 1.3 - .15) * o.size()), 0, o.size() - 1));
    }
    void caja(int a, int b, int c, int x, int y, int z, String mezcla) { for (int i = Math.min(a, x); i <= Math.max(a, x); i++) for (int j = Math.min(b, y); j <= Math.max(b, y); j++) for (int l = Math.min(c, z); l <= Math.max(c, z); l++) mez(i, j, l, mezcla); }
    void hueca(int a, int b, int c, int x, int y, int z, String mezcla) { for (int i = a; i <= x; i++) for (int j = b; j <= y; j++) for (int l = c; l <= z; l++) if (i == a || i == x || l == c || l == z) mez(i, j, l, mezcla); }
    void disco(int cx, int y, int cz, double r, String mezcla) { int q = (int) Math.ceil(r); for (int i = -q; i <= q; i++) for (int j = -q; j <= q; j++) if (i * i + j * j <= r * r + .5) mez(cx + i, y, cz + j, mezcla); }
    Block bl(int x, int y, int z) { return w.getBlockAt(X + x, Y + y, Z + z); }
    Location loc(double x, double y, double z) { return new Location(w, X + x, Y + y, Z + z); }
    boolean dentro(Block b) { return b.getX() >= x1 && b.getX() <= x2 && b.getZ() >= z1 && b.getZ() <= z2 && b.getY() >= y1 - 2 && b.getY() <= y2 + 60; }
    int[] todo;
    /** Guarda hasta dónde llega el paisaje y empieza a medir solo la arena. */
    void marco() { todo = new int[] { x1, y1, z1, x2, y2, z2 }; x1 = z1 = 99999999; y1 = 9999; x2 = z2 = -99999999; y2 = -9999; }
    int[] limites() { int[] q = { x1, y1, z1, x2, y2, z2 }; if (todo != null) for (int i = 0; i < 3; i++) { q[i] = Math.min(q[i], todo[i]); q[i + 3] = Math.max(q[i + 3], todo[i + 3]); } return q; }
    void vacia(Predicate<Block> q) { for (int x = x1; x <= x2; x++) for (int z = z1; z <= z2; z++) for (int y = Math.max(w.getMinHeight(), y1); y <= Math.min(w.getMaxHeight() - 1, y2); y++) { Block b = w.getBlockAt(x, y, z); if (!b.getType().isAir() && (q == null || q.test(b))) b.setBlockData(U.AIRE, false); } }

    // ---------- objetivos de los efectos ----------
    /** Punto donde cae un desastre: por defecto cerca del jugador, dentro de la arena. */
    Location blanco() {
        Player p = m.jug(); Location l = p == null ? inicio() : p.getLocation();
        return l.add(U.r(-3, 3), 0, U.r(-3, 3));
    }
    /** Centro para los modelos grandes. */
    Location centro() { return blanco(); }
    double radioArena() { return Math.min(Math.max(ax, az), 14); }

    /** Lo que hace una explosión en este modo: rompe lo rompible, suelta escombros y empuja. */
    int impacto(Location c, double r, String by) {
        int n = 0, q = (int) Math.ceil(r); List<Block> rotos = new ArrayList<>();
        for (int x = -q; x <= q; x++) for (int y = -q; y <= q; y++) for (int z = -q; z <= q; z++) {
            if (x * x + y * y + z * z > r * r) continue;
            Block b = c.getWorld().getBlockAt(c.getBlockX() + x, c.getBlockY() + y, c.getBlockZ() + z);
            if (b.getType().isAir() || !rompible(b)) continue;
            rotos.add(b);
        }
        for (Block b : rotos) { if (n < 60 && U.R.nextInt(Math.max(1, rotos.size() / 10)) == 0) m.escombro(b.getLocation().add(.5, .5, .5), b.getBlockData(), c); b.setBlockData(U.AIRE, false); quitado(b); n++; }
        empujar(c, r + 2.5, .55 + r * .12, by);
        return n;
    }
    void quitado(Block b) {}
    void empujar(Location c, double r, double f, String by) {
        for (Player p : m.jugs()) {
            double k = p.getLocation().distance(c); if (k > r || m.protegido(p)) continue;
            Vector v = U.plano(p.getLocation().toVector().subtract(c.toVector())).multiply(f * empuje() * (1 - k / (r + 1))); v.setY(.28 + .3 * (1 - k / r)); U.vel(p, p.getVelocity().add(v));
        }
    }
    boolean pisa(Player p) { return ((Entity) p).isOnGround(); }
    Player cerca(Location l, double r) { Player o = null; double d = r * r; for (Player p : m.jugs()) if (p.getWorld() == l.getWorld()) { double q = p.getLocation().distanceSquared(l); if (q < d) { d = q; o = p; } } return o; }

    // ---------- criaturas ----------
    LivingEntity mob(String tipo, Location l, String by) {
        Entity e = l.getWorld().spawnEntity(l, U.ent(tipo)); m.marca(e); m.nombra(e, by); e.setPersistent(false);
        if (e instanceof LivingEntity le) { le.setRemoveWhenFarAway(false); le.setCanPickupItems(false); if (le instanceof io.livetok.mc.entity.Ageable a) a.setAdult(); if (le instanceof io.livetok.mc.entity.Zombie z) try { z.setShouldBurnInDay(false); } catch (Throwable x) { /* nada */ } if (le instanceof io.livetok.mc.entity.AbstractSkeleton s) try { s.setShouldBurnInDay(false); } catch (Throwable x) { /* nada */ }
            if (le instanceof io.livetok.mc.entity.PiglinAbstract g) g.setImmuneToZombification(true);
            U.par(l.clone().add(0, 1, 0), "poof", 12, .4, .03); return le; }
        return null;
    }
    /** Viste a una criatura: leather, chainmail, iron, golden, diamond, netherite. */
    <E extends LivingEntity> E viste(E e, String mat, String arma) {
        var q = e.getEquipment(); if (q == null) return e;
        if (mat != null) { q.setHelmet(U.it(mat + "_helmet", 1)); q.setChestplate(U.it(mat + "_chestplate", 1)); q.setLeggings(U.it(mat + "_leggings", 1)); q.setBoots(U.it(mat + "_boots", 1)); }
        else if (e instanceof io.livetok.mc.entity.Zombie || e instanceof io.livetok.mc.entity.AbstractSkeleton) q.setHelmet(null);
        if (arma != null) q.setItemInMainHand(U.it(arma, 1));
        return e;
    }
    void objetivo(LivingEntity e, LivingEntity a) { if (e instanceof Mob x && a != null) try { x.setTarget(a); } catch (Throwable q) { /* nada */ } }
    void anda(LivingEntity e, Location a, double v) { if (e instanceof Mob x) try { x.getPathfinder().moveTo(a, v); } catch (Throwable q) { /* nada */ } }
    final Map<java.util.UUID, Integer> viajes = new HashMap<>(); private int nviaje;
    boolean viajando(Player p) { return viajes.containsKey(p.getUniqueId()); }
    /** Lleva al jugador volando hasta un punto, con un modelo que lo acompaña. Un viaje nuevo sustituye al anterior. */
    void viaja(Player p, Location d, double arco, String def, double esc, double dy, String by, java.util.function.BiConsumer<Modelo, Integer> pose, Runnable fin) {
        Location a = p.getLocation().clone(); int id = ++nviaje, tk = U.lim((int) (a.distance(d) * .9) + 12, 16, 80); viajes.put(p.getUniqueId(), id);
        Modelo x = def == null ? null : new Modelo(m, a.clone().add(0, dy, 0), (float) esc, def).llama(by); if (x != null) { x.hacia(U.plano(d.toVector().subtract(a.toVector()))); x.pose(0); }
        m.cada(1, tk + 2, t -> {
            if (!p.isOnline() || !Integer.valueOf(id).equals(viajes.get(p.getUniqueId()))) { if (x != null) x.quitar(); return false; }
            double f = Math.min(1, (double) t / tk), s = f * f * (3 - 2 * f); Location q = a.clone().add(d.toVector().subtract(a.toVector()).multiply(s)).add(0, Math.sin(f * Math.PI) * arco, 0); p.setFallDistance(0);
            U.vel(p, q.toVector().subtract(p.getLocation().toVector()).multiply(.55)); if (x != null) { x.va(p.getLocation().add(0, dy, 0)); if (pose != null && t % 2 == 0) pose.accept(x, t); } if (t % 2 == 0) U.par(p.getLocation(), "cloud", 3, .3, .02);
            if (t >= tk) { viajes.remove(p.getUniqueId()); if (x != null) x.quitar(); Location l = d.clone(); l.setDirection(p.getLocation().getDirection()); m.lleva(p, l); if (fin != null) fin.run(); return false; } return true;
        });
    }
    final Map<String, io.livetok.mc.entity.TextDisplay> rots = new HashMap<>();
    /** Texto 3D fijo de la arena: se crea una vez y luego solo cambia. */
    void rotulo(String k, Location l, String s, double esc) {
        var e = rots.get(k); if (e != null && !e.isValid()) e = null;
        s = m.tema(s, false); if (e == null) { rots.put(k, m.cartel(l, s, esc)); return; }
        e.text(U.mm(s)); if (e.getLocation().distanceSquared(l) > .01) e.teleport(l);
    }
    static void rellena(Player p, int hueco, ItemStack i) { p.getInventory().setItem(hueco, i); }
    static boolean es(Block b, String s) { return b.getType().name().contains(s); }
    static boolean aire(Block b) { return b.getType().isAir(); }
}