package io.livetok.mod.mixin;
import io.livetok.mod.Mundos;
import net.minecraft.core.BlockPos;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.FarmlandBlock;
import net.minecraft.world.level.block.state.BlockState;
import org.spongepowered.asm.mixin.*;
import org.spongepowered.asm.mixin.injection.*;
import org.spongepowered.asm.mixin.injection.callback.*;
@Mixin(FarmlandBlock.class)
abstract class MTierra { @Inject(method = "fallOn", at = @At("HEAD"), cancellable = true) private void livetok$pisa(Level l, BlockState s, BlockPos p, Entity e, double d, CallbackInfo c) { if (Mundos.nuestro(l)) c.cancel(); } }
