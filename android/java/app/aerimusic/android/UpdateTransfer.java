package app.aerimusic.android;

import java.io.*;
import java.net.ProtocolException;
import java.util.function.IntConsumer;

// Only Updates.download accesses these private files, under its class lock.
// A partial APK is never exposed by UpdateFile.
final class UpdateTransfer {
    interface Check { void run() throws IOException; }

    static File partial(File dir, Release release) throws IOException {
        File file = new File(dir, "aeri-" + release.digest.substring(7) + ".part.apk");
        File[] old = dir.listFiles((d, name) -> name.matches("aeri-[0-9a-f]{64}\\.part\\.apk"));
        if (old != null) for (File f : old) if (!f.equals(file)) f.delete();
        if (file.length() > release.size && !file.delete()) throw new IOException();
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
        try (FileOutputStream out = new FileOutputStream(file, offset > 0)) {
            byte[] block = new byte[65536];
            long count = offset, checkAt = offset;
            int previous = -1;
            int n;
            while ((n = in.read(block)) != -1) {
                if (count + n > size) throw new ProtocolException("Oversized update");
                if (count >= checkAt) { wifi.run(); checkAt = count + 262144; }
                out.write(block, 0, n);
                count += n;
                int percent = (int)(count * 100 / size);
                if (percent != previous) { progress.accept(percent); previous = percent; }
            }
            wifi.run();
            if (count != size) throw new EOFException("Interrupted update");
            out.getFD().sync();
        }
    }
}
