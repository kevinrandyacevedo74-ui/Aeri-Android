"""Exercise the real Keyboard input connection against a minimal Android view."""
from pathlib import Path
import subprocess as sp
from tempfile import TemporaryDirectory

stubs = {
    "android/os/Build": "public class Build { public static class VERSION { public static int SDK_INT=35; } }",
    "android/graphics/drawable/ColorDrawable": "public class ColorDrawable { public ColorDrawable(int color) {} }",
    "android/R": """
        public class R {
            public static class id {
                public static final int copy=1, cut=2, paste=3, pasteAsPlainText=4, selectAll=5;
            }
        }""",
    "android/content/ClipboardManager": """
        public class ClipboardManager {
            public ClipData getPrimaryClip() { return new ClipData(); }
        }""",
    "android/content/ClipData": """
        public class ClipData {
            public int getItemCount() { return 1; }
            public ClipData getItemAt(int i) { return this; }
            public CharSequence getText() { return "Canción"; }
        }""",
    "android/content/Context": """
        public class Context {
            public <T> T getSystemService(Class<T> service) {
                if (service == ClipboardManager.class) return service.cast(new ClipboardManager());
                return service.cast(new android.view.inputmethod.InputMethodManager());
            }
        }""",
    "android/text/InputType": """
        public class InputType {
            public static final int TYPE_CLASS_TEXT = 1, TYPE_TEXT_FLAG_NO_SUGGESTIONS = 524288;
        }""",
    "android/view/View": """
        import android.content.Context;
        import android.view.inputmethod.*;
        public abstract class View {
            private final Context context;
            private boolean focused;
            static public final int IMPORTANT_FOR_ACCESSIBILITY_NO = 2;
            public static final int VISIBLE = 0, INVISIBLE = 4;
            private int visibility;
            public void setVisibility(int value) { visibility = value; }
            public int getVisibility() { return visibility; }
            public View(Context context) { this.context = context; }
            public Context getContext() { return context; }
            public void setFocusableInTouchMode(boolean enabled) {}
            public void setImportantForAccessibility(int level) {}
            public boolean hasFocus() { return focused; }
            public boolean requestFocus() { return focused = visibility == VISIBLE; }
            public void clearFocus() { focused = false; }
            public Object getWindowToken() { return this; }
            public abstract boolean onCheckIsTextEditor();
            public abstract InputConnection onCreateInputConnection(EditorInfo info);
        }""",
    "android/view/KeyEvent": """
        public class KeyEvent {
            public static final int ACTION_DOWN=0, ACTION_UP=1, KEYCODE_ENTER=66,
                KEYCODE_NUMPAD_ENTER=160, KEYCODE_DEL=67, KEYCODE_FORWARD_DEL=112;
            private final int action, key;
            public KeyEvent(int action, int key) { this.action=action; this.key=key; }
            public int getKeyCode() { return key; }
            public int getAction() { return action; }
        }""",
    "android/view/inputmethod/InputMethodManager": """
        public class InputMethodManager {
            public void restartInput(Object view) {}
            public void showSoftInput(Object view, int flags) {}
            public void hideSoftInputFromWindow(Object token, int flags) {}
        }""",
    "android/view/inputmethod/EditorInfo": """
        public class EditorInfo {
            public int imeOptions, inputType;
            public static final int IME_ACTION_SEARCH=3, IME_ACTION_DONE=6,
                IME_FLAG_NO_EXTRACT_UI=268435456, IME_FLAG_NO_FULLSCREEN=33554432;
        }""",
    "android/view/inputmethod/InputConnection": """
        public interface InputConnection {
            boolean setComposingText(CharSequence text, int cursor);
            boolean finishComposingText();
            boolean commitText(CharSequence text, int cursor);
            boolean deleteSurroundingText(int before, int after);
            boolean sendKeyEvent(android.view.KeyEvent key);
            boolean performEditorAction(int action);
            boolean performContextMenuAction(int id);
        }""",
    "android/view/inputmethod/BaseInputConnection": """
        public abstract class BaseInputConnection implements InputConnection {
            public BaseInputConnection(Object view, boolean editor) {}
            public boolean performContextMenuAction(int id) { return false; }
            public boolean sendKeyEvent(android.view.KeyEvent key) { return false; }
        }""",
    "android/text/Editable": "public interface Editable extends CharSequence {}",
    "android/text/TextWatcher": """
        public interface TextWatcher {
            void beforeTextChanged(CharSequence s, int start, int count, int after);
            void onTextChanged(CharSequence s, int start, int before, int count);
            void afterTextChanged(Editable s);
        }""",
    "android/graphics/Color": """
        public class Color {
            public static int rgb(int... values) { return 0; }
            public static int argb(int... values) { return 0; }
        }""",
    "android/util/TypedValue": "public class TypedValue { public static int COMPLEX_UNIT_PX=0; }",
    "android/view/Gravity": "public class Gravity { public static int START=1, CENTER_VERTICAL=2; }",
    "android/view/ViewGroup": """
        public class ViewGroup { public static class LayoutParams { public int width, height; } }""",
    "android/widget/EditText": """
        import android.content.Context;
        import android.text.*;
        import android.view.*;
        public class EditText implements Editable {
            protected static final int GONE=8, VISIBLE=0, IMPORTANT_FOR_AUTOFILL_NO=2;
            public interface Action { boolean run(EditText v, int action, KeyEvent event); }
            public Action submit;
            public int selection, requests, writes;
            private Context context;
            private TextWatcher watcher;
            private boolean focused;
            private String text="";
            private final ViewGroup.LayoutParams bounds=new ViewGroup.LayoutParams();
            public EditText(Context c) { context=c; }
            public Context getContext() { return context; }
            public boolean requestFocus() { requests++; return focused=true; }
            public void clearFocus() { focused=false; }
            public boolean hasFocus() { return focused; }
            public Object getWindowToken() { return this; }
            public void post(Runnable r) { r.run(); }
            public void addTextChangedListener(TextWatcher w) { watcher=w; }
            public void setOnEditorActionListener(Action a) { submit=a; }
            public void setText(String s) { writes++; text=s; watcher.afterTextChanged(this); }
            public void setSelection(int i) { selection=i; }
            public String toString() { return text; }
            public int length() { return text.length(); }
            public char charAt(int i) { return text.charAt(i); }
            public CharSequence subSequence(int a,int b) { return text.subSequence(a,b); }
            public ViewGroup.LayoutParams getLayoutParams() { return bounds; }
            public void setLayoutParams(ViewGroup.LayoutParams lp) {}
            public void setVisibility(int i) {}
            public void setSingleLine(boolean b) {}
            public void setSaveEnabled(boolean b) {}
            public void setBackground(Object b) {}
            public void setPadding(int... p) {}
            public void setGravity(int g) {}
            public void setIncludeFontPadding(boolean b) {}
            public void setImportantForAutofill(int i) {}
            public void setImeOptions(int i) {}
            public void setHint(String s) {}
            public void setTextColor(int i) { assert i == 0; }
            public void setHighlightColor(int i) {}
            public void setTextCursorDrawable(android.graphics.drawable.ColorDrawable c) {}
            protected void onSelectionChanged(int a, int b) {}
            public void setHintTextColor(int i) {}
            public void setTextSize(int type, int size) {}
            public void setTranslationX(float x) {}
            public void setTranslationY(float y) {}
        }""",
    "org/json/JSONException": "public class JSONException extends RuntimeException { private static final long serialVersionUID=1; }",
    "org/json/JSONArray": """
        public class JSONArray {
            private final String state;
            public JSONArray(String s) { state=s; }
            public String getString(int i) { return i==0 ? (state.equals("other") ? "2" : "1") : ""; }
            public JSONArray getJSONArray(int i) { return this; }
            public int getInt(int i) { return i==4 ? 15 : state.equals("clipped") ? 0 : 80; }
            public boolean getBoolean(int i) { return state.equals("clear"); }
        }""",
    "app/aerimusic/android/KeyboardTest": r"""
        import android.view.inputmethod.*;
        import android.view.KeyEvent;
        class Distribution { static boolean TV; }
        class AeriActivity {
            static void command(String cmd, long val) { events += cmd + "|"; }
            static String events = "";
            static void edit(int type, String value) { events += type + value + "|"; }
        }
        public class KeyboardTest {
            public static void main(String[] args) {
                Distribution.TV = true;
                Keyboard tv = new Keyboard(new android.content.Context());
                assert !tv.onCheckIsTextEditor() && !tv.requestFocus();
                assert tv.onCreateInputConnection(new EditorInfo()) == null;
                tv.show("search");
                assert tv.hasFocus() && tv.onCheckIsTextEditor();
                InputConnection active = tv.onCreateInputConnection(new EditorInfo());
                assert active.commitText("TV", 1);
                tv.show("0");
                assert !tv.onCheckIsTextEditor() && !tv.requestFocus();
                assert !active.commitText("stale", 1);
                tv.show("search");
                assert tv.hasFocus() && tv.onCreateInputConnection(new EditorInfo()) != null;
                tv.show("0");
                AeriActivity.events = "";
                Distribution.TV = false;
                Keyboard keyboard = new Keyboard(new android.content.Context());
                EditorInfo info = new EditorInfo();
                keyboard.show("search");
                InputConnection first = keyboard.onCreateInputConnection(info);
                assert info.imeOptions == (EditorInfo.IME_ACTION_SEARCH
                    | EditorInfo.IME_FLAG_NO_FULLSCREEN | EditorInfo.IME_FLAG_NO_EXTRACT_UI);
                assert first.setComposingText("Ma", 1);
                assert first.setComposingText("Malu", 1);
                assert first.commitText("Maluma", 1);
                assert first.setComposingText(" Remix", 1);
                assert first.performEditorAction(EditorInfo.IME_ACTION_SEARCH);
                assert first.finishComposingText();
                assert AeriActivity.events.equals("1Ma|1Malu|2Maluma|1 Remix|2 Remix|4|");
                InputConnection next = keyboard.onCreateInputConnection(info);
                assert !first.commitText("stale", 1);
                AeriActivity.events = "";
                assert next.commitText("A", 1);
                assert next.sendKeyEvent(new KeyEvent(0, KeyEvent.KEYCODE_DEL));
                assert next.sendKeyEvent(new KeyEvent(0, KeyEvent.KEYCODE_ENTER));
                assert next.sendKeyEvent(new KeyEvent(1, KeyEvent.KEYCODE_ENTER));
                assert next.commitText("\n", 1);
                assert AeriActivity.events.equals("0A|3|4|4|");
                keyboard.show("0");
                assert !next.performEditorAction(EditorInfo.IME_ACTION_SEARCH);
                keyboard.show("1");
                keyboard.onCreateInputConnection(info);
                assert (info.imeOptions & 255) == EditorInfo.IME_ACTION_DONE;
                keyboard.show("playlist");
                InputConnection list = keyboard.onCreateInputConnection(info);
                assert (info.imeOptions & 255) == EditorInfo.IME_ACTION_SEARCH;
                AeriActivity.events = "";
                assert list.setComposingText("Àlbum", 1);
                keyboard.show("playlist");
                assert list.performContextMenuAction(android.R.id.selectAll);
                assert list.performContextMenuAction(android.R.id.copy);
                assert list.performContextMenuAction(android.R.id.cut);
                assert list.performContextMenuAction(android.R.id.paste);
                assert list.performEditorAction(EditorInfo.IME_ACTION_SEARCH);
                assert AeriActivity.events.equals("1Àlbum|2Àlbum|10|7|8|9Canción|4|");
                keyboard.show("0");
                assert !list.performContextMenuAction(android.R.id.paste);
                AeriActivity.events="";
                PlaylistEditor field = new PlaylistEditor(new android.content.Context());
                field.place("open");
                field.setText("Tú: canción");
                field.setSelection(2);
                field.place("clipped");
                assert field.getLayoutParams().height == 1 && field.hasFocus();
                field.place("visible");
                assert field.getLayoutParams().height == 80 && field.hasFocus();
                assert field.selection == 2 && field.requests == 1 && field.writes == 2;
                assert field.toString().equals("Tú: canción");
                field.place("clear");
                assert field.length() == 0 && field.hasFocus();
                field.place("other");
                field.setText("新曲");
                assert AeriActivity.events.equals("111:Tú: canción|112:新曲|");
                field.onSelectionChanged(0,2);
                assert AeriActivity.events.endsWith("122:0:2|");
                assert field.submit.run(field, EditorInfo.IME_ACTION_SEARCH, null);
                assert !field.hasFocus() && AeriActivity.events.endsWith("keyboard-closed|");
                System.out.println("Playlist editor movement and selection simulation OK");
                System.out.println("Keyboard simulation OK");
            }
        }"""
}


def verify(compiler):
    with TemporaryDirectory() as root:
        sources = [Path(__file__).resolve().parents[1] / "java/app/aerimusic/android/Keyboard.java"]
        sources.append(sources[0].with_name("PlaylistEditor.java"))
        for name, body in stubs.items():
            path = Path(root) / (name + ".java")
            path.parent.mkdir(exist_ok=True, parents=True)
            package = name.rsplit("/", 1)[0].replace("/", ".")
            path.write_text(f"package {package};\n{body}")
            sources.append(path)
        sp.run(compiler + ["-d", root, *sources], check=True)
        sp.run(["java", "-ea", "-cp", root, "app.aerimusic.android.KeyboardTest"], check=True)
