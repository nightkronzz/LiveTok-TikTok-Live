package io.livetok.mod.mixin;
import io.livetok.mod.LiveTok;
import net.minecraft.advancements.AdvancementHolder;
import net.minecraft.server.PlayerAdvancements;
import net.minecraft.server.level.ServerPlayer;
import org.spongepowered.asm.mixin.*;
import org.spongepowered.asm.mixin.injection.*;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;
/** Lo que pasa en los mundos de LiveTok no da logros. */
@Mixin(PlayerAdvancements.class)
abstract class MLogros { @Shadow private ServerPlayer player; @Inject(method = "award", at = @At("HEAD"), cancellable = true) private void livetok$sinLogro(AdvancementHolder a, String s, CallbackInfoReturnable<Boolean> c) { if (LiveTok.motor != null && player != null && LiveTok.motor.prestado(player.getUUID())) c.setReturnValue(false); } }
