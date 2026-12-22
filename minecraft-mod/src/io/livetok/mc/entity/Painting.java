package io.livetok.mc.entity;
public class Painting extends Hanging { Painting(net.minecraft.world.entity.Entity h) { super(h); } public boolean setArt(io.livetok.mc.Art a, boolean forzado) { ((net.minecraft.world.entity.decoration.painting.Painting) h).setVariant(a.h); return true; } }
