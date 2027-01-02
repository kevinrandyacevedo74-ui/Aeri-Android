package app.aerimusic.android;

import java.io.*;
import java.net.URI;
import java.nio.file.Files;
import java.security.MessageDigest;
import java.util.zip.ZipFile;

public class MobileTest {
    private static int count;
    private static void check(boolean ok) {
        count++;
        if (!ok) throw new AssertionError("case " + count);
    }

    private static void routes() {
        for (int i = 0; i < 64; i++) {
            boolean wifi = (i & 1) != 0, cell = (i & 2) != 0, metered = (i & 4) != 0;
            boolean vpn = (i & 8) != 0, valid = (i & 16) != 0, saver = (i & 32) != 0;
            int f = Route.flags(wifi, cell, metered, vpn, valid, saver);
            check(Route.requiresConsent(f) == (cell || (!wifi && vpn && metered)));
            check(Route.manualWifi(f, true, false, vpn) == (wifi && !cell && !vpn));
            check(!Route.manualWifi(f, true, true, vpn));
            check(!Route.manualWifi(f, false, false, vpn));
            check(Route.updateAllowed(f) == (wifi && !cell && valid));
            check(Route.continueUpdate(false, true, f) == (wifi && !cell && valid));
            check(!Route.continueUpdate(false, false, f));
            check(!Route.continueUpdate(true, true, f));
            check(((f & Route.SAVER) != 0) == saver);
        }
    }

    private static void folders(File root) throws Exception {
        check(Folder.mime("Álbum.m4a").equals("audio/mp4"));
        check(Folder.mime("Mix.opus").equals("audio/ogg"));
        check(Folder.mime("Pista.flac").equals("audio/flac"));
        check(Folder.mime("Demo.mp3").equals("audio/mpeg"));
        check(Folder.mime("Tema.wav").equals("audio/wav"));
        check(Folder.mime("Demo.webm").equals("audio/webm"));
        check(Folder.resolve(root, "Música/2026").equals(new File(root, "Música/2026").getCanonicalFile()));
        File escape = new File(root, "link");
        Files.createSymbolicLink(escape.toPath(), root.getCanonicalFile().getParentFile().toPath());
        for (String s : new String[]{"", "/other", ".", "..", "a/../song", "a//song", "a\\b", "link/other"}) {
            try { Folder.resolve(root, s); check(false); }
            catch (IOException expected) { check(true); }
        }
        Files.delete(escape.toPath());
    }

    private static void release(File root) throws Exception {
        String digest = "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        Release r = new Release("v10.5.2-android.28", digest, 3);
        byte[] sha = MessageDigest.getInstance("SHA-256").digest("abc".getBytes("UTF-8"));
        String sums = digest.substring(7) + "  " + Release.APK + "\n";
        check(Release.checksum(sums).equals(digest));
        check(Release.releaseTag(URI.create(Release.DOWNLOAD + r.tag + "/" + Release.SUMS).toURL()).equals(r.tag));
        for (String bad : new String[]{sums + sums, sums.trim() + ".zip", sums.replace('a', 'w'), ""}) {
            try { Release.checksum(bad); check(false); } catch (IOException expected) { check(true); }
        }
        for (String bad : new String[]{"https://example.org/" + r.tag + "/" + Release.SUMS,
                Release.DOWNLOAD + "../" + Release.SUMS, Release.DOWNLOAD + Release.SUMS,
                Release.DOWNLOAD + r.tag + "/fake/" + Release.SUMS}) {
            try { Release.releaseTag(URI.create(bad).toURL()); check(false); }
            catch (IOException expected) { check(true); }
        }
        check(r.displayVersion().equals("10.5.2"));
        check(Release.codeOf(r.tag) == 28);
        check(Release.codeOf("v10.5.1-android.27") < r.code);
        check(Release.codeOf("v10.5.3-android.29") > r.code);
        check(r.matches(sha, 3));
        check(!r.matches(sha, 2));
        File apk = new File(root, "test-update.apk");
        check(!r.cached(apk, () -> false));
        Files.write(apk.toPath(), new byte[]{97,98,99});
        check(r.cached(apk, () -> false));
        check(!r.cached(apk, () -> true));
        Files.write(apk.toPath(), new byte[]{97,98,100});
        check(!r.cached(apk, () -> false));
        Files.delete(apk.toPath());
        sha[1] ^= 1;
        check(!r.matches(sha, 3));
        for (String tag : new String[]{"android.10", "../", "v10.5.2-android.28/beta", "v10.5.2-android.0"}) {
            try { new Release(tag, digest, 3); check(false); }
            catch (IllegalArgumentException expected) { check(true); }
        }
        for (String bad : new String[]{"", "sha256:0123", digest.substring(1)}) {
            try { new Release(r.tag, bad, 3); check(false); }
            catch (IllegalArgumentException expected) { check(true); }
        }
        for (long size : new long[]{0, -1, Release.LIMIT + 1}) {
            try { new Release(r.tag, digest, size); check(false); }
            catch (IllegalArgumentException expected) { check(true); }
        }
        String n = "10.5.2-android.28";
        check(r.compatible("a","a",27,28,n,28,28,true,true));
        check(!r.compatible("a","a",28,28,n,28,28,true,true));
        check(!r.compatible("a","a",29,28,n,28,28,true,true));
        check(!r.compatible("a","a",27,29,n,28,28,true,true));
        check(!r.compatible("a","b",27,28,n,28,28,true,true));
        check(!r.compatible("a","a",27,28,n,28,29,true,true));
        check(!r.compatible("a","a",27,28,n,28,28,false,true));
        check(!r.compatible("a","a",27,28,n,28,28,true,false));
        check(!r.compatible("a","a",27,28,"other",28,28,true,true));
        check(Release.trusted(URI.create(r.url()).toURL()));
        check(Release.trusted(URI.create("https://release-assets.githubusercontent.com/file").toURL()));
        check(!Release.trusted(URI.create("http://github.com/file").toURL()));
        check(!Release.trusted(URI.create("https://github.com.example.net/file").toURL()));
        check(!Release.trusted(URI.create("https://name@github.com/file").toURL()));
        check(!Release.trusted(URI.create("https://github.com:8000/file").toURL()));
    }

