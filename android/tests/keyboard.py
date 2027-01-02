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
            public View(Context context) { this.context = context; }
            public Context getContext() { return context; }
            public void setFocusableInTouchMode(boolean enabled) {}
            public void setImportantForAccessibility(int level) {}
            public boolean hasFocus() { return focused; }
            public boolean requestFocus() { focused = true; return true; }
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
            public int getUnicodeChar() { return key==29 ? 'a' : 0; }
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
    "android/view/inputmethod/InputConnectionWrapper": """
        public class InputConnectionWrapper implements InputConnection {
            private InputConnection target;
            public InputConnectionWrapper(InputConnection base, boolean mutable) { target=base; }
            public boolean setComposingText(CharSequence text, int cursor) { return target.setComposingText(text,cursor); }
            public boolean finishComposingText() { return target.finishComposingText(); }
            public boolean commitText(CharSequence text, int cursor) { return target.commitText(text,cursor); }
            public boolean deleteSurroundingText(int before, int after) { return target.deleteSurroundingText(before,after); }
            public boolean sendKeyEvent(android.view.KeyEvent key) { return target != null && target.sendKeyEvent(key); }
            public boolean performEditorAction(int action) { return target.performEditorAction(action); }
            public boolean performContextMenuAction(int id) { return target.performContextMenuAction(id); }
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
        import android.view.inputmethod.*;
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
            public Editable getText() { return this; }
            public int getSelectionStart() { return selection; }
            public int getSelectionEnd() { return last; }
            private int last;
            public void setText(String s) {
                writes++; text=s; selection=last=s.length(); watcher.afterTextChanged(this);
            }
            public void setSelection(int i) { setSelection(i,i); }
            public void setSelection(int a, int b) { selection=a; last=b; onSelectionChanged(a,b); }
            public InputConnection onCreateInputConnection(EditorInfo info) {
                return new InputConnectionWrapper(null,false) {
                    private int composing=-1;
                    public boolean setComposingText(CharSequence value,int cursor) {
                        if (composing<0) composing=selection;
                        setText(text.substring(0,composing)+value+text.substring(last));
                        return true;
                    }
                    public boolean commitText(CharSequence value,int cursor) {
                        setComposingText(value,cursor);
                        composing=-1;
                        return true;
                    }
                    public boolean performEditorAction(int action) {
                        return submit.run(EditText.this, action, null);
                    }
                };
            }
            public boolean dispatchKeyEvent(KeyEvent event) {
                if (event.getAction() == KeyEvent.ACTION_DOWN) {
                    int start=selection, end=last;
                    if (event.getUnicodeChar()!=0) {
                        setText(text.substring(0,start)+(char)event.getUnicodeChar()+text.substring(end));
                        return true;
                    }
                    if (start==end) {
                        if (event.getKeyCode()==KeyEvent.KEYCODE_DEL && start>0) start=text.offsetByCodePoints(start,-1);
                        if (event.getKeyCode()==KeyEvent.KEYCODE_FORWARD_DEL && end<text.length()) end=text.offsetByCodePoints(end,1);
                    }
                    text=text.substring(0,start)+text.substring(end);
                    selection=last=start;
                    watcher.afterTextChanged(this);
                }
                return true;
            }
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
            public String getString(int i) {
                if (state.startsWith("s")) return i==0 ? state.split("-")[0] : "";
                return i==0 ? (state.equals("other") ? "2" : "1") : "";
            }
            public JSONArray getJSONArray(int i) { return this; }
            public int getInt(int i) { return i==4 ? 15 : state.endsWith("clipped") ? 0 : 80; }
            public boolean getBoolean(int i) { return state.equals("clear"); }
        }""",
    "app/aerimusic/android/KeyboardTest": r"""
        import android.view.inputmethod.*;
        import android.view.KeyEvent;
        class AeriActivity {
            static void command(String cmd, long val) { events += cmd + "|"; }
            static String events = "";
            static void edit(int type, String value) { events += type + value + "|"; }
        }
        public class KeyboardTest {
            public static void main(String[] args) {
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
                assert AeriActivity.events.endsWith("111:2:2:Tú: canción|");
                InputConnection active = field.onCreateInputConnection(info);
                assert active.sendKeyEvent(new KeyEvent(0,KeyEvent.KEYCODE_DEL));
                assert active.sendKeyEvent(new KeyEvent(1,KeyEvent.KEYCODE_DEL));
                assert AeriActivity.events.endsWith("111:1:1:T: canción|");
                assert active.sendKeyEvent(new KeyEvent(0,KeyEvent.KEYCODE_FORWARD_DEL));
                assert AeriActivity.events.endsWith("111:1:1:T canción|");
                field.setSelection(0,field.length());
                assert active.sendKeyEvent(new KeyEvent(0,KeyEvent.KEYCODE_DEL));
                assert AeriActivity.events.endsWith("111:0:0:|");
                field.setText("Á🎵");
                assert active.sendKeyEvent(new KeyEvent(0,KeyEvent.KEYCODE_DEL));
                assert AeriActivity.events.endsWith("111:1:1:Á|");
                field.place("clear");
                assert AeriActivity.events.endsWith("111:0:0:|");
                assert field.length() == 0 && field.hasFocus();
                field.place("other");
                field.setText("新曲");
                assert !active.sendKeyEvent(new KeyEvent(0,KeyEvent.KEYCODE_DEL));
                assert AeriActivity.events.endsWith("112:2:2:新曲|");
                field.setSelection(0,2);
                assert AeriActivity.events.endsWith("112:0:2:新曲|");
                assert field.submit.run(field, EditorInfo.IME_ACTION_SEARCH, null);
                assert !field.hasFocus() && AeriActivity.events.endsWith("keyboard-closed|");
                System.out.println("Playlist editor movement and selection simulation OK");
                AeriActivity.events="";
                field.place("s9");
                InputConnection main = field.onCreateInputConnection(info);
                assert main.setComposingText("Mu",1);
                assert main.setComposingText("Músi",1);
                assert AeriActivity.events.endsWith("129:4:4:Músi|");
                int requests=field.requests, writes=field.writes;
                field.place("s9-clipped");
                field.place("s9");
                assert field.requests==requests && field.writes==writes && field.hasFocus();
                assert main.commitText("Música",1);
                assert main.commitText(": 🎵",1);
                assert AeriActivity.events.endsWith("129:10:10:Música: 🎵|");
                assert main.sendKeyEvent(new KeyEvent(0,KeyEvent.KEYCODE_DEL));
                assert main.sendKeyEvent(new KeyEvent(0,29));
                assert main.sendKeyEvent(new KeyEvent(1,29));
                assert field.toString().equals("Música: a");
                assert main.performEditorAction(EditorInfo.IME_ACTION_SEARCH);
                assert AeriActivity.events.endsWith("139:9:9:Música: a|");
                field.place("s10");
                assert !main.commitText("late",1) && !main.performEditorAction(3);
                assert !main.setComposingText("late",1) && !main.deleteSurroundingText(1,0);
                InputConnection cleared=field.onCreateInputConnection(info);
                assert cleared.commitText("Sol",1) && cleared.commitText("\n",1);
                assert AeriActivity.events.endsWith("1310:3:3:Sol|");
                field.place("other");
                assert !cleared.commitText("late",1);
                assert AeriActivity.events.endsWith("112:0:0:|");
                field.place("s11");
                InputConnection enter=field.onCreateInputConnection(info);
                assert enter.commitText("Luna",1);
                assert enter.sendKeyEvent(new KeyEvent(0,KeyEvent.KEYCODE_ENTER));
                String submitted=AeriActivity.events;
                assert submitted.endsWith("1311:4:4:Luna|");
                assert enter.sendKeyEvent(new KeyEvent(1,KeyEvent.KEYCODE_ENTER));
                assert AeriActivity.events.equals(submitted);
                field.close();
                assert !enter.commitText("late",1);
                System.out.println("Main search typing, composition, resize, clear and submission simulation OK");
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
