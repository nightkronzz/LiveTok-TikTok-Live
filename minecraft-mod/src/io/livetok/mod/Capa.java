package io.livetok.mod;
/** Datos que el mod guarda en cada entidad (los pone MEntidad). */
public interface Capa {
    Object livetok$capa(); void livetok$capa(Object o);
    boolean livetok$efimera(); void livetok$efimera(boolean b);
    boolean livetok$sinChoque(); void livetok$sinChoque(boolean b);
    boolean livetok$noArde(); void livetok$noArde(boolean b);
    double livetok$velMax(); void livetok$velMax(double d);
    /** Solo la ven los jugadores que no tienen el mod: los demás reciben el modelo de alta definición. */
    boolean livetok$vainilla(); void livetok$vainilla(boolean b);
}
