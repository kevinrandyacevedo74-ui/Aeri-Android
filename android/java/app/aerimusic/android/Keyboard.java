package app.aerimusic.android;

import android.content.Context;
import android.text.InputType;
import android.view.View;
import android.view.KeyEvent;
import android.view.inputmethod.*;

// NativeActivity receives key events, but most software keyboards commit
// whole strings. Forward composition and commits to the focused egui editor.
final class Keyboard extends View {
    Keyboard(Context context) {
        super(context);
        setFocusableInTouchMode(true);
        setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO);
    }

    private boolean search;
    private int generation;

    void show(String mode) {
        InputMethodManager ime = getContext().getSystemService(InputMethodManager.class);
        if ("0".equals(mode)) {
            generation++;
            ime.hideSoftInputFromWindow(getWindowToken(), 0);
            clearFocus();
            return;
        }
        boolean changed = search != "search".equals(mode);
        search = "search".equals(mode);
        if (hasFocus()) {
            if (changed) ime.restartInput(this);
        } else if (!requestFocus()) return;
        ime.showSoftInput(this, 0);
    }

    @Override public boolean onCheckIsTextEditor() { return true; }

    @Override public InputConnection onCreateInputConnection(EditorInfo info) {
        info.inputType = InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS;
        info.imeOptions = (search ? EditorInfo.IME_ACTION_SEARCH : EditorInfo.IME_ACTION_DONE)
            | EditorInfo.IME_FLAG_NO_EXTRACT_UI | EditorInfo.IME_FLAG_NO_FULLSCREEN;
        final int epoch = ++generation;
        return new BaseInputConnection(this, true) {
            private String composing;
            private boolean active() { return epoch == generation && hasFocus(); }
            @Override public boolean setComposingText(CharSequence text, int cursor) {
                if (!active()) return false;
                composing = text.toString();
                AeriActivity.edit(1, composing);
                return true;
            }
            @Override public boolean finishComposingText() {
                if (!active()) return false;
                if (composing != null) {
                    AeriActivity.edit(2, composing);
                    composing = null;
                }
                return true;
            }
            @Override public boolean commitText(CharSequence text, int cursor) {
                if (!active()) return false;
                if (search && ("\n".contentEquals(text) || "\r".contentEquals(text)))
                    return performEditorAction(EditorInfo.IME_ACTION_SEARCH);
                AeriActivity.edit(composing == null ? 0 : 2, text.toString());
                composing = null;
                return true;
            }
            @Override public boolean deleteSurroundingText(int before, int after) {
                if (!finishComposingText()) return false;
                for (int i=0; i<Math.min(before, 1024); i++) AeriActivity.edit(3, "");
                for (int i=0; i<Math.min(after, 1024); i++) AeriActivity.edit(5, "");
                return true;
            }
            @Override public boolean sendKeyEvent(KeyEvent event) {
                if (!active()) return false;
                int key = event.getKeyCode();
                if (key != KeyEvent.KEYCODE_ENTER && key != KeyEvent.KEYCODE_NUMPAD_ENTER
                        && key != KeyEvent.KEYCODE_DEL && key != KeyEvent.KEYCODE_FORWARD_DEL)
                    return super.sendKeyEvent(event);
                if (event.getAction() != KeyEvent.ACTION_DOWN) return true;
                if (key == KeyEvent.KEYCODE_DEL) return deleteSurroundingText(1, 0);
                if (key == KeyEvent.KEYCODE_FORWARD_DEL) return deleteSurroundingText(0, 1);
                return performEditorAction(EditorInfo.IME_ACTION_SEARCH);
            }
            @Override public boolean performEditorAction(int id) {
                if (!finishComposingText()) return false;
                AeriActivity.edit(4, "");
                return true;
            }
        };
    }
}
