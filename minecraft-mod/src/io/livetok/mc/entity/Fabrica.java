package io.livetok.mc.entity;
import net.minecraft.world.entity.*;
final class Fabrica { private Fabrica() {}
    static Entity crea(net.minecraft.world.entity.Entity e) {
        if (e instanceof net.minecraft.world.entity.LivingEntity) {
            if (e instanceof net.minecraft.world.entity.decoration.ArmorStand) return new ArmorStand(e);
            if (e instanceof net.minecraft.world.entity.monster.zombie.Zombie) return new Zombie(e); if (e instanceof net.minecraft.world.entity.monster.skeleton.AbstractSkeleton) return new AbstractSkeleton(e);
            if (e instanceof net.minecraft.world.entity.monster.Creeper) return new Creeper(e); if (e instanceof net.minecraft.world.entity.animal.sheep.Sheep) return new Sheep(e); if (e instanceof net.minecraft.world.entity.animal.bee.Bee) return new Bee(e);
            if (e instanceof net.minecraft.world.entity.animal.wolf.Wolf) return new Wolf(e); if (e instanceof net.minecraft.world.entity.monster.Enderman) return new Enderman(e); if (e instanceof net.minecraft.world.entity.monster.hoglin.Hoglin) return new Hoglin(e);
            if (e instanceof net.minecraft.world.entity.monster.piglin.AbstractPiglin) return new PiglinAbstract(e); if (e instanceof net.minecraft.world.entity.monster.cubemob.AbstractCubeMob) return new Slime(e);
            if (e instanceof net.minecraft.world.entity.boss.wither.WitherBoss) return new Wither(e); if (e instanceof net.minecraft.world.entity.boss.enderdragon.EnderDragon) return new EnderDragon(e);
            if (e instanceof net.minecraft.world.entity.AgeableMob) return new Animals(e); if (e instanceof net.minecraft.world.entity.Mob) return new Mob(e); return new LivingEntity(e);
        }
        if (e instanceof net.minecraft.world.entity.Display.BlockDisplay) return new BlockDisplay(e); if (e instanceof net.minecraft.world.entity.Display.TextDisplay) return new TextDisplay(e); if (e instanceof net.minecraft.world.entity.Display.ItemDisplay) return new ItemDisplay(e);
        if (e instanceof net.minecraft.world.entity.item.PrimedTnt) return new TNTPrimed(e); if (e instanceof net.minecraft.world.entity.item.FallingBlockEntity) return new FallingBlock(e); if (e instanceof net.minecraft.world.entity.item.ItemEntity) return new Item(e);
        if (e instanceof net.minecraft.world.entity.projectile.arrow.Arrow) return new Arrow(e); if (e instanceof net.minecraft.world.entity.projectile.arrow.AbstractArrow) return new AbstractArrow(e); if (e instanceof net.minecraft.world.entity.projectile.throwableitemprojectile.Snowball) return new Snowball(e);
        if (e instanceof net.minecraft.world.entity.projectile.hurtingprojectile.SmallFireball) return new SmallFireball(e); if (e instanceof net.minecraft.world.entity.projectile.hurtingprojectile.LargeFireball) return new LargeFireball(e); if (e instanceof net.minecraft.world.entity.projectile.hurtingprojectile.AbstractHurtingProjectile) return new Fireball(e);
        if (e instanceof net.minecraft.world.entity.projectile.FireworkRocketEntity) return new Firework(e); if (e instanceof net.minecraft.world.entity.projectile.Projectile) return new Projectile(e);
        if (e instanceof net.minecraft.world.entity.vehicle.minecart.AbstractMinecart) return new Minecart(e); if (e instanceof net.minecraft.world.entity.decoration.painting.Painting) return new Painting(e); if (e instanceof net.minecraft.world.entity.decoration.HangingEntity) return new Hanging(e);
        return new Entity(e);
    }
}
