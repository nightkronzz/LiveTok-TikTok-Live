package io.livetok.mc.scoreboard;
public final class ScoreboardManager { public static final ScoreboardManager UNO = new ScoreboardManager(); private final Scoreboard principal = new Scoreboard(true); public Scoreboard getMainScoreboard() { return principal; } public Scoreboard getNewScoreboard() { return new Scoreboard(false); } }
