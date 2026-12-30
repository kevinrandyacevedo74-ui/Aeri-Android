package app.aerimusic.android;

import android.content.*;
import android.content.pm.PackageInstaller;

/** A background process must not open a confirmation screen over another app.
 * Keep the verified APK and offer the normal Wi-Fi-checked foreground flow. */
public final class InstallResult extends BroadcastReceiver {
    @Override public void onReceive(Context context, Intent intent) {
        int state = intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE);
        if (state == PackageInstaller.STATUS_SUCCESS) {
            Updates.file(context).delete();
            context.deleteFile("release-ready");
            return;
        }
        if (intent.getBooleanExtra("foreground", false)
                && UpdateActivity.handleResult(intent, state)) return;
        if (state == PackageInstaller.STATUS_PENDING_USER_ACTION) {
            int session = intent.getIntExtra(PackageInstaller.EXTRA_SESSION_ID, -1);
            if (session >= 0) {
                try { context.getPackageManager().getPackageInstaller().abandonSession(session); }
                catch (RuntimeException ignored) { /* already finished */ }
            }
        }
        try {
            AppLanguage.restore(context);
            UpdateJob.notifyRelease(context, intent.getStringExtra("tag"), intent.getLongExtra("code", 0));
        } catch (Exception ignored) { /* periodic check will retry */ }
    }
}
