"""Exercise both Android certificate APIs against the packaged APK and a fake PackageManager."""
from pathlib import Path
import hashlib
import subprocess as sp
from tempfile import TemporaryDirectory

stubs = {
    "android/content/pm/Signature": """
public class Signature {
    private final byte value;
    public Signature(int n) { value = (byte)n; }
    public byte[] toByteArray() { return new byte[]{value}; }
}""",
    "android/content/pm/PackageInfo": """
public class PackageInfo {
    public String packageName = "app.aerimusic.android", versionName;
    public long code;
    public long getLongVersionCode() { return code; }
    public static class Application { public int minSdkVersion = 28; }
    public Application applicationInfo = new Application();
    @Deprecated public Signature[] signatures;
    public static class Info {
        public Signature[] signers;
        public Signature[] getApkContentsSigners() { return signers; }
    }
    public Info signingInfo;
}""",
    "android/content/pm/PackageManager": """
public class PackageManager {
    public static class NameNotFoundException extends Exception {
        private static final long serialVersionUID = 1L;
    }
    public static final int GET_SIGNING_CERTIFICATES = 0x8000000;
    @Deprecated public static final int GET_SIGNATURES = 64;
    public final PackageInfo base = new PackageInfo(), apk = new PackageInfo();
    public int legacy;
    public boolean noArchive;
    public PackageInfo getPackageInfo(String name, int flags) throws NameNotFoundException {
        if (flags == GET_SIGNATURES) legacy++;
        return base;
    }
    public PackageInfo getPackageArchiveInfo(String file, int flags) {
        if (flags == GET_SIGNATURES) legacy++;
        else if (noArchive) return null;
        return apk;
    }
}""",
    "app/aerimusic/android/PackageTest": """
import android.content.pm.*;
import java.io.*;
import java.util.*;

@SuppressWarnings("deprecation")
public class PackageTest {
    static final String[] ARM = {"arm64-v8a"};
    static final String APP = "app.aerimusic.android";
    static void expect(PackageManager pm, File file, Release r, UpdatePackage.Problem problem) throws Exception {
        try {
            UpdatePackage.verify(pm, APP, file, r, 28, ARM);
            if (problem != null) throw new AssertionError("Accepted " + problem);
        } catch (UpdatePackage.Invalid e) {
            if (e.problem != problem) throw e;
        }
    }

    public static void main(String[] args) throws Exception {
        File apk = new File(args[0]);
        Release r = new Release(args[1], args[2], apk.length());
        File dir = new File(args[3], "updates");
        File partial = UpdateTransfer.partial(dir, r);
        List<Integer> progress = new ArrayList<>();
        try (InputStream in = new FileInputStream(apk)) {
            UpdateTransfer.write(in, partial, 0, r.size, () -> {}, progress::add);
        }
        assert progress.get(progress.size()-1) == 100 && Collections.frequency(progress, 100) == 1;
        assert r.cached(partial, () -> false);
        File file = new File(dir, "base.apk");
        File ready = new File(dir, "verified-update.apk");
        PackageManager pm = new PackageManager();
        pm.base.code = r.code-1;
        pm.apk.code = r.code;
        pm.apk.versionName = r.tag.substring(1);
        Signature[] good = {new Signature(1)}, bad = {new Signature(2)};
        pm.base.signingInfo = new PackageInfo.Info();
        pm.apk.signingInfo = new PackageInfo.Info();
        pm.base.signingInfo.signers = good;
        pm.apk.signingInfo.signers = good;
        pm.apk.signatures = good;
        UpdateTransfer.Step inspect = staged -> UpdatePackage.verify(pm, APP, staged, r, 28, ARM);
        UpdateTransfer.Step unexpected = path -> { throw new AssertionError("Redownload"); };
        try {
            UpdateTransfer.stage(dir, ready, r, () -> false, () -> {},
                path -> { assert path.equals(partial) && r.cached(path, () -> false); },
                staged -> { throw new UpdatePackage.Invalid(UpdatePackage.Problem.READER); }, progress::add);
            throw new AssertionError("Should fail closed");
        } catch (UpdatePackage.Invalid expected) {
            assert !ready.exists() && file.exists();
        }
        expect(pm, file, r, null);
        assert pm.legacy == 0;

        // A reported mismatch must not be retried with a different API.
        pm.apk.signingInfo.signers = bad;
        expect(pm, file, r, UpdatePackage.Problem.SIGNATURE);
        pm.apk.signingInfo.signers = new Signature[]{good[0], bad[0]};
        expect(pm, file, r, UpdatePackage.Problem.SIGNATURE);
        assert pm.legacy == 0;

        pm.apk.signingInfo.signers = new Signature[0];
        expect(pm, file, r, null);
        pm.apk.signingInfo = null;
        expect(pm, file, r, null);
        pm.noArchive = true;
        expect(pm, file, r, null);
        assert pm.legacy == 3;
        pm.apk.signatures = bad;
        expect(pm, file, r, UpdatePackage.Problem.SIGNATURE);
        pm.apk.signatures = null;
        expect(pm, file, r, UpdatePackage.Problem.READER);
        assert r.cached(file, () -> false);
        pm.apk.signatures = good;
        pm.base.signingInfo = null;
        pm.base.signatures = good;
        expect(pm, file, r, null);
        pm.apk.code++;
        expect(pm, file, r, UpdatePackage.Problem.COMPATIBILITY);
        pm.apk.code--;
        pm.apk.packageName = "wrong.package";
        expect(pm, file, r, UpdatePackage.Problem.COMPATIBILITY);
        pm.apk.packageName = APP;
        expect(pm, file, r, null);
        UpdateTransfer.stage(dir, ready, r, () -> false, () -> {}, unexpected, inspect, progress::add);
        assert ready.exists() && !file.exists() && r.cached(ready, () -> false);
        java.nio.file.Files.write(file.toPath(), new byte[]{1, 2, 3});
        try {
            UpdateTransfer.stage(dir, ready, r, () -> false, () -> {}, path -> {
                assert !file.exists();
                throw new IOException("new transfer required");
            }, unexpected, progress::add);
            throw new AssertionError("Reused invalid APK");
        } catch (IOException expected) {
            assert r.cached(ready, () -> false);
        }
        System.out.println("APK transfer, private staging and Android signer fallback OK " + r.tag);
    }
}"""
}


def verify(compiler, apk, tag):
    folder = Path(__file__).resolve().parents[1] / "java/app/aerimusic/android"
    with TemporaryDirectory() as root:
        sources = [folder / f"{name}.java" for name in ("Release", "UpdateTransfer", "UpdatePackage")]
        for name, body in stubs.items():
            path = Path(root) / (name + ".java")
            path.parent.mkdir(exist_ok=True, parents=True)
            package = name.rsplit("/", 1)[0].replace("/", ".")
            path.write_text(f"package {package};\n{body}")
            sources.append(path)
        sp.run(compiler + ["-d", root, *sources], check=True)
        digest = "sha256:" + hashlib.sha256(apk.read_bytes()).hexdigest()
        sp.run(["java", "-ea", "-cp", root, "app.aerimusic.android.PackageTest", apk, tag, digest, root], check=True)
