package app.aerimusic.android;

import android.content.Context;
import android.content.pm.*;
import android.net.*;
import android.os.Build;
import java.io.*;
import java.net.*;
import java.security.MessageDigest;
import java.util.Arrays;
import java.util.zip.ZipFile;
import org.json.*;

final class Updates {
    private final ConnectivityManager cm;
    private final Network wifi;
    private volatile HttpURLConnection current;
    private volatile boolean stopped;

    Updates(Context context) {
        cm = context.getSystemService(ConnectivityManager.class);
        wifi = cm.getActiveNetwork();
    }

    void cancel() {
        stopped = true;
        HttpURLConnection connection = current;
        if (connection != null) new Thread(connection::disconnect, "aeri-update-close").start();
    }

    private void check() throws IOException {
        if (stopped || wifi == null || !wifi.equals(cm.getActiveNetwork())
                || !Route.updateAllowed(Connections.flags(cm.getNetworkCapabilities(wifi), false)))
            throw new IOException("Wi-Fi unavailable");
    }

    // Bind even redirects to this network. Never retry on the new default route.
    private long transfer(String address, OutputStream out, long limit, MessageDigest hash) throws IOException {
        URL url = new URL(address);
        for (int i = 0; i < 5; ++i) {
            check();
            if (!Release.trusted(url)) throw new IOException("Unexpected host");
            HttpURLConnection conn = (HttpURLConnection) wifi.openConnection(url);
            current = conn;
            try {
                conn.setConnectTimeout(12000);
                conn.setReadTimeout(25000);
                conn.setInstanceFollowRedirects(false);
                conn.setRequestProperty("User-Agent", "Aeri-Android");
                conn.setRequestProperty("Accept-Encoding", "identity");
                int status = conn.getResponseCode();
                if (status == 301 || status == 302 || status == 303 || status == 307 || status == 308) {
                    url = new URL(url, conn.getHeaderField("Location"));
                    continue;
                }
                if (status != 200 || conn.getContentLengthLong() > limit) throw new IOException("Bad response");
                try (InputStream in = conn.getInputStream()) {
                    long count = 0, nextCheck = 0;
                    byte[] buf = new byte[65536];
                    int n;
                    while ((n = in.read(buf)) != -1) {
                        if (stopped || count+n > limit) throw new IOException();
                        if (count >= nextCheck) { check(); nextCheck = count + 262144; }
                        if (hash != null) hash.update(buf, 0, n);
                        out.write(buf, 0, n);
                        count += n;
                    }
                    check();
                    return count;
                }
            } finally {
                current = null;
                conn.disconnect();
            }
        }
        throw new IOException("Too many redirects");
    }

    Release latest() throws Exception {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        transfer("https://api.github.com/repos/" + Release.REPO + "/releases/latest", bytes, 1048576, null);
        JSONObject data = new JSONObject(bytes.toString("UTF-8"));
        if (data.getBoolean("prerelease") || data.getBoolean("draft")) return null;
        JSONArray assets = data.getJSONArray("assets");
        for (int i = 0; i < assets.length(); ++i) {
            JSONObject a = assets.getJSONObject(i);
            if (!Release.APK.equals(a.getString("name"))) continue;
            Release r = new Release(data.getString("tag_name"), a.getString("digest"), a.getLong("size"));
            if (r.url().equals(a.getString("browser_download_url"))) return r;
        }
        return null;
    }

    static PackageInfo installed(Context c) throws Exception {
        return c.getPackageManager().getPackageInfo(c.getPackageName(), PackageManager.GET_SIGNING_CERTIFICATES);
    }

    static File file(Context ctx) { return new File(ctx.getCacheDir(), "verified-update.apk"); }

    void download(Context ctx, Release r) throws Exception {
        File temp = File.createTempFile("release-", ".apk", ctx.getCacheDir());
        try {
            MessageDigest sha = MessageDigest.getInstance("SHA-256");
            try (FileOutputStream out = new FileOutputStream(temp)) {
                long n = transfer(r.url(), out, r.size, sha);
                if (!r.matches(sha.digest(), n)) throw new SecurityException();
                out.getFD().sync();
            }
            PackageInfo base = installed(ctx);
            PackageInfo apk = ctx.getPackageManager().getPackageArchiveInfo(temp.getPath(), PackageManager.GET_SIGNING_CERTIFICATES);
            if (apk == null || apk.applicationInfo == null || apk.signingInfo == null || base.signingInfo == null)
                throw new SecurityException();
            Signature[] a = base.signingInfo.getApkContentsSigners(), b = apk.signingInfo.getApkContentsSigners();
            try (ZipFile zip = new ZipFile(temp)) {
                boolean arm64 = Arrays.asList(Build.SUPPORTED_ABIS).contains("arm64-v8a")
                    && zip.getEntry("lib/arm64-v8a/libaeri.so") != null;
                if (!r.compatible(base.packageName, apk.packageName, base.getLongVersionCode(), apk.getLongVersionCode(),
                    apk.versionName, Build.VERSION.SDK_INT, apk.applicationInfo.minSdkVersion,
                    arm64, a != null && a.length == 1 && Arrays.equals(a, b))) throw new SecurityException();
            }
            if (stopped || !temp.renameTo(file(ctx))) throw new IOException();
        } finally { temp.delete(); }
    }
}
