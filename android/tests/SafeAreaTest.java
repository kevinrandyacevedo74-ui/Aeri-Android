package app.aerimusic.android;

import java.util.Arrays;

public class SafeAreaTest {
    private static final int[] ZERO = {0,0,0,0};
    private static int count;

    private static void check(String name, int[] bars, int[] cutout, int[] swipe, int[] mandatory,
                              int keyboard, float density, boolean pip, int... expected) {
        int[] result = SafeArea.measure(bars, cutout, swipe, mandatory, keyboard, density, pip);
        if (!Arrays.equals(result, expected)) throw new AssertionError(name + " " + Arrays.toString(result));
        count++;
    }

    public static void main(String[] args) {
        int[] buttons = {0,72,0,144}, gestures = {64,72,64,60}, bottom = {0,0,0,60};
        int[] island = {0,104,0,0};
        check("three buttons", buttons, ZERO, ZERO, ZERO, 0, 3, false, 0,72,0,144);
        check("island and buttons", buttons, island, ZERO, ZERO, 0, 3, false, 0,122,0,144);
        check("gesture navigation", new int[]{0,72,0,48}, island, gestures, bottom, 0, 3, false, 24,122,24,60);
        check("landscape cutout", new int[]{0,64,100,0}, new int[]{90,0,0,0}, ZERO, ZERO, 0, 2, false, 102,64,100,0);
        check("reverse landscape", new int[]{96,64,0,0}, new int[]{0,0,76,0}, ZERO, ZERO, 0, 2, false, 96,64,88,0);
        check("keyboard", buttons, island, gestures, bottom, 725, 3, false, 24,122,24,725);
        check("picture in picture", buttons, island, gestures, bottom, 0, 3, true, 0,0,0,0);
        check("tablet taskbar", new int[]{0,48,0,120}, ZERO, ZERO, ZERO, 0, 2, false, 0,48,0,120);
        check("fullscreen", ZERO, new int[]{120,0,0,0}, ZERO, ZERO, 0, 3, false, 138,0,0,0);
        System.out.println(count + " Android safe-area cases passed");
    }
}
