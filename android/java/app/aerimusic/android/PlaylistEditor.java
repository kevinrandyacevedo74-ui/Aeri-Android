package app.aerimusic.android;

import android.content.Context;
import android.os.Build;
import android.text.*;
import android.util.TypedValue;
import android.view.*;
import android.view.inputmethod.*;
import android.widget.EditText;
import org.json.*;

// One real Editable for the active playlist. Moving the view must not replace
// its InputConnection, selection handles, composing spans or clipboard menu.
final class PlaylistEditor extends EditText {
    private String owner;
    private boolean binding;

    PlaylistEditor(Context context) {
        super(context);
        setVisibility(GONE);
        setSingleLine(true);
        setSaveEnabled(false);
        setBackground(null);
        setPadding(0, 0, 0, 0);
        setGravity(Gravity.START | Gravity.CENTER_VERTICAL);
        setIncludeFontPadding(false);
        setImportantForAutofill(IMPORTANT_FOR_AUTOFILL_NO);
        setImeOptions(EditorInfo.IME_ACTION_SEARCH | EditorInfo.IME_FLAG_NO_EXTRACT_UI | EditorInfo.IME_FLAG_NO_FULLSCREEN);
        addTextChangedListener(new TextWatcher() {
            public void beforeTextChanged(CharSequence s, int start, int count, int after) {}
            public void onTextChanged(CharSequence s, int start, int before, int count) {}
            public void afterTextChanged(Editable s) {
                publishEdit();
            }
        });
        setOnEditorActionListener((v, action, event) -> {
            if (event != null && event.getAction() != KeyEvent.ACTION_DOWN) return true;
            AeriActivity.command("keyboard-closed", 0);
            close();
            return true;
        });
    }

    @Override protected void onSelectionChanged(int start, int end) {
        super.onSelectionChanged(start, end);
        if (start >= 0 && end >= 0) publishEdit();
    }

    private void publishEdit() {
        if (binding || owner == null) return;
        Editable text = getText();
        int a = getSelectionStart(), b = getSelectionEnd();
        if (a < 0 || b < 0) a = b = text.length();
        AeriActivity.edit(11, owner + ":" + a + ":" + b + ":" + text);
    }

    @Override public InputConnection onCreateInputConnection(EditorInfo attrs) {
        InputConnection base = super.onCreateInputConnection(attrs);
        if (base == null) return null;
        // Some IMEs send DEL as a key pair instead of deleteSurroundingText.
        // Dispatch directly to the active editor before NativeActivity can consume it.
        String active = owner;
        return new InputConnectionWrapper(base, false) {
            @Override public boolean sendKeyEvent(KeyEvent event) {
                int key = event.getKeyCode();
                if (key != KeyEvent.KEYCODE_DEL && key != KeyEvent.KEYCODE_FORWARD_DEL)
                    return super.sendKeyEvent(event);
                if (active == null || !active.equals(owner) || !hasFocus()) return false;
                return PlaylistEditor.this.dispatchKeyEvent(event);
            }
        };
    }

    void place(String value) {
        try {
            JSONArray data = new JSONArray(value);
            String id = data.getString(0);
            JSONArray rect = data.getJSONArray(1);
            boolean opening = !id.equals(owner);
            owner = id;
            if (opening || data.getBoolean(5)) {
                binding = true;
                setText(data.getString(3));
                setSelection(length());
                binding = false;
                publishEdit();
            }
            setHint(data.getString(4));
            // The native surface can cover a child EditText. Let egui paint
            // the same string on every device, including while composing.
            setTextColor(0);
            setHintTextColor(0);
            setHighlightColor(0);
            if (opening && Build.VERSION.SDK_INT >= 29)
                setTextCursorDrawable(new android.graphics.drawable.ColorDrawable(0));
            setTextSize(TypedValue.COMPLEX_UNIT_PX, rect.getInt(4));
            int w = rect.getInt(2), h = rect.getInt(3);
            boolean visible = w > 0 && h >= rect.getInt(4);
            ViewGroup.LayoutParams lp = getLayoutParams();
            int width = visible ? w : 1, height = visible ? h : 1;
            if (lp.width != width || lp.height != height) {
                lp.width = width;
                lp.height = height;
                setLayoutParams(lp);
            }
            setTranslationX(visible ? rect.getInt(0) : -2);
            setTranslationY(visible ? rect.getInt(1) : -2);
            setVisibility(VISIBLE);
            if (opening || !hasFocus()) {
                requestFocus();
                post(() -> {
                    if (id.equals(owner) && hasFocus())
                        getContext().getSystemService(InputMethodManager.class).showSoftInput(this, 0);
                });
            }
        } catch (JSONException invalid) { close(); }
    }

    void close() {
        if (owner == null) return;
        owner = null;
        getContext().getSystemService(InputMethodManager.class).hideSoftInputFromWindow(getWindowToken(), 0);
        clearFocus();
        setVisibility(GONE);
    }
}
