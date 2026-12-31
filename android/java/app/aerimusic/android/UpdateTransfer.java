package app.aerimusic.android;

import java.io.*;
import java.net.ProtocolException;
import java.util.function.IntConsumer;
import java.util.function.BooleanSupplier;

// Only Updates.download accesses these private files, under its class lock.
// A partial APK is never exposed by UpdateFile.
final class UpdateTransfer {
    static final class Storage extends IOException {
        private static final long serialVersionUID = 1L;
        Storage() { super("Cannot save update"); }
        Storage(IOException cause) { super(cause); }
    }

    interface Check { void run() throws IOException; }

    interface Step { void run(File file) throws Exception; }

    // The installer can only access ready. A transient package-reader failure
    // leaves the finished APK private and reusable after another digest check.
    static void stage(File dir, File ready, Release release, BooleanSupplier stopped, Check wifi,
                      Step receive, Step inspect, IntConsumer progress) throws Exception {
        File partial = partial(dir, release);
        File staged = new File(dir, "base.apk");
        if (release.cached(staged, stopped)) {
            progress.accept(100);
        } else {
            wifi.run();
            if (staged.exists() && !staged.delete()) throw new Storage();
            // receive checks the digest of both new and resumed files.
            receive.run(partial);
            wifi.run();
            if (!partial.renameTo(staged)) throw new Storage();
        }
        wifi.run();
        if (!staged.setReadOnly()) throw new Storage();
        inspect.run(staged);
        wifi.run();
        if (!staged.renameTo(ready)) throw new Storage();
    }

    static File partial(File dir, Release release) throws IOException {
        if (!dir.isDirectory() && !dir.mkdirs() && !dir.isDirectory()) throw new Storage();
        File file = new File(dir, "aeri-" + release.digest.substring(7) + ".part.apk");
        File[] old = dir.listFiles((d, name) -> name.matches("aeri-[0-9a-f]{64}\\.part\\.apk"));
        if (old != null) for (File f : old) if (!f.equals(file)) f.delete();
        if (file.length() > release.size && !file.delete()) throw new Storage();
        return file;
    }

    static long start(int status, long offset, long size, String range, long length) throws IOException {
        // Servers that ignore Range send a full body. Never append it.
        if (status == 200) offset = 0;
        else if (status == 206) {
            if (offset <= 0 || offset >= size ||
                !("bytes " + offset + "-" + (size - 1) + "/" + size).equals(range))
                throw new ProtocolException("Incorrect update range");
        } else if (status == 416) throw new ProtocolException("Range unavailable");
        else throw new IOException("Update HTTP " + status);
        if (length >= 0 && length != size - offset) throw new ProtocolException("Incorrect update length");
        return offset;
    }

    static void write(InputStream in, File file, long offset, long size,
                      Check wifi, IntConsumer progress) throws IOException {
        wifi.run();
        if (offset > 0 && file.length() != offset) throw new ProtocolException("Partial update changed");
        FileOutputStream stream;
        try { stream = new FileOutputStream(file, offset > 0); }
        catch (IOException failure) { throw new Storage(failure); }
        try (FileOutputStream out = stream) {
            byte[] block = new byte[65536];
            long count = offset, checkAt = offset;
            int previous = -1;
            int n;
            while ((n = in.read(block)) != -1) {
                if (count + n > size) throw new ProtocolException("Oversized update");
                if (count >= checkAt) { wifi.run(); checkAt = count + 262144; }
                try { out.write(block, 0, n); }
                catch (IOException failure) { throw new Storage(failure); }
                count += n;
                int percent = Math.min(99, (int)(count * 100 / size));
                if (percent != previous) { progress.accept(percent); previous = percent; }
            }
            wifi.run();
            if (count != size) throw new EOFException("Interrupted update");
            try { out.getFD().sync(); }
            catch (IOException failure) { throw new Storage(failure); }
        }
        // The transfer is complete only after EOF, sync and close succeed.
        progress.accept(100);
    }
}
