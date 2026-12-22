package io.livetok.mc;
/** Borde de mundo visible solo para un jugador. */
public final class WorldBorder { public final net.minecraft.world.level.border.WorldBorder b = new net.minecraft.world.level.border.WorldBorder();
    public void setCenter(Location l) { b.setCenter(l.getX(), l.getZ()); } public void setCenter(double x, double z) { b.setCenter(x, z); } public void setSize(double d) { b.setSize(d); } public void setSize(double d, long seg) { b.setSize(d); } public void setDamageAmount(double d) { b.setDamagePerBlock(d); } public void setWarningDistance(int d) { b.setWarningBlocks(d); } }
