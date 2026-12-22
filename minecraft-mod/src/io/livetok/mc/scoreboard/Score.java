package io.livetok.mc.scoreboard;
import io.livetok.mc.text.Component;
public final class Score { final Objective o; final String k; int v; Component n; Score(Objective o, String k) { this.o = o; this.k = k; } public void setScore(int x) { v = x; } public void customName(Component c) { n = c; o.manda(this); } }
