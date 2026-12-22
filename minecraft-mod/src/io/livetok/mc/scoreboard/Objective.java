package io.livetok.mc.scoreboard;
import java.util.*; import io.livetok.mc.text.*; import net.minecraft.network.protocol.game.*; import net.minecraft.world.scores.criteria.ObjectiveCriteria;
public final class Objective {
    final Scoreboard s; final net.minecraft.world.scores.Objective h; final Map<String, Score> ps = new LinkedHashMap<>(); private String ult = "";
    Objective(Scoreboard s, String n, Component c) { this.s = s; h = new net.minecraft.world.scores.Objective(new net.minecraft.world.scores.Scoreboard(), n, ObjectiveCriteria.DUMMY, c.h, ObjectiveCriteria.RenderType.INTEGER, false, net.minecraft.network.chat.numbers.BlankFormat.INSTANCE); }
    public void setDisplaySlot(DisplaySlot d) {} public void numberFormat(NumberFormat f) {}
    public void displayName(Component c) { String k = c.h.toString(); if (k.equals(ult)) return; ult = k; h.setDisplayName(c.h); s.todos(new ClientboundSetObjectivePacket(h, ClientboundSetObjectivePacket.METHOD_CHANGE)); }
    public Score getScore(String k) { return ps.computeIfAbsent(k, q -> new Score(this, q)); }
    void manda(Score x) { s.todos(paquete(x)); }
    ClientboundSetScorePacket paquete(Score x) { return new ClientboundSetScorePacket(x.k, h.getName(), x.v, Optional.ofNullable(x.n == null ? null : x.n.h), Optional.empty()); }
}
