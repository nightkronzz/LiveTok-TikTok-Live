package io.livetok.mc.block;
import java.util.*;
import io.livetok.mc.*;
import io.livetok.mc.block.data.BlockData;
import io.livetok.mc.inventory.ItemStack;
import net.minecraft.core.BlockPos;
public final class Block {
    final World w; final int x, y, z; private BlockPos p;
    /** Sin avisar a los vecinos ni soltar objetos: 2 clientes + 16 forma conocida + 32 sin objetos + 256 sin efectos de bloque con datos + 512 sin caída al colocar. */
    static final int CALLADO = 2 | 16 | 32 | 256 | 512;
    public Block(World w, int x, int y, int z) { this.w = w; this.x = x; this.y = y; this.z = z; }
    public BlockPos pos() { return p == null ? p = new BlockPos(x, y, z) : p; }
    public World getWorld() { return w; } public int getX() { return x; } public int getY() { return y; } public int getZ() { return z; }
    public Location getLocation() { return new Location(w, x, y, z); }
    public BlockData getBlockData() { return BlockData.de(w.h.getBlockState(pos())); }
    public Material getType() { return getBlockData().getMaterial(); }
    public void setBlockData(BlockData d) { setBlockData(d, true); }
    public void setBlockData(BlockData d, boolean fis) { w.h.setBlock(pos(), d.s, fis ? 3 : CALLADO); }
    public void setType(Material m) { setBlockData(m.createBlockData(), true); }
    public void setType(Material m, boolean fis) { setBlockData(m.createBlockData(), fis); }
    public boolean isLiquid() { return w.h.getBlockState(pos()).liquid(); }
    public Block getRelative(BlockFace f) { return new Block(w, x + f.d.getStepX(), y + f.d.getStepY(), z + f.d.getStepZ()); }
    public Block getRelative(int a, int b, int c) { return new Block(w, x + a, y + b, z + c); }
    public BlockState getState() { var e = w.h.getBlockEntity(pos()); return e instanceof net.minecraft.world.level.block.entity.ChestBlockEntity c ? new Chest(this, c) : e instanceof net.minecraft.world.level.block.entity.DecoratedPotBlockEntity d ? new DecoratedPot(this, d) : e != null ? new TileState(this) : new BlockState(this); }
    public Collection<ItemStack> getDrops(ItemStack con) { List<ItemStack> l = new ArrayList<>(); for (var i : net.minecraft.world.level.block.Block.getDrops(w.h.getBlockState(pos()), w.h, pos(), w.h.getBlockEntity(pos()), null, con == null ? net.minecraft.world.item.ItemStack.EMPTY : con.h)) l.add(new ItemStack(i)); return l; }
    public Collection<ItemStack> getDrops() { return getDrops(null); }
    @Override public boolean equals(Object o) { return o instanceof Block b && b.x == x && b.y == y && b.z == z && b.w == w; }
    @Override public int hashCode() { return (x * 31 + z) * 31 + y; }
}
