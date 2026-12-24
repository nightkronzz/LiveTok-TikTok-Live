package io.livetok.mod;
import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.util.concurrent.CompletableFuture;
import java.util.stream.Stream;
import com.mojang.serialization.*;
import com.mojang.serialization.codecs.RecordCodecBuilder;
import net.minecraft.core.*;
import net.minecraft.core.registries.*;
import net.minecraft.resources.*;
import net.minecraft.server.MinecraftServer;
import net.minecraft.server.level.*;
import net.minecraft.util.random.WeightedList;
import net.minecraft.world.level.*;
import net.minecraft.world.level.biome.*;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.chunk.*;
import net.minecraft.world.level.gamerules.*;
import net.minecraft.world.level.levelgen.*;
import net.minecraft.world.level.levelgen.blending.Blender;
import net.minecraft.world.level.levelgen.densityfunction.SamplerContext;
import net.minecraft.world.level.storage.LevelResource;
/** Los dos mundos del mod: el de las arenas (vacío, una franja y un cielo por modo) y el de la TNT (un llano entero de TNT). */
public final class Mundos {
    private Mundos() {}
    public static final ResourceKey<Level> ARENA = ResourceKey.create(Registries.DIMENSION, id("arena")), TNT = ResourceKey.create(Registries.DIMENSION, id("tntbox"));
    public static Identifier id(String s) { return Identifier.fromNamespaceAndPath("livetok", s); }
    /** Altura del suelo de TNT y número de capas de cada mundo de TNT. */
    public static final int TNT_ALTO = 64; public static volatile int tntCapas = 12;
    static void registra() { Registry.register(BuiltInRegistries.CHUNK_GENERATOR, id("mundo"), Generador.CODEC); Registry.register(BuiltInRegistries.BIOME_SOURCE, id("franjas"), Franjas.CODEC); }
    public static boolean nuestro(Level l) { return l != null && (l.dimension() == ARENA || l.dimension() == TNT); }
    /** Nada de estos mundos se conserva entre arranques: así nunca quedan restos de una partida. */
    static void barre(MinecraftServer s) {
        for (String d : new String[] { "arena", "tntbox" }) for (String t : new String[] { "region", "entities", "poi" }) {
            Path p = s.getWorldPath(LevelResource.ROOT).resolve("dimensions/livetok/" + d + "/" + t); if (!Files.isDirectory(p)) continue;
            try (Stream<Path> l = Files.list(p)) { for (Path q : l.toList()) if (q.getFileName().toString().endsWith(".mca")) Files.deleteIfExists(q); } catch (IOException e) { LiveTok.LOG.warn("Mundo {}: {}", d, e.toString()); }
        }
    }
    private static GameRules reglas; static boolean sueltan;
    static void prepara(MinecraftServer s) {
        reglas = s.getGameRules().copy(s.getWorldData().enabledFeatures());
        for (GameRule<Boolean> g : List.of(GameRules.ADVANCE_TIME, GameRules.ADVANCE_WEATHER, GameRules.SPAWN_MOBS, GameRules.SPAWN_MONSTERS, GameRules.SPAWN_PATROLS, GameRules.SPAWN_PHANTOMS, GameRules.SPAWN_WANDERING_TRADERS, GameRules.SPAWN_WARDENS, GameRules.MOB_GRIEFING, GameRules.BLOCK_DROPS, GameRules.ENTITY_DROPS, GameRules.MOB_DROPS, GameRules.RAIDS, GameRules.SPREAD_VINES, GameRules.SHOW_DEATH_MESSAGES)) reglas.set(g, false, null);
        for (GameRule<Boolean> g : List.of(GameRules.KEEP_INVENTORY, GameRules.IMMEDIATE_RESPAWN, GameRules.TNT_EXPLODES, GameRules.FALL_DAMAGE, GameRules.PVP)) reglas.set(g, true, null);
        reglas.set(GameRules.RANDOM_TICK_SPEED, 0, null); reglas.set(GameRules.FIRE_SPREAD_RADIUS_AROUND_PLAYER, 0, null);
    }
    public static GameRules reglas(ServerLevel l) { return reglas != null && nuestro(l) ? reglas : null; }
    /** En «Un Bloque» sí caen objetos; en el resto de arenas no. */
    public static void sueltan(boolean b) { if (reglas == null) return; sueltan = b; reglas.set(GameRules.BLOCK_DROPS, b, null); reglas.set(GameRules.MOB_DROPS, b, null); }

