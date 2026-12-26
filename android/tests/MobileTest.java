package app.aerimusic.android;

import java.io.*;
import java.net.URI;
import java.nio.file.Files;
import java.security.MessageDigest;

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
        Release r = new Release("v7.0.0-android.15", digest, 3);
        byte[] sha = MessageDigest.getInstance("SHA-256").digest("abc".getBytes("UTF-8"));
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
        for (String tag : new String[]{"android.10", "../", "v7.0.0-android.15/beta", "v7.0.0-android.0"}) {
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
        String n = "7.0.0-android.15";
        check(r.compatible("a","a",14,15,n,28,28,true,true));
        check(!r.compatible("a","a",15,15,n,28,28,true,true));
        check(!r.compatible("a","a",16,15,n,28,28,true,true));
        check(!r.compatible("a","a",14,16,n,28,28,true,true));
        check(!r.compatible("a","b",14,15,n,28,28,true,true));
        check(!r.compatible("a","a",14,15,n,28,29,true,true));
        check(!r.compatible("a","a",14,15,n,28,28,false,true));
        check(!r.compatible("a","a",14,15,n,28,28,true,false));
        check(!r.compatible("a","a",14,15,"other",28,28,true,true));
        check(Release.trusted(URI.create(r.url()).toURL()));
        check(Release.trusted(URI.create("https://release-assets.githubusercontent.com/file").toURL()));
        check(!Release.trusted(URI.create("http://github.com/file").toURL()));
        check(!Release.trusted(URI.create("https://github.com.example.net/file").toURL()));
        check(!Release.trusted(URI.create("https://name@github.com/file").toURL()));
        check(!Release.trusted(URI.create("https://github.com:8000/file").toURL()));
    }

    public static void main(String[] args) throws Exception {
        routes();
        folders(new File(args[0]));
        release(new File(args[0]));
        System.out.println("Mobile network, folder and update checks passed: " + count);
    }
}
