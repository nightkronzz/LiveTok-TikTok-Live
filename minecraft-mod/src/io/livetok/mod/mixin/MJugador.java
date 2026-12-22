package io.livetok.mod.mixin;
import io.livetok.mod.Ganchos;
import net.minecraft.world.entity.player.Player;
import org.spongepowered.asm.mixin.*;
import org.spongepowered.asm.mixin.injection.*;
import org.spongepowered.asm.mixin.injection.callback.*;
@Mixin(Player.class)
abstract class MJugador { @Inject(method = "wantsToStopRiding", at = @At("HEAD"), cancellable = true) private void livetok$baja(CallbackInfoReturnable<Boolean> c) { if (Ganchos.noSeBaja((Player) (Object) this)) c.setReturnValue(false); } }