    private static void outputRates() {
        check("44100".equals(MediaRate.choose("48000", new int[]{16000,44100})));
        check("48000".equals(MediaRate.choose("44100", new int[]{48000,96000})));
        check("44100".equals(MediaRate.choose("44100", new int[]{44100,48000})));
        check("48000".equals(MediaRate.choose("48000", new int[]{44100,48000})));
        check("44100".equals(MediaRate.choose("44100", null)));
        check("48000".equals(MediaRate.choose(null, new int[]{})));
        check("48000".equals(MediaRate.choose("8000", new int[]{8000,16000})));
    }

    private static void resume(File dir) throws Exception {
        Release r = new Release("v10.5.2-android.28",
            "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad", 3);
        check(r.page().equals("https://github.com/" + Release.REPO + "/releases/tag/" + r.tag));
        check(Release.LATEST_PAGE.equals("https://github.com/" + Release.REPO + "/releases/latest"));
        File partial = UpdateTransfer.partial(dir, r);
        byte[] content = new byte[]{97, 98, 99};
        java.util.List<Integer> steps = new java.util.ArrayList<>();
        try {
            UpdateTransfer.write(new ByteArrayInputStream(content, 0, 2), partial, 0, 3, () -> {}, steps::add);
            check(false);
        } catch (EOFException expected) { check(partial.length() == 2); }
        long start = UpdateTransfer.start(206, 2, 3, "bytes 2-2/3", 1);
        check(start == 2);
        UpdateTransfer.write(new ByteArrayInputStream(content, 2, 1), partial, start, 3, () -> {}, steps::add);
        check(steps.equals(java.util.Arrays.asList(66,99,100)));
        check(r.cached(partial, () -> false));
        Files.write(partial.toPath(), new byte[]{11, 22});
        UpdateTransfer.write(new ByteArrayInputStream(content, 2, 1), partial, start, 3, () -> {}, steps::add);
        check(!r.cached(partial, () -> false));
        start = UpdateTransfer.start(200, 2, 3, null, 3);
        check(start == 0);
        UpdateTransfer.write(new ByteArrayInputStream(content), partial, start, 3, () -> {}, steps::add);
        check(r.cached(partial, () -> false));
        for (String range : new String[]{null, "bytes 0-2/3", "bytes 2-3/4", "bytes 2-2/*"}) {
            try { UpdateTransfer.start(206, 2, 3, range, 1); check(false); }
            catch (java.net.ProtocolException expected) { check(true); }
        }
        for (int status : new int[]{200, 206, 416, 503}) {
            try { UpdateTransfer.start(status, 2, 3, "bytes 2-2/3", 2); check(false); }
            catch (IOException expected) { check(true); }
        }
        try {
            UpdateTransfer.write(new ByteArrayInputStream(content), partial, 0, 3,
                () -> { throw new IOException("lost Wi-Fi"); }, steps::add);
            check(false);
        } catch (IOException expected) { check(r.cached(partial, () -> false)); }
        try {
            UpdateTransfer.write(new ByteArrayInputStream(content), partial, 0, 2, () -> {}, steps::add);
            check(false);
        } catch (java.net.ProtocolException expected) { check(partial.length() == 0); }
        Release different = new Release(r.tag, r.digest.replace("ba78", "aa78"), 3);
        File next = UpdateTransfer.partial(dir, different);
        check(!partial.exists() && !next.equals(partial));
    }

    public static void main(String[] args) throws Exception {
        outputRates();
        resume(new File(args[0]));
        routes();
        folders(new File(args[0]));
        release(new File(args[0]));
        check(Release.APK.equals("Aeri-Android-arm64.apk"));
        try (ZipFile apk = new ZipFile(args[1])) {
            check(Release.supports(apk, new String[]{"arm64-v8a"}));
            check(Release.supports(apk, new String[]{"arm64-v8a", "armeabi-v7a"}));
            check(Release.supports(apk, new String[]{"armeabi-v7a"}) == false);
            check(!Release.supports(apk, new String[]{"x86", "x86_64"}));
            check(!Release.supports(apk, new String[]{}));
        }
        try (ZipFile incomplete = new ZipFile(args[2])) {
            check(!Release.supports(incomplete, new String[]{"arm64-v8a", "armeabi-v7a"}));
        }
        System.out.println("Mobile audio, network, folder and update checks passed: " + count);
    }
}
