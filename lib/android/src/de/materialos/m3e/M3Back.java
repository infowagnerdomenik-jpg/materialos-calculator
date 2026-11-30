// Predictive Back für m3e-qt: Android meldet die Zurück-Geste nur an Java-Rückrufe.
// Sie reicht die Ereignisse unverändert an die Qt-Brücke weiter (M3Platform); Logik gibt es hier keine.
//
// Angemeldet ist der Rückruf nur, solange die App etwas zu schließen hat (Seite, Menü, Verlauf …);
// sonst gehört die Geste dem System (zurück zum Startbildschirm mit Vorschau).

package de.materialos.m3e;

import android.app.Activity;
import android.os.Build;
import android.window.BackEvent;
import android.window.OnBackAnimationCallback;
import android.window.OnBackInvokedCallback;
import android.window.OnBackInvokedDispatcher;

public final class M3Back {
    private M3Back() {}

    static native void started(boolean left);
    static native void progressed(float progress);
    static native void cancelled();
    static native void invoked();

    private static OnBackInvokedCallback callback;

    /** Android 14+: mit Fortschritt der Geste. */
    private static final class Animated implements OnBackAnimationCallback {
        @Override public void onBackStarted(BackEvent e) { started(e.getSwipeEdge() == BackEvent.EDGE_LEFT); }
        @Override public void onBackProgressed(BackEvent e) { progressed(e.getProgress()); }
        @Override public void onBackCancelled() { cancelled(); }
        @Override public void onBackInvoked() { invoked(); }
    }

    /** Android 13: nur das Auslösen. */
    private static final class Simple implements OnBackInvokedCallback {
        @Override public void onBackInvoked() { invoked(); }
    }

    public static void setEnabled(final Activity activity, final boolean enabled) {
        if (Build.VERSION.SDK_INT < 33 || activity == null) return;
        activity.runOnUiThread(() -> {
            OnBackInvokedDispatcher dispatcher = activity.getOnBackInvokedDispatcher();
            if (enabled && callback == null) {
                callback = Build.VERSION.SDK_INT >= 34 ? new Animated() : new Simple();
                dispatcher.registerOnBackInvokedCallback(OnBackInvokedDispatcher.PRIORITY_DEFAULT, callback);
            } else if (!enabled && callback != null) {
                dispatcher.unregisterOnBackInvokedCallback(callback);
                callback = null;
            }
        });
    }
}
