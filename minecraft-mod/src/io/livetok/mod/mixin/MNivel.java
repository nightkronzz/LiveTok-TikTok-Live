package io.livetok.mod.mixin;
import io.livetok.mod.*;
import net.minecraft.core.Holder;
import net.minecraft.core.particles.*;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.sounds.SoundEvent;
import net.minecraft.util.random.WeightedList;
import net.minecraft.world.damagesource.DamageSource;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.level.*;
import net.minecraft.world.level.gamerules.GameRules;
import org.spongepowered.asm.mixin.*;
import org.spongepowered.asm.mixin.injection.*;
import org.spongepowered.asm.mixin.injection.callback.*;
@Mixin(ServerLevel.class)
abstract class MNivel {
    @Unique private boolean livetok$ya;
    @Inject(method = "getGameRules", at = @At("HEAD"), cancellable = true) private void livetok$reglas(CallbackInfoReturnable<GameRules> c) { GameRules g = Mundos.reglas((ServerLevel) (Object) this); if (g != null) c.setReturnValue(g); }
    @Inject(method = "explode", at = @At("HEAD"), cancellable = true) private void livetok$explota(Entity e, DamageSource s, ExplosionDamageCalculator k, double x, double y, double z, float r, boolean fu, Level.ExplosionInteraction i, ParticleOptions a, ParticleOptions b, WeightedList<ExplosionParticleInfo> p, Holder<SoundEvent> so, CallbackInfo c) {
        if (livetok$ya) return; int q = Ganchos.explota((ServerLevel) (Object) this, e, x, y, z); if (q == 0) return; c.cancel(); if (q == 2) return;
        livetok$ya = true; try { ((ServerLevel) (Object) this).explode(e, s, k, x, y, z, r, false, Level.ExplosionInteraction.NONE, a, b, p, so); } finally { livetok$ya = false; }
    }
}
