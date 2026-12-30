package app.aerimusic.android;

import android.content.*;
import android.database.*;
import android.net.Uri;
import android.os.ParcelFileDescriptor;
import android.provider.OpenableColumns;
import java.io.FileNotFoundException;

// A single immutable, private file. No filename or path comes from the caller.
public final class UpdateFile extends ContentProvider {
    static final Uri URI = Uri.parse("content://app.aerimusic.android.update/Aeri.apk");
    static final String TYPE = "application/vnd.android.package-archive";
    @Override public boolean onCreate() { return true; }
    @Override public String getType(Uri uri) { return URI.equals(uri) ? TYPE : null; }
    @Override public ParcelFileDescriptor openFile(Uri uri, String mode) throws FileNotFoundException {
        if (!URI.equals(uri) || !"r".equals(mode)) throw new FileNotFoundException();
        // The installer may not have ACCESS_NETWORK_STATE. Check Aeri's
        // route under our identity after Android has checked the URI grant.
        long token = android.os.Binder.clearCallingIdentity();
        try {
            if (!Updates.online(getContext())) throw new FileNotFoundException();
            return ParcelFileDescriptor.open(Updates.file(getContext()), ParcelFileDescriptor.MODE_READ_ONLY);
        } finally {
            android.os.Binder.restoreCallingIdentity(token);
        }
    }
    @Override public Cursor query(Uri uri, String[] columns, String s, String[] args, String sort) {
        if (!URI.equals(uri)) return null;
        if (columns == null) columns = new String[]{OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE};
        MatrixCursor cursor = new MatrixCursor(columns);
        MatrixCursor.RowBuilder row = cursor.newRow();
        for (String c : columns) {
            if (OpenableColumns.DISPLAY_NAME.equals(c)) row.add(Release.APK);
            else if (OpenableColumns.SIZE.equals(c)) row.add(Updates.file(getContext()).length());
            else row.add(null);
        }
        return cursor;
    }
    @Override public Uri insert(Uri uri, ContentValues v) { throw new UnsupportedOperationException(); }
    @Override public int update(Uri uri, ContentValues v, String s, String[] a) { throw new UnsupportedOperationException(); }
    @Override public int delete(Uri uri, String s, String[] a) { throw new UnsupportedOperationException(); }
}
