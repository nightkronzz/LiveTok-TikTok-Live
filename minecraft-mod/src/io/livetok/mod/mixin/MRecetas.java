package io.livetok.mod.mixin;
import java.util.Collection;
import io.livetok.mod.LiveTok;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.item.crafting.RecipeHolder;
import org.spongepowered.asm.mixin.*;
import org.spongepowered.asm.mixin.injection.*;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;
/** Tampoco desbloquea recetas: tapaban la pantalla con avisos. */
@Mixin(ServerPlayer.class)
abstract class MRecetas { @Inject(method = "awardRecipes", at = @At("HEAD"), cancellable = true) private void livetok$sinReceta(Collection<RecipeHolder<?>> r, CallbackInfoReturnable<Integer> c) { if (LiveTok.motor != null && LiveTok.motor.prestado(((ServerPlayer) (Object) this).getUUID())) c.setReturnValue(0); } }
