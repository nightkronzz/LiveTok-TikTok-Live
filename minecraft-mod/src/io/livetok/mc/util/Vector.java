package io.livetok.mc.util;
public final class Vector implements Cloneable {
    private double x, y, z;
    public Vector() {} public Vector(double x, double y, double z) { this.x = x; this.y = y; this.z = z; }
    public double getX() { return x; } public double getY() { return y; } public double getZ() { return z; }
    public Vector setX(double v) { x = v; return this; } public Vector setY(double v) { y = v; return this; } public Vector setZ(double v) { z = v; return this; }
    public Vector add(Vector v) { x += v.x; y += v.y; z += v.z; return this; } public Vector subtract(Vector v) { x -= v.x; y -= v.y; z -= v.z; return this; }
    public Vector multiply(double k) { x *= k; y *= k; z *= k; return this; }
    public double dot(Vector v) { return x * v.x + y * v.y + z * v.z; } public double length() { return Math.sqrt(lengthSquared()); } public double lengthSquared() { return x * x + y * y + z * z; }
    public double distance(Vector v) { return Math.sqrt((x - v.x) * (x - v.x) + (y - v.y) * (y - v.y) + (z - v.z) * (z - v.z)); }
    public Vector normalize() { double l = length(); if (l > 0) { x /= l; y /= l; z /= l; } return this; }
    public io.livetok.mc.Location toLocation(io.livetok.mc.World w) { return new io.livetok.mc.Location(w, x, y, z); }
    @Override public Vector clone() { return new Vector(x, y, z); }
}
