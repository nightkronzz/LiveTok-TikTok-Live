package io.livetok.mc;
import io.livetok.mc.block.Block;
import io.livetok.mc.util.Vector;
public final class Location implements Cloneable {
    private World w; private double x, y, z; private float yaw, pitch;
    public Location(World w, double x, double y, double z) { this(w, x, y, z, 0, 0); }
    public Location(World w, double x, double y, double z, float a, float b) { this.w = w; this.x = x; this.y = y; this.z = z; yaw = a; pitch = b; }
    public World getWorld() { return w; } public double getX() { return x; } public double getY() { return y; } public double getZ() { return z; } public float getYaw() { return yaw; } public float getPitch() { return pitch; }
    public void setX(double v) { x = v; } public void setY(double v) { y = v; } public void setZ(double v) { z = v; } public void setYaw(float v) { yaw = v; } public void setPitch(float v) { pitch = v; }
    public int getBlockX() { return (int) Math.floor(x); } public int getBlockY() { return (int) Math.floor(y); } public int getBlockZ() { return (int) Math.floor(z); }
    public Block getBlock() { return w.getBlockAt(this); }
    public Location add(double a, double b, double c) { x += a; y += b; z += c; return this; }
    public Location add(Vector v) { return add(v.getX(), v.getY(), v.getZ()); }
    public Location add(Location l) { return add(l.x, l.y, l.z); }
    public Location subtract(double a, double b, double c) { return add(-a, -b, -c); }
    public Location subtract(Vector v) { return add(-v.getX(), -v.getY(), -v.getZ()); }
    public double distance(Location l) { return Math.sqrt(distanceSquared(l)); }
    public double distanceSquared(Location l) { if (l.w != w) return 1e12; double a = x - l.x, b = y - l.y, c = z - l.z; return a * a + b * b + c * c; }
    public Vector toVector() { return new Vector(x, y, z); }
    public Vector getDirection() { double p = Math.toRadians(pitch), q = Math.toRadians(yaw), c = Math.cos(p); return new Vector(-c * Math.sin(q), -Math.sin(p), c * Math.cos(q)); }
    public Location setDirection(Vector v) { double a = v.getX(), c = v.getZ(); if (a == 0 && c == 0) { pitch = v.getY() > 0 ? -90 : 90; return this; } yaw = (float) Math.toDegrees((Math.atan2(-a, c) + Math.PI * 2) % (Math.PI * 2)); pitch = (float) Math.toDegrees(Math.atan(-v.getY() / Math.hypot(a, c))); return this; }
    @Override public Location clone() { return new Location(w, x, y, z, yaw, pitch); }
    @Override public boolean equals(Object o) { return o instanceof Location l && l.w == w && l.x == x && l.y == y && l.z == z && l.yaw == yaw && l.pitch == pitch; }
    @Override public int hashCode() { return Double.hashCode(x * 31 + y * 7 + z); }
}
