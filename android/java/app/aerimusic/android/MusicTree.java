package app.aerimusic.android;

import android.app.*;
import android.content.*;
import android.database.Cursor;
import android.net.Uri;
import android.os.ParcelFileDescriptor;
import android.provider.DocumentsContract;
import android.provider.DocumentsContract.Document;
import android.widget.Toast;
import java.io.*;
import java.util.concurrent.CompletableFuture;

// SAF grants are scoped to folders selected by the listener. Keep older
// grants so changing the destination doesn't break previously saved songs.
final class MusicTree {
    private static final int REQUEST = 54;
    private static final int ACCESS = Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_WRITE_URI_PERMISSION;
    private final AeriActivity host;
    private final SharedPreferences prefs;
    private final ContentResolver resolver;
    private CompletableFuture<Intent> picker;
    private CompletableFuture<String> consent;

    MusicTree(AeriActivity host) {
        this.host = host;
        prefs = host.getSharedPreferences("music-tree", 0);
        resolver = host.getContentResolver();
    }

    private Uri current() {
        String saved = prefs.getString("tree", "");
        return saved.isEmpty() ? null : Uri.parse(saved);
    }

    String label() { return prefs.getString("label", ""); }

    private Uri root(Uri tree) {
        return DocumentsContract.buildDocumentUriUsingTree(tree, DocumentsContract.getTreeDocumentId(tree));
    }

    private boolean writable(Uri tree) {
        if (tree == null || !"content".equals(tree.getScheme()) || !DocumentsContract.isTreeUri(tree)) return false;
        try (Cursor c = resolver.query(root(tree), new String[]{Document.COLUMN_FLAGS}, null, null, null)) {
            return c != null && c.moveToFirst() && (c.getInt(0) & Document.FLAG_DIR_SUPPORTS_CREATE) != 0;
        } catch (RuntimeException e) { return false; }
    }

    // Only called on blocking workers. Never hold this monitor in an Activity callback.
    synchronized boolean choose(boolean force) throws Exception {
        Uri old = current();
        if (!force && writable(old)) return true;
        CompletableFuture<Intent> reply = new CompletableFuture<>();
        host.runOnUiThread(() -> {
            if (host.isDestroyed() || host.isFinishing()) { reply.complete(null); return; }
            picker = reply;
            Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE)
                .addFlags(ACCESS | Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION | Intent.FLAG_GRANT_PREFIX_URI_PERMISSION);
            if (old != null) intent.putExtra(DocumentsContract.EXTRA_INITIAL_URI, root(old));
            try { host.startActivityForResult(intent, REQUEST); }
            catch (RuntimeException e) { finish(REQUEST, Activity.RESULT_CANCELED, null); error(); }
        });
        Intent data = reply.get();
        if (data == null) return false;
        Uri tree = data.getData();
        try {
            if ((data.getFlags() & ACCESS) != ACCESS || !writable(tree)) throw new IOException();
            resolver.takePersistableUriPermission(tree, ACCESS);
            String name = DocumentsContract.getTreeDocumentId(tree);
            if (!prefs.edit().putString("tree", tree.toString()).putString("label", name).commit()) throw new IOException();
            return true;
        } catch (RuntimeException | IOException e) { error(); return false; }
    }

    private void error() {
        host.runOnUiThread(() -> Toast.makeText(host, R.string.folder_error, Toast.LENGTH_LONG).show());
    }

    synchronized String permit(String title, Connections connections) throws Exception {
        if (!choose(false)) return "";
        CompletableFuture<String> reply = new CompletableFuture<>();
        host.runOnUiThread(() -> {
            if (host.isDestroyed() || host.isFinishing()) { reply.complete(""); return; }
            long route = connections.snapshot();
            if ((route & Route.VALID) == 0) {
                Toast.makeText(host, R.string.offline, Toast.LENGTH_SHORT).show();
                reply.complete("");
            } else if (!Route.requiresConsent((int) route)) {
                reply.complete("0");
            } else {
                consent = reply;
                new AlertDialog.Builder(host).setTitle(R.string.mobile_download)
                    .setMessage(host.getString(R.string.download_question, title))
                    .setPositiveButton(R.string.download, (d, i) -> reply.complete((route >> 4) == (connections.snapshot() >> 4) ? Long.toString(route >> 4) : ""))
                    .setNegativeButton(android.R.string.cancel, null)
                    .setOnDismissListener(d -> { reply.complete(""); if (consent == reply) consent = null; }).show();
            }
        });
        return reply.get();
    }

    void finish(int request, int result, Intent data) {
        if (request == REQUEST && picker != null) {
            picker.complete(result == Activity.RESULT_OK ? data : null);
            picker = null;
        }
    }

    void cancel() {
        finish(REQUEST, Activity.RESULT_CANCELED, null);
        if (consent != null) consent.complete("");
    }

    String store(File part) throws IOException {
        Uri tree = current();
        if (tree == null || !part.getName().endsWith(".part")) throw new IOException();
        String name = part.getName().substring(0, part.getName().length() - 5);
        Uri created = DocumentsContract.createDocument(resolver, root(tree), Folder.mime(name), name);
        if (created == null) throw new IOException();
        try {
            try (InputStream in = new FileInputStream(part); OutputStream out = resolver.openOutputStream(created, "w")) {
                Documents.copy(in, out);
            }
            return created.toString();
        } catch (IOException | RuntimeException e) {
            try { DocumentsContract.deleteDocument(resolver, created); } catch (Exception ignored) {}
            throw e;
        }
    }

    String open(String uri) throws IOException {
        try (ParcelFileDescriptor fd = resolver.openFileDescriptor(Uri.parse(uri), "r")) {
            if (fd == null) throw new IOException();
            return Integer.toString(fd.detachFd());
        }
    }

    boolean exists(String uri) {
        try (Cursor c = resolver.query(Uri.parse(uri), new String[]{Document.COLUMN_DOCUMENT_ID}, null, null, null)) {
            return c != null && c.moveToFirst();
        } catch (RuntimeException unavailable) { return false; }
    }

    void delete(String uri) throws IOException {
        if (!DocumentsContract.deleteDocument(resolver, Uri.parse(uri))) throw new IOException();
    }

    void browse(String uri) {
        Uri tree = uri.isEmpty() ? current() : Uri.parse(uri);
        if (tree == null) { error(); return; }
        try {
            host.startActivity(new Intent(Intent.ACTION_VIEW).setDataAndType(root(tree), Document.MIME_TYPE_DIR)
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION));
        } catch (RuntimeException e) { error(); }
    }
}
