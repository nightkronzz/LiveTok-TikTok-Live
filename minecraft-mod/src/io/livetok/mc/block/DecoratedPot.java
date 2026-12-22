package io.livetok.mc.block;
import java.util.*; import net.minecraft.world.level.block.entity.*; import net.minecraft.world.item.ItemStackTemplate;
public final class DecoratedPot extends BlockState {
    public enum Side { BACK, LEFT, RIGHT, FRONT }
    private final DecoratedPotBlockEntity e; private final ItemStackTemplate[] q = new ItemStackTemplate[4];
    DecoratedPot(Block b, DecoratedPotBlockEntity e) { super(b); this.e = e; }
    public void setSherd(Side s, io.livetok.mc.Material m) { q[s.ordinal()] = m == null || m.i == null ? null : ItemStackTemplate.fromNonEmptyStack(new net.minecraft.world.item.ItemStack(m.i)); }
    public boolean update(boolean a, boolean c) { return update(); }
    public boolean update() { e.decorations = new PotDecorations(Optional.ofNullable(q[0]), Optional.ofNullable(q[1]), Optional.ofNullable(q[2]), Optional.ofNullable(q[3])); e.setChanged(); b.getWorld().h.sendBlockUpdated(e.getBlockPos(), e.getBlockState(), e.getBlockState(), 2); return true; }
}
