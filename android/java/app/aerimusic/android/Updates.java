package app.aerimusic.android;

import android.content.Context;
import android.content.pm.*;
import android.net.*;
import android.os.Build;
import java.io.*;
import java.net.*;
import java.util.function.IntConsumer;
import java.util.Arrays;
import java.util.zip.ZipFile;
import org.json.*;

final class Updates {
    private final ConnectivityManager cm;
    private final Network wifi;
    private volatile HttpURLConnection current;
    private volatile boolean stopped;

    private final boolean manual;

    Updates(Context context) { this(context, false); }

    Updates(Context context, boolean manual) {
        this.manual = manual;
        cm = context.getSystemService(ConnectivityManager.class);
        wifi = cm.getActiveNetwork();
    }

    void cancel() {
        stopped = true;
        HttpURLConnection connection = current;
        if (connection != null) new Thread(connection::disconnect, "aeri-update-close").start();
    }

    static boolean online(Context context) {
        ConnectivityManager cm = context.getSystemService(ConnectivityManager.class);
        Network current = cm.getActiveNetwork();
        return current != null && allowed(cm.getNetworkCapabilities(current), true);
    }

    private static boolean allowed(NetworkCapabilities caps, boolean manual) {
        if (caps == null) return false;
        int flags = Connections.flags(caps, false);
        return manual ? Route.manualWifi(flags,
            caps.hasCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET),
            caps.hasCapability(NetworkCapabilities.NET_CAPABILITY_CAPTIVE_PORTAL),
            caps.hasTransport(NetworkCapabilities.TRANSPORT_VPN)) : Route.updateAllowed(flags);
    }

    void check() throws IOException {
        if (stopped || wifi == null || !wifi.equals(cm.getActiveNetwork()) ||
                !allowed(cm.getNetworkCapabilities(wifi), manual))
            throw new IOException("Wi-Fi unavailable");
    }

    // Bind even redirects to this network. Never retry on the new default route.
    private long transfer(String address, ByteArrayOutputStream metadata, File partial,
                          long limit, IntConsumer progress) throws IOException {
        boolean head = metadata == null && partial == null;
        long offset = partial == null ? 0 : partial.length();
        URL url = new URL(address);
        for (int i = 0; i < 5; ++i) {
            check();
            if (!Release.trusted(url)) throw new IOException("Unexpected host");
            HttpURLConnection conn = (HttpURLConnection) wifi.openConnection(url);
            current = conn;
            try {
                if (head) conn.setRequestMethod("HEAD");
                conn.setUseCaches(false);
                conn.setConnectTimeout(15000);
                conn.setReadTimeout(25000);
                conn.setInstanceFollowRedirects(false);
                conn.setRequestProperty("User-Agent", "Aeri-Android");
                conn.setRequestProperty("Accept-Encoding", "identity");
                if (offset > 0) conn.setRequestProperty("Range", "bytes=" + offset + "-");
                int status = conn.getResponseCode();
                if (status == 301 || status == 302 || status == 303 || status == 307 || status == 308) {
                    url = new URL(url, conn.getHeaderField("Location"));
                    continue;
                }
                if (head) {
                    long length = conn.getContentLengthLong();
                    if (status != 200 || length <= 0 || length > limit) throw new IOException("Bad APK size");
                    check();
                    return length;
                }
                if (partial != null) {
                    long start = UpdateTransfer.start(status, offset, limit,
                        conn.getHeaderField("Content-Range"), conn.getContentLengthLong());
                    try (InputStream in = conn.getInputStream()) {
                        UpdateTransfer.write(in, partial, start, limit, this::check, progress);
                    }
                } else {
                    if (status != 200 || conn.getContentLengthLong() > limit) throw new IOException("Bad response");
                    try (InputStream in = conn.getInputStream()) {
                        byte[] buf = new byte[16384];
                        int n;
                        while ((n = in.read(buf)) != -1) {
                            if (stopped || metadata.size() + n > limit) throw new IOException();
                            metadata.write(buf, 0, n);
                        }
                    }
                }
                check();
                return 0;
            } finally {
                current = null;
                conn.disconnect();
            }
        }
        throw new IOException("Too many redirects");
    }

    Release latest() throws Exception {
        try { return viaApi(); }
        catch (IOException | JSONException unavailable) {
            check();
            if (!manual) throw unavailable;
            return viaPublicRelease();
        }
    }

    // The anonymous API can be rate-limited on shared Wi-Fi. Resolve the
    // stable tag via GitHub itself, then pin both files to that exact tag.
    private Release viaPublicRelease() throws Exception {
        String address = Release.LATEST_PAGE + "/download/" + Release.SUMS;
        HttpURLConnection conn = (HttpURLConnection) wifi.openConnection(new URL(address));
        current = conn;
        String tag;
        try {
            check();
            conn.setInstanceFollowRedirects(false);
            conn.setUseCaches(false);
            conn.setConnectTimeout(12000);
            conn.setReadTimeout(15000);
            conn.setRequestMethod("HEAD");
            int status = conn.getResponseCode();
            if (status != 302 && status != 307) throw new IOException("Expected release redirect");
            tag = Release.releaseTag(new URL(conn.getHeaderField("Location")));
        } finally {
            current = null;
            conn.disconnect();
        }
        String base = Release.DOWNLOAD + tag + "/";
        ByteArrayOutputStream sums = new ByteArrayOutputStream();
        transfer(base + Release.SUMS, sums, null, 16384, null);
        String digest = Release.checksum(sums.toString("UTF-8"));
        long size = transfer(base + Release.APK, null, null, Release.LIMIT, null);
        return new Release(tag, digest, size);
    }

    private Release viaApi() throws Exception {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        transfer("https://api.github.com/repos/" + Release.REPO + "/releases/latest", bytes, null, 1048576, null);
        JSONObject data = new JSONObject(bytes.toString("UTF-8"));
        if (data.getBoolean("prerelease") || data.getBoolean("draft")) return null;
        JSONArray assets = data.getJSONArray("assets");
        for (int i = 0; i < assets.length(); ++i) {
            JSONObject a = assets.getJSONObject(i);
            if (!Release.APK.equals(a.getString("name"))) continue;
            if (manual && a.isNull("digest")) return viaPublicRelease();
            Release r = new Release(data.getString("tag_name"), a.getString("digest"), a.getLong("size"));
            if (r.url().equals(a.getString("browser_download_url"))) return r;
        }
        return null;
    }

    static PackageInfo installed(Context c) throws Exception {
        return c.getPackageManager().getPackageInfo(c.getPackageName(), PackageManager.GET_SIGNING_CERTIFICATES);
    }

    static File file(Context ctx) { return new File(ctx.getCacheDir(), "verified-update.apk"); }

    // The manual and scheduled checks share one private APK in :updates.
    // Always verify a cached copy against the fresh GitHub digest.
    void download(Context ctx, Release r) throws Exception {
        download(ctx, r, percent -> {});
    }

    void download(Context ctx, Release r, IntConsumer progress) throws Exception {
        synchronized (Updates.class) {
            check();
            if (r.cached(file(ctx), () -> stopped)) verify(ctx, file(ctx), r);
            else fetch(ctx, r, progress);
            check();
        }
    }

    private void fetch(Context ctx, Release r, IntConsumer progress) throws Exception {
        File partial = UpdateTransfer.partial(ctx.getCacheDir(), r);
        for (int attempt = 0; ; attempt++) {
            check();
            try {
                progress.accept((int)(partial.length() * 100 / r.size));
                if (partial.length() < r.size)
                    transfer(r.url(), null, partial, r.size, progress);
                check();
                // Always hash the complete APK, including bytes from earlier runs.
                if (!r.cached(partial, () -> stopped)) {
                    check();
                    throw new java.net.ProtocolException("Update digest mismatch");
                }
                verify(ctx, partial, r);
                check();
                if (!partial.renameTo(file(ctx))) throw new IOException("Cannot save verified APK");
                return;
            } catch (IOException e) {
                check();
                // A stale range, bad digest or invalid length needs a clean request.
                if (e instanceof ProtocolException && partial.exists() && !partial.delete()) throw e;
                if (attempt != 0) throw e;
                Thread.sleep(750);
            } catch (SecurityException invalid) {
                partial.delete();
                throw invalid;
            }
        }
    }

    private void verify(Context ctx, File temp, Release r) throws Exception {
            PackageInfo base = installed(ctx);
            PackageInfo apk = ctx.getPackageManager().getPackageArchiveInfo(temp.getPath(), PackageManager.GET_SIGNING_CERTIFICATES);
            if (apk == null || apk.applicationInfo == null || apk.signingInfo == null || base.signingInfo == null)
                throw new SecurityException();
            Signature[] a = base.signingInfo.getApkContentsSigners(), b = apk.signingInfo.getApkContentsSigners();
            try (ZipFile zip = new ZipFile(temp)) {
                boolean supportedAbi = Release.supports(zip, Build.SUPPORTED_ABIS);
                if (!r.compatible(base.packageName, apk.packageName, base.getLongVersionCode(), apk.getLongVersionCode(),
                    apk.versionName, Build.VERSION.SDK_INT, apk.applicationInfo.minSdkVersion,
                    supportedAbi, a != null && a.length == 1 && Arrays.equals(a, b))) throw new SecurityException();
            }
    }

    boolean verified(Context ctx, Release r) throws Exception {
        synchronized (Updates.class) {
            check();
            if (!r.cached(file(ctx), () -> stopped)) return false;
            verify(ctx, file(ctx), r);
            check();
            return true;
        }
    }

    // The OS ultimately decides whether a self-update can proceed unattended.
    boolean automatic(Context c, Release release) throws Exception {
        if (Build.VERSION.SDK_INT < 31 || !c.getPackageManager().canRequestPackageInstalls()) return false;
        return install(c, release, false);
    }

    boolean install(Context c, Release release, boolean foreground) throws Exception {
        synchronized (Updates.class) {
            if (!verified(c, release) || !c.getPackageManager().canRequestPackageInstalls()) return false;
            PackageInstaller installer = c.getPackageManager().getPackageInstaller();
            PackageInstaller.SessionParams params = new PackageInstaller.SessionParams(
                PackageInstaller.SessionParams.MODE_FULL_INSTALL);
            params.setAppPackageName(c.getPackageName());
            params.setSize(release.size);
            if (Build.VERSION.SDK_INT >= 31) {
                params.setRequireUserAction(foreground ? PackageInstaller.SessionParams.USER_ACTION_REQUIRED
                        : PackageInstaller.SessionParams.USER_ACTION_NOT_REQUIRED);
            }
            int id = installer.createSession(params);
            boolean committed = false;
            try (PackageInstaller.Session session = installer.openSession(id)) {
                try (InputStream input = new FileInputStream(file(c));
                     OutputStream output = session.openWrite("base.apk", 0, release.size)) {
                    byte[] buf = new byte[65536];
                    int n;
                    long count = 0;
                    while ((n = input.read(buf)) != -1) {
                        if (count % 1048576 == 0) check();
                        output.write(buf, 0, n);
                        count += n;
                    }
                    if (count != release.size) throw new IOException();
                    session.fsync(output);
                }
                android.content.Intent result = new android.content.Intent(c, InstallResult.class)
                    .putExtra("foreground", foreground).putExtra("session", id)
                    .putExtra("tag", release.tag).putExtra("code", release.code);
                android.app.PendingIntent reply = android.app.PendingIntent.getBroadcast(c, id, result,
                    android.app.PendingIntent.FLAG_UPDATE_CURRENT |
                    (Build.VERSION.SDK_INT >= 31 ? android.app.PendingIntent.FLAG_MUTABLE : 0));
                check();
                session.commit(reply.getIntentSender());
                committed = true;
                return true;
            } finally {
                if (!committed) installer.abandonSession(id);
            }
        }
    }
}
