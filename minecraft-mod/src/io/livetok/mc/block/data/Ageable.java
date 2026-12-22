package io.livetok.mc.block.data;
import net.minecraft.world.level.block.state.*; import net.minecraft.world.level.block.state.properties.IntegerProperty;
public final class Ageable extends BlockData { private final IntegerProperty p; Ageable(BlockState s, IntegerProperty p) { super(s); this.p = p; }
    public int getAge() { return s.getValue(p); } public int getMaximumAge() { int m = 0; for (int v : p.getPossibleValues()) m = Math.max(m, v); return m; } }
