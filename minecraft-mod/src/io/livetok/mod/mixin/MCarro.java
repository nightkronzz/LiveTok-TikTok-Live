package io.livetok.mod.mixin;
import io.livetok.mod.Capa;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.entity.vehicle.minecart.AbstractMinecart;
import org.spongepowered.asm.mixin.*;
import org.spongepowered.asm.mixin.injection.*;
import org.spongepowered.asm.mixin.injection.callback.*;
@Mixin(AbstractMinecart.class)
abstract class MCarro { @Inject(method = "getMaxSpeed", at = @At("HEAD"), cancellable = true) private void livetok$vel(ServerLevel l, CallbackInfoReturnable<Double> c) { double v = ((Capa) this).livetok$velMax(); if (v > 0) c.setReturnValue(v); } }
