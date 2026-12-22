package io.livetok.mod.mixin;
import io.livetok.mod.Capa;
import net.minecraft.world.entity.Mob;
import org.spongepowered.asm.mixin.*;
import org.spongepowered.asm.mixin.injection.*;
import org.spongepowered.asm.mixin.injection.callback.*;
@Mixin(Mob.class)
abstract class MMob { @Inject(method = "isSunBurnTick", at = @At("HEAD"), cancellable = true) private void livetok$sol(CallbackInfoReturnable<Boolean> c) { if (((Capa) this).livetok$noArde()) c.setReturnValue(false); } }
