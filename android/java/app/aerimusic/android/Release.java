package app.aerimusic.android;

import java.io.File;
import java.io.FileInputStream;
import java.util.function.BooleanSupplier;
import java.net.URL;
import java.security.MessageDigest;
import java.util.Arrays;
import java.util.zip.ZipFile;

final class Release {
    static final String REPO = "kevinrandyacevedo74-ui/Aeri-Android";
    static final String LATEST_PAGE = "https://github.com/" + REPO + "/releases/latest";
    String page() { return "https://github.com/" + REPO + "/releases/tag/" + tag; }

    static final String APK = "Aeri-Android-arm64.apk";
    static final long LIMIT = 128L * 1024 * 1024;
    final String tag, digest;
    final long code, size;

    private static final String TAG = "v[0-9]{1,6}\\.[0-9]{1,6}\\.[0-9]{1,6}-android\\.[1-9][0-9]{0,8}";
    Release(String tag, String digest, long size) {
        if (!digest.matches("sha256:[a-f0-9]{64}") || size <= 0 || size > LIMIT)
            throw new IllegalArgumentException();
        this.tag = tag;
        this.digest = digest;
        this.code = codeOf(tag);
        this.size = size;
    }

    static long codeOf(String tag) {
        if (!tag.matches(TAG)) throw new IllegalArgumentException();
        return Long.parseLong(tag.substring(tag.lastIndexOf('.') + 1));
    }

    static final String SUMS = "SHA256SUMS.txt";
    static final String DOWNLOAD = "https://github.com/" + REPO + "/releases/download/";

    static String releaseTag(URL location) throws java.io.IOException {
        String path = location.toExternalForm();
        if (path.length() <= DOWNLOAD.length() + SUMS.length() + 1 || !path.startsWith(DOWNLOAD) || !path.endsWith("/" + SUMS))
            throw new java.io.IOException("Unexpected release redirect");
        String tag = path.substring(DOWNLOAD.length(), path.length() - SUMS.length() - 1);
        if (!tag.matches(TAG)) throw new java.io.IOException("Unexpected release tag");
        return tag;
    }

    static String checksum(String sums) throws java.io.IOException {
        String digest = null;
        for (String line : sums.split("\\r?\\n")) {
            if (line.length() == 66 + APK.length() && line.substring(64).equals("  " + APK)) {
                if (digest != null || !line.substring(0, 64).matches("[0-9a-f]{64}"))
                    throw new java.io.IOException("Invalid APK checksum");
                digest = "sha256:" + line.substring(0, 64);
            }
        }
        if (digest == null) throw new java.io.IOException("Missing APK checksum");
        return digest;
    }

    String displayVersion() { return tag.substring(1, tag.indexOf("-android.")); }

    String url() { return DOWNLOAD + tag + "/" + APK; }

    static boolean trusted(URL url) {
        return "https".equals(url.getProtocol()) && url.getUserInfo() == null && url.getPort() == -1
            && Arrays.asList("api.github.com", "github.com", "release-assets.githubusercontent.com",
                "objects.githubusercontent.com").contains(url.getHost());
    }

    boolean matches(byte[] sha, long length) {
        byte[] expected = new byte[32];
        for (int i = 0; i < 32; i++)
            expected[i] = (byte) Integer.parseInt(digest.substring(7+2*i, 9+2*i), 16);
        return length == size && MessageDigest.isEqual(sha, expected);
    }

    boolean cached(File apk, BooleanSupplier stopped) throws Exception {
        if (!apk.isFile() || apk.length() != size) return false;
        MessageDigest sha = MessageDigest.getInstance("SHA-256");
        long total = 0;
        try (FileInputStream input = new FileInputStream(apk)) {
            byte[] block = new byte[65536];
            int n;
            while ((n = input.read(block)) != -1) {
                if (stopped.getAsBoolean() || (total += n) > size) return false;
                sha.update(block, 0, n);
            }
        }
        return matches(sha.digest(), total);
    }

    static boolean supports(ZipFile zip, String[] device) {
        return Arrays.asList(device).contains("arm64-v8a")
            && zip.getEntry("lib/arm64-v8a/libaeri.so") != null
            && zip.getEntry("lib/arm64-v8a/libc++_shared.so") != null;
    }

    boolean compatible(String installed, String candidate, long current, long next,
                       String name, int api, int min, boolean supportedAbi, boolean sameSigner) {
        return installed.equals(candidate) && code == next && code > current && tag.equals("v" + name)
            && api >= min && supportedAbi && sameSigner;
    }
}
