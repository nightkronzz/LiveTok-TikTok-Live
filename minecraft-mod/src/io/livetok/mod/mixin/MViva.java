package io.livetok.mod.mixin;
import io.livetok.mod.*;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.damagesource.DamageSource;
import net.minecraft.world.entity.*;
import org.spongepowered.asm.mixin.*;
import org.spongepowered.asm.mixin.injection.*;
import org.spongepowered.asm.mixin.injection.callback.*;
@Mixin(LivingEntity.class)
abstract class MViva extends Entity {
    MViva() { super(null, null); }
    @Shadow protected float lastHurt; @Unique private boolean livetok$ya;
    @Inject(method = "hurtServer", at = @At("HEAD"), cancellable = true) private void livetok$danio(ServerLevel l, DamageSource s, float f, CallbackInfoReturnable<Boolean> c) {
        if (livetok$ya || isRemoved() || isInvulnerableToBase(s)) return; LivingEntity yo = (LivingEntity) (Object) this; if (yo.isDeadOrDying()) return;
        if (getInvulnerableTime() > 10 && f <= lastHurt && !s.is(net.minecraft.tags.DamageTypeTags.BYPASSES_COOLDOWN)) return;
        float n = Ganchos.danio(yo, s, f); if (n < 0) { c.setReturnValue(false); return; } if (n == f) return;
        livetok$ya = true; try { c.setReturnValue(yo.hurtServer(l, s, n)); } finally { livetok$ya = false; }
    }
    @Inject(method = "dropAllDeathLoot", at = @At("HEAD"), cancellable = true) private void livetok$botin(ServerLevel l, DamageSource s, CallbackInfo c) { if (Ganchos.muereSinBotin((LivingEntity) (Object) this)) c.cancel(); }
    @Inject(method = "isPushable", at = @At("HEAD"), cancellable = true) private void livetok$choque(CallbackInfoReturnable<Boolean> c) { if (((Capa) this).livetok$sinChoque()) c.setReturnValue(false); }
    @Inject(method = "pushEntities", at = @At("HEAD"), cancellable = true) private void livetok$empuja(CallbackInfo c) { if (((Capa) this).livetok$sinChoque()) c.cancel(); }
}
