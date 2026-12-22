package io.livetok.mc;
import net.minecraft.world.level.GameType;
public enum GameMode { SURVIVAL, CREATIVE, ADVENTURE, SPECTATOR; public GameType t() { return GameType.valueOf(name()); } public static GameMode de(GameType t) { return valueOf(t.name()); } }
