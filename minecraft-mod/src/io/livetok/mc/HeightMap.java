package io.livetok.mc;
import net.minecraft.world.level.levelgen.Heightmap;
public enum HeightMap { MOTION_BLOCKING(Heightmap.Types.MOTION_BLOCKING), MOTION_BLOCKING_NO_LEAVES(Heightmap.Types.MOTION_BLOCKING_NO_LEAVES), WORLD_SURFACE(Heightmap.Types.WORLD_SURFACE), OCEAN_FLOOR(Heightmap.Types.OCEAN_FLOOR); public final Heightmap.Types t; HeightMap(Heightmap.Types t) { this.t = t; } }
