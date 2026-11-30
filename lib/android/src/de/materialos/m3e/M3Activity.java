// Activity der m3e-qt-Apps: Theme der App behalten, Startbild sofort zeigen.
//
// * Ohne eigenes Theme setzt Qt beim Start sein Standard-Theme und ersetzt damit das der App. Deshalb hier
//   NormalTheme. Dessen Fensterhintergrund ist das Startbild (Farbe + Icon, res/drawable/launch_background):
//   So steht das Icon ab dem ersten Bild des Fensters da, noch bevor Qt geladen ist.
// * Danach übernimmt Qts Startbild (Manifest: android.app.splash_screen_drawable) und schließlich das
//   Startbild der App (M3Splash), das wie Android ausblendet. splashDone() setzt den Fensterhintergrund
//   wieder auf die reine Farbe.

package de.materialos.m3e;

import android.graphics.drawable.Drawable;
import android.graphics.drawable.LayerDrawable;
import android.os.Bundle;

import org.qtproject.qt.android.bindings.QtActivity;

public class M3Activity extends QtActivity {
    private static volatile M3Activity current;

    @Override
    public void onCreate(Bundle savedInstanceState) {
        int theme = getResources().getIdentifier("NormalTheme", "style", getPackageName());
        if (theme != 0) setTheme(theme);
        super.onCreate(savedInstanceState);
        current = this;
    }

    @Override
    protected void onDestroy() {
        if (current == this) current = null;
        super.onDestroy();
    }

    /** Startbild ist weg: Fensterhintergrund nur noch die Farbe (unterste Ebene des Startbilds). */
    public static void splashDone() {
        final M3Activity activity = current;
        if (activity == null) return;
        activity.runOnUiThread(() -> {
            Drawable background = activity.getWindow().getDecorView().getBackground();
            if (background instanceof LayerDrawable && ((LayerDrawable) background).getNumberOfLayers() > 0)
                activity.getWindow().setBackgroundDrawable(((LayerDrawable) background).getDrawable(0));
        });
    }
}
