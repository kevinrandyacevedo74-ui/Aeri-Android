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
        // Android TV searches the hierarchy for a focusable editor at
        // startup. The one-pixel input bridge must not claim the D-pad.
        if (Distribution.TV) setVisibility(INVISIBLE);
        setFocusableInTouchMode(true);
        setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO);
    }

    private boolean search, playlist;
    private int generation;

    void show(String mode) {
        InputMethodManager ime = getContext().getSystemService(InputMethodManager.class);
        if ("0".equals(mode)) {
            generation++;
            if (Distribution.TV) setVisibility(INVISIBLE);
            ime.hideSoftInputFromWindow(getWindowToken(), 0);
            clearFocus();
            return;
        }
        boolean list = "playlist".equals(mode);
        boolean find = list || "search".equals(mode);
        boolean changed = playlist != list || search != find;
        playlist = list;
        search = find;
        if (Distribution.TV) setVisibility(VISIBLE);
        if (hasFocus()) {
            if (changed) ime.restartInput(this);
        } else if (!requestFocus()) {
            if (Distribution.TV) setVisibility(INVISIBLE);
            return;
        }
        ime.showSoftInput(this, 0);
    }

    @Override public boolean onCheckIsTextEditor() {
        return !Distribution.TV || getVisibility() == VISIBLE;
    }

    @Override public InputConnection onCreateInputConnection(EditorInfo info) {
        if (!onCheckIsTextEditor()) return null;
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
            // BaseInputConnection has an empty Editable. The actual selection
            // belongs to the playlist TextEdit, including during IME resizing.
            @Override public boolean performContextMenuAction(int id) {
                if (!active()) return false;
                if (!playlist) return super.performContextMenuAction(id);
                if (!finishComposingText()) return false;
                switch (id) {
                    case android.R.id.copy: AeriActivity.edit(7, ""); break;
                    case android.R.id.cut: AeriActivity.edit(8, ""); break;
                    case android.R.id.paste:
                    case android.R.id.pasteAsPlainText:
                        android.content.ClipData clip = getContext().getSystemService(
                            android.content.ClipboardManager.class).getPrimaryClip();
                        if (clip == null || clip.getItemCount() == 0) return false;
                        CharSequence text = clip.getItemAt(0).getText();
                        if (text == null) return false;
                        AeriActivity.edit(9, text.toString());
                        break;
                    case android.R.id.selectAll: AeriActivity.edit(10, ""); break;
                    default: return super.performContextMenuAction(id);
                }
                return true;
            }
            @Override public boolean performEditorAction(int id) {
                if (!finishComposingText()) return false;
                AeriActivity.edit(4, "");
                return true;
            }
        };
    }
}
