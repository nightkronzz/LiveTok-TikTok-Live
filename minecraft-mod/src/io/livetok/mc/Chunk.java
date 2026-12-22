package io.livetok.mc;
import net.minecraft.server.level.TicketType;
import net.minecraft.world.level.ChunkPos;
public final class Chunk {
    public static final TicketType PASE = new TicketType(TicketType.NO_TIMEOUT, TicketType.FLAG_LOADING | TicketType.FLAG_SIMULATION | TicketType.FLAG_KEEP_DIMENSION_ACTIVE);
    final World w; final int x, z;
    Chunk(World w, int x, int z) { this.w = w; this.x = x; this.z = z; }
    public int getX() { return x; } public int getZ() { return z; }
    public boolean load() { w.h.getChunk(x, z); return true; }
    public void fija() { w.h.getChunkSource().addTicketWithRadius(PASE, new ChunkPos(x, z), 2); w.h.getChunkSource().removeTicketWithRadius(PASE, new ChunkPos(x, z), 0); }
    public void suelta() { w.h.getChunkSource().removeTicketWithRadius(PASE, new ChunkPos(x, z), 2); w.h.getChunkSource().removeTicketWithRadius(PASE, new ChunkPos(x, z), 0); }
    @Override public boolean equals(Object o) { return o instanceof Chunk c && c.w == w && c.x == x && c.z == z; }
    @Override public int hashCode() { return x * 31 + z; }
}
