package io.livetok.mc.block;
import net.minecraft.core.Direction;
public enum BlockFace { DOWN(Direction.DOWN), UP(Direction.UP), NORTH(Direction.NORTH), SOUTH(Direction.SOUTH), WEST(Direction.WEST), EAST(Direction.EAST); public final Direction d; BlockFace(Direction d) { this.d = d; } }
