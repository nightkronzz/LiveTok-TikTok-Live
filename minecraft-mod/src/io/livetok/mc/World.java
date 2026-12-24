package io.livetok.mc;
import java.util.*;
import java.util.concurrent.CompletableFuture;
import java.util.function.*;
import io.livetok.mc.block.Block;
import io.livetok.mc.block.data.BlockData;
import io.livetok.mc.entity.*;
import io.livetok.mc.inventory.ItemStack;
import io.livetok.mc.util.*;
import io.livetok.mc.util.Vector;
import net.minecraft.core.BlockPos;
import net.minecraft.core.particles.*;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.server.level.*;
import net.minecraft.world.entity.EntitySpawnReason;
import net.minecraft.world.level.levelgen.Heightmap;
import net.minecraft.world.phys.*;
public final class World {
    public final ServerLevel h; private final String nombre;
    /** Criatura que se está creando a propósito: el resto de apariciones en la arena se descarta. */
    public static net.minecraft.world.entity.Entity creando;
    World(ServerLevel l) { h = l; nombre = l.dimension().identifier().toString(); }
    public String getName() { return nombre; }
    public Block getBlockAt(int x, int y, int z) { return new Block(this, x, y, z); }
    public Block getBlockAt(Location l) { return new Block(this, l.getBlockX(), l.getBlockY(), l.getBlockZ()); }
    /** Vacía una columna de 16×16 entre dos alturas; se salta las secciones que ya son aire y devuelve lo que ha trabajado. */
    public int vacia(int cx, int cz, int x0, int y0, int z0, int x1, int y1, int z1) {
        var c = h.getChunkSource().getChunkNow(cx, cz); int n = 200; if (c == null) return 1; /* lo que no está cargado no se guarda: ya no existe */ var p = new BlockPos.MutableBlockPos(); var aire = net.minecraft.world.level.block.Blocks.AIR.defaultBlockState();
        for (int i = 0; i < c.getSectionsCount(); i++) { if (c.getSection(i).hasOnlyAir()) continue; int b = c.getSectionYFromSectionIndex(i) << 4; n += 4096; for (int y = Math.max(b, y0); y <= Math.min(b + 15, y1); y++) for (int x = Math.max(cx << 4, x0); x <= Math.min((cx << 4) + 15, x1); x++) for (int z = Math.max(cz << 4, z0); z <= Math.min((cz << 4) + 15, z1); z++) if (!c.getBlockState(p.set(x, y, z)).isAir()) h.setBlock(p, aire, 2 | 16 | 32); }
        return n;
    }
    /** Vacía de golpe una columna de un mundo que ya no se va a usar: escribe directo en el trozo, sin recalcular luz ni vecinos. Devuelve cuántos bloques quitó; lo que no está cargado se salta. */
    public int columna(int x, int z, int y0, int y1) {
        var c = h.getChunkSource().getChunkNow(x >> 4, z >> 4); if (c == null) return 0; int n = 0; var p = new BlockPos.MutableBlockPos(); var aire = net.minecraft.world.level.block.Blocks.AIR.defaultBlockState();
        for (int y = y1; y >= y0; y--) { var s = c.getSection(c.getSectionIndex(y)); if (s.hasOnlyAir() || s.getBlockState(x & 15, y & 15, z & 15).isAir()) continue; s.setBlockState(x & 15, y & 15, z & 15, aire, false); h.getChunkSource().blockChanged(p.set(x, y, z)); n++; } return n;
    }
    /** Igual, pero un trozo entero: se vacía y se vuelve a mandar a quien lo ve, mucho más ligero para el juego que ir bloque a bloque. */
    public int arrasa(int cx, int cz, int y0, int y1) {
        var c = h.getChunkSource().getChunkNow(cx, cz); if (c == null) return 0; int n = 0; var aire = net.minecraft.world.level.block.Blocks.AIR.defaultBlockState();
        for (int i = c.getSectionIndex(y0); i <= c.getSectionIndex(y1); i++) { var s = c.getSection(i); if (s.hasOnlyAir()) continue; int b = c.getSectionYFromSectionIndex(i) << 4; for (int y = Math.max(b, y0); y <= Math.min(b + 15, y1); y++) for (int x = 0; x < 16; x++) for (int z = 0; z < 16; z++) if (!s.getBlockState(x, y & 15, z).isAir()) { s.setBlockState(x, y & 15, z, aire, false); n++; } }
        if (n > 0) { var q = new net.minecraft.network.protocol.game.ClientboundLevelChunkWithLightPacket(c, h.getLightEngine(), null, null); for (ServerPlayer p : h.getChunkSource().chunkMap.getPlayers(new net.minecraft.world.level.ChunkPos(cx, cz), false)) p.connection.send(q); } return n;
    }
    public Chunk getChunkAt(int x, int z) { return new Chunk(this, x, z); }
    public Chunk getChunkAt(Location l) { return new Chunk(this, l.getBlockX() >> 4, l.getBlockZ() >> 4); }
    public CompletableFuture<Chunk> getChunkAtAsync(int x, int z) { Chunk c = new Chunk(this, x, z); return h.getChunkSource().addTicketAndLoadWithRadius(Chunk.PASE, new net.minecraft.world.level.ChunkPos(x, z), 0).thenApplyAsync(q -> c, Bukkit.S); }
    public List<Entity> getEntities() { List<Entity> l = new ArrayList<>(); for (var e : h.getAllEntities()) l.add(Entity.de(e)); return l; }
    public Collection<Entity> getNearbyEntities(Location l, double x, double y, double z) { List<Entity> o = new ArrayList<>(); for (var e : h.getEntities((net.minecraft.world.entity.Entity) null, new AABB(l.getX() - x, l.getY() - y, l.getZ() - z, l.getX() + x, l.getY() + y, l.getZ() + z), q -> true)) o.add(Entity.de(e)); return o; }
    public Collection<Entity> getNearbyEntities(Location l, double x, double y, double z, Predicate<Entity> f) { Collection<Entity> o = getNearbyEntities(l, x, y, z); o.removeIf(e -> !f.test(e)); return o; }
    public List<Player> getPlayers() { List<Player> l = new ArrayList<>(); for (ServerPlayer p : h.players()) l.add(Bukkit.jugador(p)); return l; }
    public int getHighestBlockYAt(int x, int z) { h.getChunk(x >> 4, z >> 4); return h.getHeight(Heightmap.Types.MOTION_BLOCKING, x, z) - 1; }
    public int getHighestBlockYAt(Location l) { return getHighestBlockYAt(l.getBlockX(), l.getBlockZ()); }
    public int getHighestBlockYAt(int x, int z, HeightMap m) { h.getChunk(x >> 4, z >> 4); return h.getHeight(m.t, x, z) - 1; }
    public Block getHighestBlockAt(int x, int z) { return getBlockAt(x, getHighestBlockYAt(x, z), z); }
    public Block getHighestBlockAt(Location l) { return getHighestBlockAt(l.getBlockX(), l.getBlockZ()); }
    public Block getHighestBlockAt(int x, int z, HeightMap m) { return getBlockAt(x, getHighestBlockYAt(x, z, m), z); }
    public int getMaxHeight() { return h.getMaxY() + 1; }
    public int getMinHeight() { return h.getMinY(); }
    public Location getSpawnLocation() { var r = Bukkit.S.getRespawnData(); if (r.dimension() == h.dimension()) return new Location(this, r.pos().getX() + .5, r.pos().getY(), r.pos().getZ() + .5); return new Location(this, .5, getHighestBlockYAt(0, 0) + 1, .5); }
    public long getTime() { return h.getDefaultClockTime() % 24000; }
    public void setTime(long t) { var c = h.dimensionType().defaultClock(); if (c.isPresent()) { long a = h.getDefaultClockTime(); h.clockManager().setTotalTicks(c.get(), a - Math.floorMod(a, 24000L) + t); } }
    public void setStorm(boolean b) { Bukkit.S.setWeatherParameters(b ? 0 : 6000, b ? 6000 : 0, b, false); }
    public void setThundering(boolean b) { if (b) Bukkit.S.setWeatherParameters(0, 6000, true, true); }
    public void setWeatherDuration(int t) { var d = Bukkit.S.getWeatherData(); d.setRainTime(t); }
    public void setThunderDuration(int t) { var d = Bukkit.S.getWeatherData(); d.setThunderTime(t); }
    public void createExplosion(Location l, float f, boolean fuego, boolean rompe) { h.explode(null, l.getX(), l.getY(), l.getZ(), f, fuego, rompe ? net.minecraft.world.level.Level.ExplosionInteraction.TNT : net.minecraft.world.level.Level.ExplosionInteraction.NONE); }
    public void createExplosion(Location l, float f) { createExplosion(l, f, false, true); }
    public Item dropItem(Location l, ItemStack i) { var e = new net.minecraft.world.entity.item.ItemEntity(h, l.getX(), l.getY(), l.getZ(), i.h.copy()); e.setPickUpDelay(10); return (Item) mete(e); }
    private Entity mete(net.minecraft.world.entity.Entity e) { var a = creando; creando = e; try { h.addFreshEntity(e); } finally { creando = a; } return Entity.de(e); }
    public Entity spawnEntity(Location l, EntityType t) {
        var e = t.t.create(h, EntitySpawnReason.COMMAND); if (e == null) return null;
        e.snapTo(l.getX(), l.getY(), l.getZ(), l.getYaw(), l.getPitch()); e.setYHeadRot(l.getYaw());
        if (e instanceof net.minecraft.world.entity.Mob m) { m.finalizeSpawn(h, h.getCurrentDifficultyAt(m.blockPosition()), EntitySpawnReason.COMMAND, null); if (m.isPassenger()) m.stopRiding(); for (var q : new ArrayList<>(m.getPassengers())) q.discard(); }
        return mete(e);
    }
    public <T extends Entity> T spawn(Location l, Class<T> c) { return spawn(l, c, x -> {}); }
    @SuppressWarnings("unchecked") public <T extends Entity> T spawn(Location l, Class<T> c, Consumer<? super T> f) {
        net.minecraft.world.entity.EntityType<?> t = EntityType.de(c); if (t == null) throw new IllegalArgumentException("No se puede crear " + c.getSimpleName());
        var e = t.create(h, EntitySpawnReason.COMMAND); e.snapTo(l.getX(), l.getY(), l.getZ(), l.getYaw(), l.getPitch()); e.setYHeadRot(l.getYaw());
        if (e instanceof net.minecraft.world.entity.Mob m) m.finalizeSpawn(h, h.getCurrentDifficultyAt(m.blockPosition()), EntitySpawnReason.COMMAND, null);
        T w = (T) Entity.de(e); f.accept(w); mete(e); return w;
    }
    public Arrow spawnArrow(Location l, Vector v, float vel, float dis) { var a = new net.minecraft.world.entity.projectile.arrow.Arrow(h, l.getX(), l.getY(), l.getZ(), new net.minecraft.world.item.ItemStack(net.minecraft.world.item.Items.ARROW), null); a.shoot(v.getX(), v.getY(), v.getZ(), vel, dis); return (Arrow) mete(a); }
    public FallingBlock spawnFallingBlock(Location l, BlockData b) { var e = new net.minecraft.world.entity.item.FallingBlockEntity(h, l.getX(), l.getY(), l.getZ(), b.s); e.time = 1; e.setStartPos(BlockPos.containing(l.getX(), l.getY(), l.getZ())); return (FallingBlock) mete(e); }
    public void strikeLightning(Location l) { rayo(l, false); }
    public void strikeLightningEffect(Location l) { rayo(l, true); }
    private void rayo(Location l, boolean v) { var e = net.minecraft.world.entity.EntityTypes.LIGHTNING_BOLT.create(h, EntitySpawnReason.EVENT); e.snapTo(l.getX(), l.getY(), l.getZ(), 0, 0); e.setVisualOnly(v); mete(e); }
    public void playSound(Location l, String k, SoundCategory c, float v, float t) { sonido(null, l, k, v, t); }
    void sonido(ServerPlayer uno, Location l, String k, float v, float t) { suena(uno, l, k, v, t); }
    public void suena(ServerPlayer uno, Location l, String k, float v, float t) {
        var id = net.minecraft.resources.Identifier.tryParse(k); if (id == null) return; var ev = BuiltInRegistries.SOUND_EVENT.get(id);
        net.minecraft.core.Holder<net.minecraft.sounds.SoundEvent> hs = ev.isPresent() ? ev.get() : net.minecraft.core.Holder.direct(net.minecraft.sounds.SoundEvent.createVariableRangeEvent(id));
        var p = new net.minecraft.network.protocol.game.ClientboundSoundPacket(hs, net.minecraft.sounds.SoundSource.MASTER, l.getX(), l.getY(), l.getZ(), v, t, h.getRandom().nextLong());
        if (uno != null) uno.connection.send(p); else Bukkit.S.getPlayerList().broadcast(null, l.getX(), l.getY(), l.getZ(), v > 1 ? 16 * v : 16, h.dimension(), p);
    }
    public void spawnParticle(Particle p, Location l, int n, double x, double y, double z, double v) { spawnParticle(p, l, n, x, y, z, v, null); }
    public void spawnParticle(Particle p, Location l, int n, double x, double y, double z, double v, Object d) {
        ParticleOptions o = p.con(d); if (o == null) return;
        for (ServerPlayer q : h.players()) h.sendParticles(q, o, true, false, l.getX(), l.getY(), l.getZ(), n, x, y, z, v);
    }
    /** Primera criatura que cruza el rayo. */
    public RayTraceResult rayTraceEntities(Location a, Vector d, double dist, double ancho, Predicate<Entity> f) {
        Vec3 o = new Vec3(a.getX(), a.getY(), a.getZ()), q = o.add(new Vec3(d.getX(), d.getY(), d.getZ()).normalize().scale(dist)); Entity m = null; double md = 1e18;
        for (var e : h.getEntities((net.minecraft.world.entity.Entity) null, new AABB(o, q).inflate(ancho + 1), x -> true)) { Entity w = Entity.de(e); if (f != null && !f.test(w)) continue; var c = e.getBoundingBox().inflate(ancho).clip(o, q); double k = e.getBoundingBox().inflate(ancho).contains(o) ? 0 : c.isPresent() ? c.get().distanceToSqr(o) : 1e18; if (k < md) { md = k; m = w; } }
        return m == null ? null : new RayTraceResult(m);
    }
}
