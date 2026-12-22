package app.aerimusic.android;

import java.util.Arrays;

public class SafeAreaTest {
    private static final int[] ZERO = {0,0,0,0};
    private static int count;

    private static void check(String name, int[] bars, int[] cutout, int[] swipe, int[] mandatory,
                              int tappable, int keyboard, float density, boolean pip, int... expected) {
        int[] result = SafeArea.measure(bars, cutout, swipe, mandatory, tappable, keyboard, density, pip);
        if (!Arrays.equals(result, expected)) throw new AssertionError(name + " " + Arrays.toString(result));
        count++;
    }

    public static void main(String[] args) {
        int[] buttons = {0,72,0,144}, gestures = {64,110,64,90}, bottom = {0,110,0,60};
        int[] island = {0,104,0,0};
        check("three buttons", buttons, ZERO, ZERO, ZERO, 144, 0, 3, false, 0,72,0,144);
        check("API 28", buttons, island, ZERO, ZERO, -1, 0, 3, false, 0,104,0,144);
        check("island and buttons", buttons, island, ZERO, ZERO, 144, 0, 3, false, 0,104,0,144);
        check("gesture navigation", new int[]{0,72,0,48}, island, gestures, bottom, 0, 0, 3, false, 12,104,12,48);
        check("short handle", new int[]{0,72,0,24}, ZERO, gestures, bottom, 0, 0, 3, false, 12,72,12,24);
        check("hidden handle", new int[]{0,72,0,0}, ZERO, gestures, bottom, 0, 0, 3, false, 12,72,12,0);
        check("bottom camera", buttons, new int[]{0,0,0,64}, gestures, bottom, 0, 0, 3, false, 12,72,12,64);
        check("landscape cutout", new int[]{0,64,100,0}, new int[]{90,0,0,0}, ZERO, ZERO, 0, 0, 2, false, 90,64,100,0);
        check("reverse landscape", new int[]{96,64,0,0}, new int[]{0,0,76,0}, ZERO, ZERO, 0, 0, 2, false, 96,64,76,0);
        check("keyboard", buttons, island, gestures, bottom, 0, 725, 3, false, 12,104,12,725);
        check("keyboard API 29", new int[]{0,72,0,725}, ZERO, gestures, bottom, 0, 725, 3, false, 12,72,12,725);
        check("picture in picture", buttons, island, gestures, bottom, 144, 0, 3, true, 0,0,0,0);
        check("tablet taskbar", new int[]{0,48,0,120}, ZERO, gestures, bottom, 120, 0, 2, false, 8,48,8,120);
        check("fullscreen", ZERO, new int[]{120,0,0,0}, ZERO, ZERO, 0, 0, 3, false, 120,0,0,0);
        // Same window, different navigation modes. The top swipe inset is
        // larger than the clock, and should never become a second status bar.
        int[] large = {0,66,0,88}, swipe = {36,96,36,88}, system = {0,96,0,88}, notch = {0,72,0,0};
        check("720x1600 handle", large, notch, swipe, system, 0, 0, 1.83f, false, 7,72,7,29);
        check("720x1600 buttons", large, notch, swipe, system, 88, 0, 1.83f, false, 7,72,7,88);
        check("720x1600 back to handle", large, notch, swipe, system, 0, 0, 1.83f, false, 7,72,7,29);
        System.out.println(count + " Android safe-area cases passed");
    }
}
