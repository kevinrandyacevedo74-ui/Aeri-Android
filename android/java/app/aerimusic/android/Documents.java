package app.aerimusic.android;

import android.app.*;
import android.content.*;
import android.database.Cursor;
import android.net.Uri;
import android.os.Environment;
import android.provider.OpenableColumns;
import java.io.*;
import java.util.*;
import java.util.concurrent.*;
import org.json.*;

final class Documents {
    private static final int REQUEST = 49;
    private final Activity host;
    private final Map<String, Uri> exports = new ConcurrentHashMap<>();
    private CompletableFuture<Intent> pending;

    Documents(Activity host) { this.host = host; }

    String pick(String op, JSONArray args) throws Exception {
        String title = args.getString(0);
        String name = args.getString(1);
        boolean save = op.equals("save");
        if (op.equals("folder")) {
            // The download index, tag editor and player all require seekable filesystem paths.
            List<String> folders = new ArrayList<>();
            folders.add(new File(host.getFilesDir(), "Music/Aeri").getAbsolutePath());
            for (File volume : host.getExternalFilesDirs(Environment.DIRECTORY_MUSIC))
                if (volume != null) folders.add(new File(volume, "Aeri").getAbsolutePath());
            CompletableFuture<String> selected = new CompletableFuture<>();
            host.runOnUiThread(() -> new AlertDialog.Builder(host).setTitle(title)
                .setSingleChoiceItems(folders.toArray(new String[0]), folders.indexOf(name),
                    (d, n) -> { selected.complete(new JSONArray().put(folders.get(n)).toString()); d.dismiss(); })
                .setOnCancelListener(d -> selected.complete("")).show());
            return selected.get();
        }
        Intent picker = new Intent(save ? Intent.ACTION_CREATE_DOCUMENT : Intent.ACTION_OPEN_DOCUMENT);
        picker.addCategory(Intent.CATEGORY_OPENABLE);
        String first = args.getJSONArray(2).optString(0);
        picker.setType(first.equals("jpg") ? "image/*" : op.equals("files") ? "audio/*" : "*/*");
        if (save) picker.putExtra(Intent.EXTRA_TITLE, name);
        if (op.equals("files")) picker.putExtra(Intent.EXTRA_ALLOW_MULTIPLE, true);
        CompletableFuture<Intent> reply = new CompletableFuture<>();
        host.runOnUiThread(() -> {
            if (pending != null || host.isDestroyed()) { reply.complete(null); return; }
            pending = reply;
            try { host.startActivityForResult(Intent.createChooser(picker, title), REQUEST); }
            catch (RuntimeException e) { cancel(); }
        });
        Intent result = reply.get();
        if (result == null) return "";
        JSONArray paths = new JSONArray();
        if (save) {
            if (result.getData() == null || !"content".equals(result.getData().getScheme())) return "";
            File temp = stage(name);
            exports.put(temp.getPath(), result.getData());
            return paths.put(temp.getPath()).toString();
        }
        ClipData clip = result.getClipData();
        for (int i = 0; i < (clip == null ? 1 : clip.getItemCount()); i++) {
            Uri uri = clip == null ? result.getData() : clip.getItemAt(i).getUri();
            if (uri == null || !"content".equals(uri.getScheme())) continue;
            ContentResolver resolver = host.getContentResolver();
            try (Cursor c = resolver.query(uri, new String[]{OpenableColumns.DISPLAY_NAME}, null, null, null)) {
                if (c == null || !c.moveToFirst()) continue;
                File file = stage(c.getString(0));
                try (InputStream in = resolver.openInputStream(uri); OutputStream out = new FileOutputStream(file)) {
                    copy(in, out);
                }
                paths.put(file.getPath());
            }
        }
        return paths.toString();
    }

    private File stage(String name) throws IOException {
        File dir = new File(host.getCacheDir(), UUID.randomUUID().toString());
        String leaf = new File(name).getName();
        if (leaf.isEmpty() || leaf.equals(".") || leaf.equals("..") || !dir.mkdir()) throw new IOException();
        return new File(dir, leaf);
    }

    void publish(String path) throws IOException {
        Uri uri = exports.remove(path);
        if (uri == null) throw new IOException();
        try (InputStream in = new FileInputStream(path); OutputStream out = host.getContentResolver().openOutputStream(uri, "wt")) {
            copy(in, out);
        }
        new File(path).delete();
    }

    private static void copy(InputStream in, OutputStream out) throws IOException {
        if (in == null || out == null) throw new IOException();
        byte[] buf = new byte[65536];
        int n;
        while ((n = in.read(buf)) != -1) out.write(buf, 0, n);
    }

    void finish(int request, int result, Intent data) {
        if (request == REQUEST && pending != null) {
            pending.complete(result == Activity.RESULT_OK ? data : null);
            pending = null;
        }
    }

    void cancel() { finish(REQUEST, Activity.RESULT_CANCELED, null); }
}
