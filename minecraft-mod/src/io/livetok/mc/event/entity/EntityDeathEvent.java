package io.livetok.mc.event.entity;
import java.util.*; import io.livetok.mc.entity.LivingEntity;
/** «Botín»: vaciar la lista de objetos evita que la criatura suelte nada. */
public final class EntityDeathEvent extends EntityEvent { public boolean sinBotin; public EntityDeathEvent(LivingEntity e) { super(e); } @Override public LivingEntity getEntity() { return (LivingEntity) e; } public List<Object> getDrops() { return new ArrayList<>() { @Override public void clear() { sinBotin = true; } }; } public void setDroppedExp(int n) {} }
