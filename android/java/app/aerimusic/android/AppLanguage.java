package app.aerimusic.android;

import android.content.Context;
import android.content.res.*;
import android.util.AtomicFile;
import java.io.*;
import java.util.Locale;

// The updater runs in another process. Read a small atomic file there instead
// of trusting a second, stale SharedPreferences cache.
final class AppLanguage {
    private static AtomicFile file(Context c) {
        return new AtomicFile(new File(c.getFilesDir(), "android-language"));
    }

    static void save(Context c, String language) {
        apply(c, language);
        AtomicFile state = file(c);
        FileOutputStream stream = null;
        try {
            stream = state.startWrite();
            ByteArrayOutputStream bytes = new ByteArrayOutputStream();
            try (DataOutputStream writer = new DataOutputStream(bytes)) { writer.writeUTF(language); }
            stream.write(bytes.toByteArray());
            state.finishWrite(stream);
        } catch (IOException e) { if (stream != null) state.failWrite(stream); }
    }

    static void restore(Context c) {
        try (DataInputStream in = new DataInputStream(file(c).openRead())) {
            apply(c, in.readUTF());
        } catch (IOException firstRun) { /* follow the system */ }
    }

    @SuppressWarnings("deprecation")
    private static void apply(Context c, String tag) {
        Resources res = c.getResources();
        Configuration cfg = new Configuration(res.getConfiguration());
        Locale locale = Locale.forLanguageTag(tag);
        if (locale.getLanguage().isEmpty() || cfg.getLocales().get(0).equals(locale)) return;
        cfg.setLocale(locale);
        res.updateConfiguration(cfg, res.getDisplayMetrics());
    }
}
