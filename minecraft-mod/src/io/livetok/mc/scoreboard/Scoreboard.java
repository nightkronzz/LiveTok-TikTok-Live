package io.livetok.mc.scoreboard;
import java.util.*; import io.livetok.mc.text.Component; import net.minecraft.network.protocol.*; import net.minecraft.network.protocol.game.*; import net.minecraft.server.level.ServerPlayer; import net.minecraft.world.scores.DisplaySlot;
/** Marcador lateral que solo ven los jugadores apuntados. */
public final class Scoreboard {
    final boolean principal; private final Set<UUID> ven = new LinkedHashSet<>(); private Objective o; Scoreboard(boolean p) { principal = p; }
    public Objective registerNewObjective(String n, Criteria c, Component t) { return o = new Objective(this, "livetok_" + n, t); }
    void todos(Packet<?> p) { for (UUID u : ven) { ServerPlayer q = io.livetok.mc.Bukkit.S.getPlayerList().getPlayer(u); if (q != null) q.connection.send(p); } }
    public void resetScores(String k) { if (o == null || o.ps.remove(k) == null) return; todos(new ClientboundResetScorePacket(k, o.h.getName())); }
    public void entra(ServerPlayer p) { if (o == null || !ven.add(p.getUUID())) return; p.connection.send(new ClientboundSetObjectivePacket(o.h, ClientboundSetObjectivePacket.METHOD_ADD)); p.connection.send(new ClientboundSetDisplayObjectivePacket(DisplaySlot.SIDEBAR, o.h)); for (Score s : o.ps.values()) p.connection.send(o.paquete(s)); }
    public void sale(ServerPlayer p) { if (!ven.remove(p.getUUID()) || o == null) return; p.connection.send(new ClientboundSetObjectivePacket(o.h, ClientboundSetObjectivePacket.METHOD_REMOVE)); var m = io.livetok.mc.Bukkit.S.getScoreboard().getDisplayObjective(DisplaySlot.SIDEBAR); if (m != null) p.connection.send(new ClientboundSetDisplayObjectivePacket(DisplaySlot.SIDEBAR, m)); }
}
