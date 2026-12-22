package io.livetok.mc.block.data;
import java.util.*;
import io.livetok.mc.Material;
import net.minecraft.world.level.block.state.*;
import net.minecraft.world.level.block.state.properties.IntegerProperty;
public class BlockData {
    private static final Map<BlockState, BlockData> T = new IdentityHashMap<>();
    public final BlockState s; private Material m; BlockData(BlockState s) { this.s = s; }
    public static BlockData de(BlockState s) { BlockData d = T.get(s); if (d == null) { IntegerProperty a = null; for (var p : s.getProperties()) if (p instanceof IntegerProperty i && p.getName().equals("age")) a = i; T.put(s, d = a == null ? new BlockData(s) : new Ageable(s, a)); } return d; }
    public Material getMaterial() { return m == null ? m = Material.de(s.getBlock()) : m; }
}
