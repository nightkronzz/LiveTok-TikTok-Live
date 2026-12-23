package io.livetok.mod;
import io.livetok.mc.*;
import io.livetok.mc.block.Block;
import io.livetok.mc.entity.*;
import io.livetok.mc.event.Event;
import io.livetok.mc.event.block.*;
import io.livetok.mc.event.entity.*;
import io.livetok.mc.event.player.*;
import io.livetok.mc.inventory.EquipmentSlot;
import net.fabricmc.fabric.api.block.v1.FluidFlowEvents;
import net.fabricmc.fabric.api.entity.event.v1.*;
import net.fabricmc.fabric.api.event.lifecycle.v1.ServerEntityEvents;
import net.fabricmc.fabric.api.event.player.*;
import net.fabricmc.fabric.api.networking.v1.ServerPlayConnectionEvents;
import net.minecraft.core.BlockPos;
import net.minecraft.server.level.*;
import net.minecraft.world.*;
import net.minecraft.world.damagesource.DamageSource;
import net.minecraft.world.entity.projectile.Projectile;
import net.minecraft.world.level.Level;
import net.minecraft.world.phys.*;
/** Une los sucesos del juego con los modos. */
public final class Ganchos {
    private Ganchos() {}
    /** Quien muere en un modo con «conservar tus cosas» las recupera al reaparecer. */
    private static final java.util.Set<java.util.UUID> GUARDA = new java.util.HashSet<>();
    static boolean listo() { return LiveTok.motor != null; }
    static Block bloque(Level l, BlockPos p) { return new Block(Bukkit.mundo((ServerLevel) l), p.getX(), p.getY(), p.getZ()); }
    static void registra() {
        PlayerBlockBreakEvents.BEFORE.register((l, p, q, s, e) -> { if (!listo() || !(p instanceof ServerPlayer j)) return true; return !Event.lanza(new BlockBreakEvent(bloque(l, q), Bukkit.jugador(j))).isCancelled(); });
        AttackBlockCallback.EVENT.register((p, l, m, q, d) -> { if (listo() && p instanceof ServerPlayer j && !p.isSpectator() && Event.lanza(new PlayerInteractEvent(Bukkit.jugador(j), Action.LEFT_CLICK_BLOCK, bloque(l, q), EquipmentSlot.de(m))).isCancelled()) return InteractionResult.FAIL; return InteractionResult.PASS; });
        UseBlockCallback.EVENT.register((p, l, m, h) -> { if (!listo() || !(p instanceof ServerPlayer j) || p.isSpectator()) return InteractionResult.PASS; if (LiveTok.motor.usaControl(Bukkit.jugador(j), j.getItemInHand(m))) return InteractionResult.SUCCESS; if (LiveTok.motor.usaBloque(Bukkit.jugador(j), bloque(l, h.getBlockPos()))) return InteractionResult.SUCCESS; return Event.lanza(new PlayerInteractEvent(Bukkit.jugador(j), Action.RIGHT_CLICK_BLOCK, bloque(l, h.getBlockPos()), EquipmentSlot.de(m))).isCancelled() ? InteractionResult.FAIL : InteractionResult.PASS; });
        UseItemCallback.EVENT.register((p, l, m) -> { if (listo() && p instanceof ServerPlayer j && !p.isSpectator() && LiveTok.motor.usaControl(Bukkit.jugador(j), j.getItemInHand(m))) return InteractionResult.SUCCESS; if (listo() && p instanceof ServerPlayer j && !p.isSpectator() && Event.lanza(new PlayerInteractEvent(Bukkit.jugador(j), Action.RIGHT_CLICK_AIR, null, EquipmentSlot.de(m))).isCancelled()) return InteractionResult.FAIL; return InteractionResult.PASS; });
        UseEntityCallback.EVENT.register((p, l, m, e, h) -> { if (listo() && p instanceof ServerPlayer j && !p.isSpectator() && Event.lanza(new PlayerInteractEntityEvent(Bukkit.jugador(j), Entity.de(e), EquipmentSlot.de(m))).isCancelled()) return InteractionResult.SUCCESS; return InteractionResult.PASS; });
        AttackEntityCallback.EVENT.register((p, l, m, e, h) -> listo() && p instanceof ServerPlayer j && Mundos.nuestro(l) && e instanceof net.minecraft.world.entity.decoration.BlockAttachedEntity && LiveTok.motor.golpeaCuadro(Bukkit.jugador(j), Entity.de(e)) ? InteractionResult.SUCCESS : InteractionResult.PASS);
        FluidFlowEvents.ALLOW.register((f, l, q) -> !(l instanceof ServerLevel s) || !Mundos.nuestro(s) || Mundos.sueltan);
        ServerEntityEvents.ALLOW_LOAD.register((e, l, r, d) -> !Mundos.nuestro(l) || !(e instanceof net.minecraft.world.entity.Mob) || World.creando == e || World.creando != null && World.creando.hasIndirectPassenger(e) || r == net.minecraft.world.entity.EntitySpawnReason.COMMAND);
        ServerLivingEntityEvents.AFTER_DEATH.register((e, s) -> { if (listo() && e instanceof ServerPlayer p) LiveTok.motor.muereJugador(Bukkit.jugador(p)); });
        ServerPlayerEvents.COPY_FROM.register((a, n, v) -> { if (GUARDA.remove(n.getUUID()) && !v) { n.getInventory().replaceWith(a.getInventory()); n.experienceLevel = a.experienceLevel; n.experienceProgress = a.experienceProgress; n.totalExperience = a.totalExperience; } });
        ServerPlayerEvents.AFTER_RESPAWN.register((a, n, v) -> { if (listo()) LiveTok.motor.renaceJugador(Bukkit.jugador(n)); });
        ServerPlayerEvents.ALLOW_DEATH.register((p, s, f) -> !listo() || !LiveTok.motor.salvaDeMorir(Bukkit.jugador(p)));
        ServerPlayConnectionEvents.JOIN.register((h, o, s) -> { if (listo()) LiveTok.motor.llegaJugador(Bukkit.jugador(h.player)); });
        ServerPlayConnectionEvents.DISCONNECT.register((h, s) -> { if (listo()) LiveTok.motor.saleJugador(Bukkit.jugador(h.player)); Red.olvida(h.player.getUUID()); });
    }
    /** Daño a punto de aplicarse: devuelve el nuevo valor o un número negativo si se anula. */
    public static float danio(net.minecraft.world.entity.LivingEntity e, DamageSource s, float f) {
        if (!listo()) return f; Entity w = Entity.de(e); var d = s.getDirectEntity();
        EntityDamageEvent ev = d != null ? new EntityDamageByEntityEvent(w, Entity.de(d), s, f) : new EntityDamageEvent(w, s, f);
        Event.lanza(ev); return ev.isCancelled() ? -1 : (float) ev.getDamage();
    }
    public static boolean muereSinBotin(net.minecraft.world.entity.LivingEntity e) { if (!listo()) return false; if (e instanceof ServerPlayer p) { boolean g = LiveTok.motor.guardaCosas(Bukkit.jugador(p)); if (g) GUARDA.add(p.getUUID()); return g; } EntityDeathEvent ev = Event.lanza(new EntityDeathEvent((LivingEntity) Entity.de(e))); return ev.sinBotin; }
    /** 0 = explota normal, 1 = no rompe bloques, 2 = no explota. */
    public static int explota(ServerLevel l, net.minecraft.world.entity.Entity e, double x, double y, double z) {
        if (!listo()) return 0; EntityExplodeEvent ev = Event.lanza(new EntityExplodeEvent(Entity.de(e), new Location(Bukkit.mundo(l), x, y, z))); return ev.isCancelled() ? 2 : ev.sinBloques ? 1 : 0;
    }
    public static boolean aterriza(net.minecraft.world.entity.item.FallingBlockEntity e, BlockPos p) { return !listo() || !Event.lanza(new EntityChangeBlockEvent(Entity.de(e), bloque(e.level(), p))).isCancelled(); }
    public static void choca(Projectile p, HitResult h) { if (!listo() || !(p.level() instanceof ServerLevel l)) return; Event.lanza(new ProjectileHitEvent((io.livetok.mc.entity.Projectile) Entity.de(p), h instanceof EntityHitResult e ? Entity.de(e.getEntity()) : null, h instanceof BlockHitResult b && h.getType() != HitResult.Type.MISS ? bloque(l, b.getBlockPos()) : null)); }
    public static boolean pone(ServerPlayer p, BlockPos q) { return !listo() || !Event.lanza(new BlockPlaceEvent(bloque(p.level(), q), Bukkit.jugador(p))).isCancelled(); }
    public static boolean sinTirar(net.minecraft.world.entity.player.Player p) { return listo() && Mundos.nuestro(p.level()) && !Mundos.sueltan; }
    public static boolean noSeBaja(net.minecraft.world.entity.player.Player p) { return listo() && p instanceof ServerPlayer j && j.getVehicle() != null && LiveTok.motor.noSeBaja(Bukkit.jugador(j), Entity.de(j.getVehicle())); }
}
