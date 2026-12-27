package app.aerimusic.android;

import android.app.*;
import android.content.*;
import android.net.Uri;
import android.os.Bundle;
import android.provider.Settings;
import android.widget.Toast;

public final class UpdateActivity extends Activity {
    private final int permission = 291;
    private Updates transfer;
    private AlertDialog progress;
    private Release release;
    private AlertDialog prompt;

    @Override protected void onCreate(Bundle state) {
        AppLanguage.restore(this);
        super.onCreate(state);
        setFinishOnTouchOutside(false);
        progress = new AlertDialog.Builder(this).setMessage(R.string.checking)
            .setOnCancelListener(d -> finish()).show();
        Updates lookup = new Updates(this);
        transfer = lookup;
        new Thread(() -> {
            try {
                Release r = lookup.latest();
                long installed = Updates.installed(this).getLongVersionCode();
                runOnUiThread(() -> {
                    if (isFinishing() || isDestroyed()) return;
                    progress.dismiss();
                    if (r == null) { message(R.string.update_error); return; }
                    if (r.code <= installed) { message(R.string.no_new); return; }
                    release = r;
                    prompt = new AlertDialog.Builder(this).setTitle(getString(R.string.update_title, r.tag))
                        .setNeutralButton("GitHub", (d,i) -> openPage())
                        .setMessage(R.string.install_question)
                        .setPositiveButton(R.string.download, (d,i) -> start())
                        .setNegativeButton(android.R.string.cancel, (d,i) -> finish())
                        .setOnCancelListener(d -> finish()).show();
                });
            } catch (Exception e) { runOnUiThread(() -> message(R.string.update_error)); }
        }, "aeri-release-info").start();
    }

    private void openPage() {
        try {
            startActivity(new Intent(Intent.ACTION_VIEW,
                Uri.parse(release == null ? Release.LATEST_PAGE : release.page())));
        } catch (RuntimeException missing) {
            Toast.makeText(this, R.string.update_error, Toast.LENGTH_LONG).show();
        }
        finish();
    }

    private void start() {
        progress = new AlertDialog.Builder(this).setMessage(R.string.verifying)
            .setNegativeButton(android.R.string.cancel, (d,i) -> finish())
            .setOnCancelListener(d -> finish()).show();
        Updates run = transfer;
        new Thread(() -> {
            try {
                run.download(this, release, percent -> runOnUiThread(() -> {
                    if (!isFinishing() && !isDestroyed() && progress.isShowing())
                        progress.setMessage(getString(R.string.verifying) + " " + percent + " %");
                }));
                runOnUiThread(this::offer);
            } catch (Exception e) { runOnUiThread(() -> message(R.string.update_error)); }
        }, "aeri-verify-update").start();
    }

    private void offer() {
        if (isFinishing() || isDestroyed()) return;
        progress.dismiss();
        if (getPackageManager().canRequestPackageInstalls()) install();
        else prompt = new AlertDialog.Builder(this).setMessage(R.string.install_permission)
            .setPositiveButton(android.R.string.ok, (d,i) -> {
                try {
                    startActivityForResult(new Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                        Uri.parse("package:" + getPackageName())), permission);
                } catch (RuntimeException e) { message(R.string.update_error); }
            }).setNegativeButton(android.R.string.cancel, (d,i) -> finish())
            .setOnCancelListener(d -> finish()).show();
    }

    @Override protected void onActivityResult(int code, int result, Intent data) {
        super.onActivityResult(code, result, data);
        if (code == permission) {
            if (!getPackageManager().canRequestPackageInstalls()) { finish(); return; }
            // Settings may have been open for a while. Recheck the private
            // cached APK and the Wi-Fi route before invoking the installer.
            transfer = new Updates(this);
            start();
        }
    }

    private void install() {
        if (!Updates.online(this)) { message(R.string.update_error); return; }
        if (!getPackageManager().canRequestPackageInstalls()) { finish(); return; }
        try {
            startActivity(new Intent(Intent.ACTION_VIEW)
                .setDataAndType(UpdateFile.URI, UpdateFile.TYPE)
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION));
            finish();
        } catch (RuntimeException e) { message(R.string.update_error); }
    }

    private void message(int text) {
        if (isFinishing() || isDestroyed()) return;
        progress.dismiss();
        prompt = new AlertDialog.Builder(this).setMessage(text)
            .setPositiveButton(android.R.string.ok, (d,i) -> finish())
            .setNeutralButton("GitHub", (d,i) -> openPage())
            .setOnCancelListener(d -> finish()).show();
    }

    @Override protected void onDestroy() {
        if (transfer != null) transfer.cancel();
        if (progress != null) progress.dismiss();
        if (prompt != null) prompt.dismiss();
        super.onDestroy();
    }
}
