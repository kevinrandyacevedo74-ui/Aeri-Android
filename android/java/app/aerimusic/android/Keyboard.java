package app.aerimusic.android;

import android.content.Context;
import android.text.InputType;
import android.view.View;
import android.view.inputmethod.*;

// NativeActivity receives key events, but most software keyboards commit
// whole strings. Forward composition and commits to the focused egui editor.
final class Keyboard extends View {
    Keyboard(Context context) {
        super(context);
        setFocusableInTouchMode(true);
        setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO);
    }

    void show(boolean on) {
        InputMethodManager ime = getContext().getSystemService(InputMethodManager.class);
        if (on) {
            requestFocus();
            ime.showSoftInput(this, 0);
        } else {
            ime.hideSoftInputFromWindow(getWindowToken(), 0);
            clearFocus();
        }
    }

    @Override public boolean onCheckIsTextEditor() { return true; }

    @Override public InputConnection onCreateInputConnection(EditorInfo info) {
        info.inputType = InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS;
        info.imeOptions = EditorInfo.IME_ACTION_DONE | EditorInfo.IME_FLAG_NO_EXTRACT_UI;
        return new BaseInputConnection(this, true) {
            private String composing;
            @Override public boolean setComposingText(CharSequence text, int cursor) {
                composing = text.toString();
                AeriActivity.edit(1, composing);
                return true;
            }
            @Override public boolean finishComposingText() {
                if (composing != null) commitText(composing, 1);
                return true;
            }
            @Override public boolean commitText(CharSequence text, int cursor) {
                AeriActivity.edit(composing == null ? 0 : 2, text.toString());
                composing = null;
                return true;
            }
            @Override public boolean deleteSurroundingText(int before, int after) {
                for (int i=0; i<Math.min(before, 1024); i++) AeriActivity.edit(3, "");
                for (int i=0; i<Math.min(after, 1024); i++) AeriActivity.edit(5, "");
                return true;
            }
            @Override public boolean performEditorAction(int id) {
                finishComposingText();
                AeriActivity.edit(4, "");
                return true;
            }
        };
    }
}
