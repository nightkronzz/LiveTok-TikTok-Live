package io.livetok.mod.mixin;
import io.livetok.mod.*;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.entity.Entity;
import org.spongepowered.asm.mixin.*;
import org.spongepowered.asm.mixin.injection.*;
import org.spongepowered.asm.mixin.injection.callback.*;
@Mixin(Entity.class)
abstract class MEntidad implements Capa {
    @Unique private Object livetok$c; @Unique private boolean livetok$e, livetok$s, livetok$a, livetok$v; @Unique private double livetok$m;
    public Object livetok$capa() { return livetok$c; } public void livetok$capa(Object o) { livetok$c = o; }
    public boolean livetok$efimera() { return livetok$e; } public void livetok$efimera(boolean b) { livetok$e = b; }
    public boolean livetok$sinChoque() { return livetok$s; } public void livetok$sinChoque(boolean b) { livetok$s = b; }
    public boolean livetok$noArde() { return livetok$a; } public void livetok$noArde(boolean b) { livetok$a = b; }
    public double livetok$velMax() { return livetok$m; } public void livetok$velMax(double d) { livetok$m = d; }
    public boolean livetok$vainilla() { return livetok$v; } public void livetok$vainilla(boolean b) { livetok$v = b; }
    @Inject(method = "shouldBeSaved", at = @At("HEAD"), cancellable = true) private void livetok$guardar(CallbackInfoReturnable<Boolean> c) { if (livetok$e) c.setReturnValue(false); }
    @Inject(method = "ignoreExplosion", at = @At("HEAD"), cancellable = true) private void livetok$burbuja(net.minecraft.world.level.Explosion x, CallbackInfoReturnable<Boolean> c) { if ((Object) this instanceof ServerPlayer p && LiveTok.motor != null && LiveTok.motor.aSalvo(p.getUUID())) c.setReturnValue(true); }
    @Inject(method = "broadcastToPlayer", at = @At("HEAD"), cancellable = true) private void livetok$ver(ServerPlayer p, CallbackInfoReturnable<Boolean> c) { if (livetok$v && Red.tiene(p)) c.setReturnValue(false); }
}