    /** Reparte los biomas por franjas de 3000 bloques, una por modo. */
    public static final class Franjas extends BiomeSource {
        public static final MapCodec<Franjas> CODEC = RecordCodecBuilder.mapCodec(i -> i.group(Biome.LIST_CODEC.fieldOf("biomas").forGetter(f -> f.bs), Codec.INT.fieldOf("ancho").forGetter(f -> f.ancho)).apply(i, Franjas::new));
        final HolderSet<Biome> bs; final int ancho; Franjas(HolderSet<Biome> bs, int ancho) { this.bs = bs; this.ancho = ancho; }
        @Override protected MapCodec<? extends BiomeSource> codec() { return CODEC; }
        @Override protected Stream<Holder<Biome>> collectPossibleBiomes() { return bs.stream(); }
        @Override public BiomeResolver createResolver(Climate.Sampler s) { return (x, y, z) -> bs.get(Math.max(0, Math.min(bs.size() - 1, Math.floorDiv((x << 2) + ancho / 2, ancho)))); }
    }
    public static final class Generador extends ChunkGenerator {
        public static final MapCodec<Generador> CODEC = RecordCodecBuilder.mapCodec(i -> i.group(BiomeSource.CODEC.fieldOf("biome_source").forGetter(g -> g.biomeSource), Codec.BOOL.optionalFieldOf("tnt", false).forGetter(g -> g.tnt)).apply(i, Generador::new));
        final boolean tnt; Generador(BiomeSource b, boolean tnt) { super(b); this.tnt = tnt; }
        @Override protected MapCodec<? extends ChunkGenerator> codec() { return CODEC; }
        @Override public CompletableFuture<ChunkAccess> buildTerrain(ChunkAccess c, Blender b, RandomState r, StructureManager e, BiomeManager m, WorldGenRegion g, Set<Holder<Biome>> bs) {
            if (tnt) { BlockState s = Blocks.TNT.defaultBlockState(); BlockPos.MutableBlockPos p = new BlockPos.MutableBlockPos(); Heightmap o = c.getOrCreateHeightmapUnprimed(Heightmap.Types.OCEAN_FLOOR_WG), w = c.getOrCreateHeightmapUnprimed(Heightmap.Types.WORLD_SURFACE_WG); int n = tntCapas;
                for (int y = TNT_ALTO - n + 1; y <= TNT_ALTO; y++) for (int x = 0; x < 16; x++) for (int z = 0; z < 16; z++) { c.setBlockState(p.set(x, y, z), s); o.update(x, y, z, s); w.update(x, y, z, s); } }
            return CompletableFuture.completedFuture(c);
        }
        @Override public void spawnOriginalMobs(WorldGenRegion g) {}
        @Override public int getGenDepth() { return 384; } @Override public int getSeaLevel() { return -64; } @Override public int getMinY() { return -64; }
        @Override public int getBaseHeight(int x, int z, Heightmap.Types t, LevelHeightAccessor l, RandomState r) { return tnt ? TNT_ALTO + 1 : l.getMinY(); }
        @Override public NoiseColumn getBaseColumn(int x, int z, LevelHeightAccessor l, RandomState r) { return new NoiseColumn(l.getMinY(), new BlockState[0]); }
        @Override public void addDebugScreenInfo(List<String> l, RandomState r, BlockPos p, SamplerContext s) {}
        @Override public WeightedList<MobSpawnSettings.SpawnerData> getMobsAt(Level l, StructureManager e, net.minecraft.world.entity.MobCategory c, BlockPos p) { return WeightedList.of(); }
        @Override public void applyBiomeDecoration(WorldGenLevel l, ChunkAccess c, StructureManager e) {}
    }
    /** Tiene permiso para usar /lt (el dueño del mundo o un operador). */
    public static boolean manda(io.livetok.mc.entity.Player p) { return net.minecraft.commands.Commands.hasPermission(net.minecraft.commands.Commands.LEVEL_GAMEMASTERS).test(p.jug().createCommandSourceStack()) || io.livetok.mc.Bukkit.S.isSingleplayerOwner(p.jug().nameAndId()); }
}
