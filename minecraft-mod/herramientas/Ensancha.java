import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.util.zip.*;
import org.objectweb.asm.*;

/** Aplica la lista de accesos del mod al juego para poder compilar contra él: Ensancha <lista> <juego.jar> <salida.jar>. */
public class Ensancha {
    public static void main(String[] a) throws Exception {
        Map<String, Set<String>> cl = new HashMap<>(), me = new HashMap<>(), ca = new HashMap<>(); Set<String> mut = new HashSet<>(), ext = new HashSet<>(), usados = new HashSet<>(), pedidos = new TreeSet<>();
        for (String s : Files.readAllLines(Path.of(a[0]))) {
            s = s.replaceAll("#.*", "").trim(); if (s.isEmpty() || s.startsWith("accessWidener")) continue; String[] k = s.split("\\s+"); String v = k[0].replace("transitive-", ""), n = k[2];
            cl.computeIfAbsent(n, q -> new HashSet<>()); String id = n + " " + (k.length > 3 ? k[3] + " " + k[4] : ""); pedidos.add(id.trim());
            switch (k[1]) {
                case "class" -> { if (v.equals("extendable")) ext.add(n); }
                case "method" -> { me.computeIfAbsent(n, q -> new HashSet<>()).add(k[3] + k[4]); if (v.equals("extendable")) ext.add(n + k[3] + k[4]); }
                case "field" -> { ca.computeIfAbsent(n, q -> new HashSet<>()).add(k[3]); if (v.equals("mutable")) mut.add(n + k[3]); }
                default -> throw new IllegalArgumentException(s);
            }
        }
        try (ZipFile z = new ZipFile(a[1]); ZipOutputStream o = new ZipOutputStream(new BufferedOutputStream(new FileOutputStream(a[2])))) {
            o.setLevel(1); var en = z.entries();
            while (en.hasMoreElements()) {
                ZipEntry e = en.nextElement(); String n = e.getName(); if (!n.endsWith(".class")) continue; byte[] b = z.getInputStream(e).readAllBytes(); String c = n.substring(0, n.length() - 6);
                boolean toca = cl.containsKey(c); if (!toca) for (String q : cl.keySet()) if (q.contains("$")) { toca = true; break; }
                if (toca) {
                    ClassReader r = new ClassReader(b); ClassWriter w = new ClassWriter(0);
                    r.accept(new ClassVisitor(Opcodes.ASM9, w) {
                        int abre(int x) { return x & ~(Opcodes.ACC_PRIVATE | Opcodes.ACC_PROTECTED) | Opcodes.ACC_PUBLIC; }
                        @Override public void visit(int v, int ac, String nn, String sg, String su, String[] it) { if (cl.containsKey(nn)) { usados.add(nn); ac = abre(ac); if (ext.contains(nn)) ac &= ~Opcodes.ACC_FINAL; } super.visit(v, ac, nn, sg, su, it); }
                        @Override public void visitInnerClass(String nn, String ou, String in, int ac) { if (cl.containsKey(nn)) { ac = abre(ac); if (ext.contains(nn)) ac &= ~Opcodes.ACC_FINAL; } super.visitInnerClass(nn, ou, in, ac); }
                        @Override public MethodVisitor visitMethod(int ac, String nn, String de, String sg, String[] ex) { if (me.getOrDefault(c, Set.of()).contains(nn + de)) { usados.add(c + " " + nn + " " + de); ac = abre(ac); if (ext.contains(c + nn + de)) ac &= ~Opcodes.ACC_FINAL; } return super.visitMethod(ac, nn, de, sg, ex); }
                        @Override public FieldVisitor visitField(int ac, String nn, String de, String sg, Object va) { if (ca.getOrDefault(c, Set.of()).contains(nn)) { usados.add(c + " " + nn + " " + de); ac = abre(ac); if (mut.contains(c + nn)) ac &= ~Opcodes.ACC_FINAL; } return super.visitField(ac, nn, de, sg, va); }
                    }, 0); b = w.toByteArray();
                }
                o.putNextEntry(new ZipEntry(n)); o.write(b); o.closeEntry();
            }
        }
        boolean mal = false; for (String p : pedidos) if (!usados.contains(p)) { System.err.println("No existe en el juego: " + p); mal = true; } if (mal) System.exit(1);
    }
}
