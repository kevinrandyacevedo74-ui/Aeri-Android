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
            CompletableFuture<String> choice = new CompletableFuture<>();
            host.runOnUiThread(() -> chooseDirectory(title, name, choice));
            return choice.get();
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

    private CompletableFuture<String> choosing;

    private List<File> roots() {
        List<File> paths = new ArrayList<>();
        paths.add(new File(host.getFilesDir(), "Music"));
        for (File volume : host.getExternalFilesDirs(Environment.DIRECTORY_MUSIC)) {
            if (volume != null && Environment.MEDIA_MOUNTED.equals(Environment.getExternalStorageState(volume)))
                paths.add(volume);
        }
        return paths;
    }

    private void chooseDirectory(String title, String current, CompletableFuture<String> choice) {
        if (choosing != null || host.isDestroyed()) { choice.complete(""); return; }
        choosing = choice;
        List<File> paths = roots();
        List<String> labels = new ArrayList<>();
        int selected = 0;
        String folder = "Aeri";
        for (int i = 0; i < paths.size(); ++i) {
            File root = paths.get(i);
            String prefix = root.getPath() + "/";
            if (current.startsWith(prefix)) { selected = i; folder = current.substring(prefix.length()); }
            String label = host.getString(R.string.internal);
            if (i > 0) {
                android.os.storage.StorageVolume v = host.getSystemService(android.os.storage.StorageManager.class).getStorageVolume(root);
                label = v == null ? root.getPath() : v.getDescription(host);
            }
            File space = i == 0 ? host.getFilesDir() : root;
            labels.add(label + " · " + android.text.format.Formatter.formatShortFileSize(host, space.getUsableSpace()));
        }
        android.widget.LinearLayout body = new android.widget.LinearLayout(host);
        body.setOrientation(android.widget.LinearLayout.VERTICAL);
        int pad = (int)(20 * host.getResources().getDisplayMetrics().density);
        body.setPadding(pad, 0, pad, 0);
        android.widget.Spinner units = new android.widget.Spinner(host);
        units.setAdapter(new android.widget.ArrayAdapter<>(host, android.R.layout.simple_spinner_dropdown_item, labels));
        units.setSelection(selected);
        body.addView(units);
        android.widget.EditText name = new android.widget.EditText(host);
        name.setSingleLine(true);
        name.setHint(R.string.folder);
        name.setText(folder);
        body.addView(name);
        android.widget.TextView hint = new android.widget.TextView(host);
        hint.setText(R.string.folder_help);
        body.addView(hint);
        android.widget.ScrollView scroll = new android.widget.ScrollView(host);
        scroll.addView(body);
        AlertDialog d = new AlertDialog.Builder(host).setTitle(title).setView(scroll)
            .setPositiveButton(android.R.string.ok, null).setNegativeButton(android.R.string.cancel, null)
            .setOnDismissListener(x -> { choice.complete(""); choosing = null; }).show();
        d.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v -> {
            try {
                File dir = Folder.resolve(paths.get(units.getSelectedItemPosition()), name.getText().toString());
                if (!dir.isDirectory() && !dir.mkdirs()) throw new IOException();
                File probe = File.createTempFile("aeri", ".tmp", dir);
                if (!probe.delete()) throw new IOException();
                choice.complete(new JSONArray().put(dir.getAbsolutePath()).toString());
                d.dismiss();
            } catch (IOException | SecurityException e) { name.setError(host.getString(R.string.folder_error)); }
        });
    }

    void browse(String path) {
        File dir = new File(path);
        if (!dir.isDirectory()) return;
        try {
            boolean safe = false;
            for (File root : roots()) if (dir.getCanonicalPath().startsWith(root.getCanonicalPath()+"/")) safe = true;
            if (!safe) return;
        } catch (IOException e) { return; }
        File[] list = dir.listFiles();
        if (list == null) return;
        Arrays.sort(list);
        String[] titles = new String[list.length];
        for (int i = 0; i < list.length; ++i) titles[i] = list[i].getName() + (list[i].isDirectory() ? "/" : "");
        AlertDialog.Builder view = new AlertDialog.Builder(host).setTitle(dir.getName())
            .setNegativeButton(android.R.string.cancel, null);
        if (titles.length == 0) view.setMessage(R.string.folder_empty);
        else view.setItems(titles, (dialog, i) -> {
            if (list[i].isDirectory()) browse(list[i].getAbsolutePath());
        });
        view.show();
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

    void cancel() { if (choosing != null) choosing.complete(""); finish(REQUEST, Activity.RESULT_CANCELED, null); }
}
