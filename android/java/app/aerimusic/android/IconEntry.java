package app.aerimusic.android;

import android.app.Activity;
import android.content.Intent;
import android.os.Bundle;

/** Aliases live only on this short-lived activity, never on the playback task. */
public final class IconEntry extends Activity {
    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        try {
            startActivity(new Intent(this, AeriActivity.class)
                .setAction(Intent.ACTION_MAIN)
                .addCategory(Intent.CATEGORY_LAUNCHER)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_SINGLE_TOP));
        } finally {
            finish();
        }
    }
}
