package io.livetok.mc.entity;
import java.util.*; import java.util.concurrent.CompletableFuture; import io.livetok.mc.*; import io.livetok.mc.inventory.PlayerInventory; import io.livetok.mc.scoreboard.Scoreboard; import io.livetok.mc.text.*; import net.minecraft.network.protocol.game.*; import net.minecraft.server.level.*;
public final class Player extends HumanEntity { private Scoreboard sb; private long hora = -1; private int horaT; private WorldBorder borde;
    public Player(ServerPlayer p) { super(p); } public ServerPlayer jug() { return (ServerPlayer) h; }
    public String getName() { return jug().getGameProfile().name(); } public boolean isOnline() { return !jug().hasDisconnected() && Bukkit.S.getPlayerList().getPlayer(h.getUUID()) == h; } public boolean isOp() { return Bukkit.S.getPlayerList().isOp(jug().nameAndId()); } /** Quien está en la pantalla de «Has muerto» reaparece sin tener que pulsar nada. */
    public void renace() { if (jug().isDeadOrDying() && jug().connection != null) jug().connection.handleClientCommand(new net.minecraft.network.protocol.game.ServerboundClientCommandPacket(net.minecraft.network.protocol.game.ServerboundClientCommandPacket.Action.PERFORM_RESPAWN)); }
    public boolean isDead() { return h.isRemoved() && !jug().hasDisconnected() || v().isDeadOrDying(); }
    public PlayerInventory getInventory() { return new PlayerInventory(jug()); } public void updateInventory() { jug().inventoryMenu.sendAllDataToRemote(); }
    public GameMode getGameMode() { return GameMode.de(jug().gameMode()); } public void setGameMode(GameMode g) { if (jug().gameMode() != g.t()) jug().setGameMode(g.t()); }
    public boolean isFlying() { return jug().getAbilities().flying; } public void setFlying(boolean b) { if (jug().getAbilities().flying != b) { jug().getAbilities().flying = b; jug().onUpdateAbilities(); } } public boolean getAllowFlight() { return jug().getAbilities().mayfly; } public void setAllowFlight(boolean b) { if (jug().getAbilities().mayfly != b) { jug().getAbilities().mayfly = b; if (!b) jug().getAbilities().flying = false; jug().onUpdateAbilities(); } } public void setWalkSpeed(float f) { jug().getAbilities().setWalkingSpeed(f / 2); jug().onUpdateAbilities(); }
    public boolean isSneaking() { return jug().isShiftKeyDown(); } public boolean isSprinting() { return jug().isSprinting(); }
    public int getLevel() { return jug().experienceLevel; } public void setLevel(int n) { jug().setExperienceLevels(n); } public float getExp() { return jug().experienceProgress; } public void setExp(float f) { jug().experienceProgress = f; jug().setExperiencePoints((int) (f * jug().getXpNeededForNextLevel())); }
    public int getFoodLevel() { return jug().getFoodData().getFoodLevel(); } public void setFoodLevel(int n) { jug().getFoodData().setFoodLevel(n); } public void setSaturation(float f) { jug().getFoodData().setSaturation(f); }
    @Override public void setVelocity(io.livetok.mc.util.Vector v) { h.setDeltaMovement(v.getX(), v.getY(), v.getZ()); jug().connection.send(new ClientboundSetEntityMotionPacket(h)); }
    @Override public boolean teleport(Location l) { if (jug().hasDisconnected() && h.isRemoved()) return false; if (jug().getCamera() != h) jug().setCamera(jug()); boolean otro = h.level() != l.getWorld().h; h.stopRiding(); if (!otro) l.getWorld().h.getChunk(l.getBlockX() >> 4, l.getBlockZ() >> 4); boolean r = jug().teleportTo(l.getWorld().h, l.getX(), l.getY(), l.getZ(), Set.of(), l.getYaw(), l.getPitch(), true); if (otro) { rehaz(); } return r; }
    public CompletableFuture<Boolean> teleportAsync(Location l) { return CompletableFuture.completedFuture(teleport(l)); }
    public void sendMessage(String s) { jug().sendSystemMessage(ChatColor.texto(s)); } public void sendMessage(Component c) { jug().sendSystemMessage(c.h); } public void sendActionBar(Component c) { jug().connection.send(new ClientboundSetActionBarTextPacket(c.h)); }
    public void showTitle(Title t) { var c = jug().connection; c.send(new ClientboundSetTitlesAnimationPacket(t.t.i, t.t.s, t.t.o)); c.send(new ClientboundSetSubtitleTextPacket(t.b.h)); c.send(new ClientboundSetTitleTextPacket(t.a.h)); } public void clearTitle() { jug().connection.send(new ClientboundClearTitlesPacket(true)); }
    public void showBossBar(BossBar b) { b.h.addPlayer(jug()); } public void hideBossBar(BossBar b) { b.h.removePlayer(jug()); }
    public Scoreboard getScoreboard() { return sb == null ? io.livetok.mc.scoreboard.ScoreboardManager.UNO.getMainScoreboard() : sb; } public void setScoreboard(Scoreboard s) { if (sb != null && sb != s) sb.sale(jug()); sb = s; s.entra(jug()); }
    public void playSound(Location l, String k, SoundCategory c, float v, float t) { getWorld().suena(jug(), l, k, v, t); }
    public void playHurtAnimation(float yaw) { jug().connection.send(new ClientboundHurtAnimationPacket(h.getId(), yaw)); }
    /** Hora del cielo solo para este jugador. */
    public void setCooldown(io.livetok.mc.Material m, int t) { jug().getCooldowns().addCooldown(new io.livetok.mc.inventory.ItemStack(m, 1).h, t); }
    public void setPlayerTime(long t, boolean rel) { hora = t; mandaHora(); } public void resetPlayerTime() { if (hora < 0) return; hora = -1; jug().connection.send(Bukkit.S.clockManager().createFullSyncPacket()); }
    public void setPlayerWeather(WeatherType w) { var c = jug().connection; boolean ll = w == WeatherType.DOWNFALL; c.send(new ClientboundGameEventPacket(ll ? ClientboundGameEventPacket.START_RAINING : ClientboundGameEventPacket.STOP_RAINING, 0)); c.send(new ClientboundGameEventPacket(ClientboundGameEventPacket.RAIN_LEVEL_CHANGE, ll ? 1 : 0)); } public void resetPlayerWeather() { setPlayerWeather(getWorld().h.isRaining() ? WeatherType.DOWNFALL : WeatherType.CLEAR); }
    public void setWorldBorder(WorldBorder b) { borde = b; jug().connection.send(new ClientboundInitializeBorderPacket(b == null ? getWorld().h.getWorldBorder() : b.b)); }
    private void mandaHora() { var c = getWorld().h.dimensionType().defaultClock(); if (c.isEmpty()) return; jug().connection.send(new ClientboundSetTimePacket(getWorld().h.getGameTime(), Map.of(c.get(), new net.minecraft.world.clock.ClockNetworkState(hora, 0, 0)))); }
    /** Al cambiar de mundo el juego borra la hora y el borde propios. */
    private void rehaz() { if (borde != null) setWorldBorder(borde); if (hora >= 0) mandaHora(); }
    /** El servidor manda la hora real de vez en cuando: se repite la propia. */
    public void late() { if (hora >= 0 && ++horaT % 20 == 0) mandaHora(); }
}
