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

    static final String APK = Distribution.APK;
    static final long LIMIT = 128L * 1024 * 1024;
    final String tag, digest;
    final long code, size;

    Release(String tag, String digest, long size) {
        if (!tag.matches("v[0-9]{1,6}\\.[0-9]{1,6}\\.[0-9]{1,6}-android\\.[1-9][0-9]{0,8}")
                || !digest.matches("sha256:[a-f0-9]{64}") || size <= 0 || size > LIMIT)
            throw new IllegalArgumentException();
        this.tag = tag;
        this.digest = digest;
        this.code = Long.parseLong(tag.substring(tag.lastIndexOf('.') + 1));
        this.size = size;
    }

    String url() { return "https://github.com/" + REPO + "/releases/download/" + tag + "/" + APK; }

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

    // The TV update must retain both architectures even when checked on a
    // 64-bit TV. Never mix the player and the C++ runtime from different ABIs.
    static boolean supports(ZipFile zip, String[] device) {
        for (String abi : Distribution.ABIS) {
            String dir = "lib/" + abi + "/";
            if (zip.getEntry(dir + "libaeri.so") == null ||
                    zip.getEntry(dir + "libc++_shared.so") == null) return false;
        }
        return !java.util.Collections.disjoint(Arrays.asList(device), Arrays.asList(Distribution.ABIS));
    }

    boolean compatible(String installed, String candidate, long current, long next,
                       String name, int api, int min, boolean supportedAbi, boolean sameSigner) {
        return installed.equals(candidate) && code == next && code > current && tag.equals("v" + name)
            && api >= min && supportedAbi && sameSigner;
    }
}
