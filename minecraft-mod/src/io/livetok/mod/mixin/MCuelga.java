package io.livetok.mod.mixin;
import io.livetok.mod.Mundos;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.damagesource.DamageSource;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.decoration.BlockAttachedEntity;
import org.spongepowered.asm.mixin.*;
import org.spongepowered.asm.mixin.injection.*;
import org.spongepowered.asm.mixin.injection.callback.*;
@Mixin(BlockAttachedEntity.class)
abstract class MCuelga {
    @Inject(method = "tickAtCheckInterval", at = @At("HEAD"), cancellable = true) private void livetok$cuelga(CallbackInfo c) { if (Mundos.nuestro(((Entity) (Object) this).level())) c.cancel(); }
    @Inject(method = "hurtServer", at = @At("HEAD"), cancellable = true) private void livetok$golpe(ServerLevel l, DamageSource s, float f, CallbackInfoReturnable<Boolean> c) { if (Mundos.nuestro(l)) c.setReturnValue(false); }
}
