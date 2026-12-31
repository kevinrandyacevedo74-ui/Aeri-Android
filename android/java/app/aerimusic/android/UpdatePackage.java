package app.aerimusic.android;

import android.content.pm.PackageInfo;
import android.content.pm.PackageManager;
import android.content.pm.Signature;
import java.io.File;
import java.io.IOException;
import java.util.Arrays;
import java.util.zip.ZipFile;

/** Package inspection after the entire file matches the pinned GitHub digest. */
final class UpdatePackage {
    enum Problem { READER, SIGNATURE, COMPATIBILITY }

    static final class Invalid extends SecurityException {
        private static final long serialVersionUID = 1L;
        final Problem problem;
        Invalid(Problem problem) {
            super(problem.name());
            this.problem = problem;
        }
    }

    private interface Read { PackageInfo get(int flags) throws PackageManager.NameNotFoundException; }

    private final PackageInfo info;
    private final Signature signer;

    private UpdatePackage(PackageInfo info, Signature signer) {
        this.info = info;
        this.signer = signer;
    }

    // Some vendor package readers return metadata without SigningInfo for
    // archives. Ask the platform for its legacy signer only if data is absent.
    // Never retry a signature mismatch, or select one signer from several.
    @SuppressWarnings("deprecation")
    private static UpdatePackage inspect(Read read) {
        for (int flags : new int[]{PackageManager.GET_SIGNING_CERTIFICATES, PackageManager.GET_SIGNATURES}) {
            PackageInfo info;
            Signature[] signers;
            try {
                info = read.get(flags);
                if (info == null) continue;
                if (flags == PackageManager.GET_SIGNING_CERTIFICATES) {
                    if (info.signingInfo == null) continue;
                    signers = info.signingInfo.getApkContentsSigners();
                } else {
                    signers = info.signatures;
                }
            } catch (PackageManager.NameNotFoundException | UnsupportedOperationException | NullPointerException unavailable) {
                continue;
            }
            if (signers == null || signers.length == 0) continue;
            if (signers.length != 1 || signers[0] == null) throw new Invalid(Problem.SIGNATURE);
            return new UpdatePackage(info, signers[0]);
        }
        throw new Invalid(Problem.READER);
    }

    static void verify(PackageManager pm, String packageName, File file, Release release,
                       int sdk, String[] abis) throws IOException {
        UpdatePackage base = inspect(flags -> pm.getPackageInfo(packageName, flags));
        UpdatePackage archive = inspect(flags -> pm.getPackageArchiveInfo(file.getAbsolutePath(), flags));
        PackageInfo apk = archive.info;
        if (apk.applicationInfo == null) throw new Invalid(Problem.READER);
        boolean sameSigner = Arrays.equals(base.signer.toByteArray(), archive.signer.toByteArray());
        try (ZipFile zip = new ZipFile(file)) {
            if (!packageName.equals(base.info.packageName) || !release.compatible(base.info.packageName,
                    apk.packageName, base.info.getLongVersionCode(), apk.getLongVersionCode(), apk.versionName,
                    sdk, apk.applicationInfo.minSdkVersion, Release.supports(zip, abis), sameSigner))
                throw new Invalid(sameSigner ? Problem.COMPATIBILITY : Problem.SIGNATURE);
        }
    }
}
