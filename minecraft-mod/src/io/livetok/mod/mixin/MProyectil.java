package io.livetok.mod.mixin;
import io.livetok.mod.Ganchos;
import net.minecraft.world.entity.projectile.Projectile;
import net.minecraft.world.phys.HitResult;
import org.spongepowered.asm.mixin.*;
import org.spongepowered.asm.mixin.injection.*;
import org.spongepowered.asm.mixin.injection.callback.*;
@Mixin(Projectile.class)
abstract class MProyectil { @Inject(method = "onHit", at = @At("HEAD")) private void livetok$choca(HitResult h, CallbackInfo c) { Ganchos.choca((Projectile) (Object) this, h); } }
