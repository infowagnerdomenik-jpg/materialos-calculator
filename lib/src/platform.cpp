#include "platform.h"

#include "core.h"
#include "rust.h"

#include <QClipboard>
#include <QDir>
#include <QGuiApplication>
#include <QMetaObject>
#include <QQmlEngine>
#include <QScreen>
#include <QWindow>

#ifdef Q_OS_WIN
#include <dwmapi.h>
#endif

#if defined(Q_OS_LINUX) && !defined(Q_OS_ANDROID)
#include <QtGui/qpa/qplatformwindow_p.h>
#include <dlfcn.h>
#endif

#ifdef Q_OS_ANDROID
#include <QCoreApplication>
#include <QJniEnvironment>
#include <QJniObject>
#endif

extern "C" int64_t m3e_data_dir(uint8_t *buf, uint32_t cap);
extern "C" uint32_t m3e_window_tiled(uint32_t maximized, int32_t tiling, const int32_t *window, const int32_t *area);

namespace {

#ifdef Q_OS_ANDROID
// View.performHapticFeedback-Konstanten (wie Flutter: leicht = VIRTUAL_KEY, mittel = KEYBOARD_TAP, Auswahl = CLOCK_TICK)
constexpr jint kVirtualKey = 1;
constexpr jint kKeyboardTap = 3;
constexpr jint kClockTick = 4;

QJniObject activity()
{
    return QJniObject(QNativeInterface::QAndroidApplication::context());
}

int sdk()
{
    return QNativeInterface::QAndroidApplication::sdkVersion();
}

/// Läuft auf dem Android-UI-Thread (Fenster und Views dürfen nur dort angefasst werden).
void onUiThread(std::function<void()> f)
{
    QNativeInterface::QAndroidApplication::runOnAndroidMainThread([f = std::move(f)] { f(); });
}

// Rückrufe aus de.materialos.m3e.M3Back (laufen auf dem Android-UI-Thread → in den Qt-Thread reichen)
void JNICALL jniBackStarted(JNIEnv *, jclass, jboolean left)
{
    QMetaObject::invokeMethod(M3Platform::instance(), [left] { emit M3Platform::instance()->backStarted(left); }, Qt::QueuedConnection);
}

void JNICALL jniBackProgressed(JNIEnv *, jclass, jfloat progress)
{
    QMetaObject::invokeMethod(M3Platform::instance(), [progress] { emit M3Platform::instance()->backProgressed(progress); }, Qt::QueuedConnection);
}

void JNICALL jniBackCancelled(JNIEnv *, jclass)
{
    QMetaObject::invokeMethod(M3Platform::instance(), [] { emit M3Platform::instance()->backCancelled(); }, Qt::QueuedConnection);
}

void JNICALL jniBackInvoked(JNIEnv *, jclass)
{
    QMetaObject::invokeMethod(M3Platform::instance(), [] { emit M3Platform::instance()->backInvoked(); }, Qt::QueuedConnection);
}
#endif

} // namespace

M3Platform::M3Platform(QObject *parent)
    : QObject(parent)
{
    registerNatives();
}

M3Platform *M3Platform::instance()
{
    static M3Platform *platform = new M3Platform(qApp);
    return platform;
}

M3Platform *M3Platform::create(QQmlEngine *, QJSEngine *)
{
    auto *p = instance();
    QQmlEngine::setObjectOwnership(p, QQmlEngine::CppOwnership);
    return p;
}

bool M3Platform::android() const
{
#ifdef Q_OS_ANDROID
    return true;
#else
    return false;
#endif
}

QString M3Platform::dataDir()
{
#ifdef Q_OS_ANDROID
    bool ok = false;
    const QString path = m3e::system(4, {}, &ok);
    if (ok && !path.isEmpty())
        return path;
#endif
    // PC: Rust wählt den Ordner (native/src/m3e/settings.rs, `data_dir`: Windows %APPDATA%\m3e, Linux
    // $XDG_DATA_HOME/m3e – im Flatpak der eigene Ordner der App – bzw. ~/.local/share/m3e)
    return rust::readText([](uint8_t *buf, uint32_t cap) { return m3e_data_dir(buf, cap); });
}

void M3Platform::haptic(Haptic kind)
{
#ifdef Q_OS_ANDROID
    if (kind == None)
        return;
    const jint constant = kind == Light ? kVirtualKey : (kind == Medium ? kKeyboardTap : kClockTick);
    onUiThread([constant] {
        QJniObject window = activity().callObjectMethod("getWindow", "()Landroid/view/Window;");
        if (!window.isValid())
            return;
        QJniObject view = window.callObjectMethod("getDecorView", "()Landroid/view/View;");
        if (view.isValid())
            view.callMethod<jboolean>("performHapticFeedback", "(I)Z", constant);
    });
#else
    Q_UNUSED(kind)
#endif
}

void M3Platform::copy(const QString &text)
{
    QGuiApplication::clipboard()->setText(text);
}

QString M3Platform::clipboardText() const
{
    return QGuiApplication::clipboard()->text();
}

void M3Platform::prepareFramelessWindow(QWindow *window) const
{
#ifdef Q_OS_WIN
    if (!window)
        return;
    const auto hwnd = reinterpret_cast<HWND>(window->winId());
    const DWORD noRounding = 1;          // DWMWCP_DONOTROUND
    DwmSetWindowAttribute(hwnd, 33, &noRounding, sizeof noRounding);   // DWMWA_WINDOW_CORNER_PREFERENCE
    const COLORREF noBorder = 0xFFFFFFFE;  // DWMWA_COLOR_NONE
    DwmSetWindowAttribute(hwnd, 34, &noBorder, sizeof noBorder);       // DWMWA_BORDER_COLOR
#else
    Q_UNUSED(window)
#endif
}

bool M3Platform::windowTiled(QWindow *window) const
{
    if (!window || !window->screen())
        return false;
    const bool maximized = window->visibility() == QWindow::Maximized || window->visibility() == QWindow::FullScreen;
    // Wayland verrät dem Fenster seine Lage nicht, KWin meldet aber „angedockt“ (xdg-toplevel tiled_*). Qt hält
    // das in QWaylandWindow::toplevelWindowTilingStates() (Qt-intern, zur Laufzeit nachgeschlagen). Ob das
    // „angedockt“ heißt, entscheidet Rust (native/src/m3e/window.rs) – mit Meldung oder anhand der Lage.
    int32_t tiling = -1;
#if defined(Q_OS_LINUX) && !defined(Q_OS_ANDROID)
    if (auto *wl = window->nativeInterface<QNativeInterface::Private::QWaylandWindow>()) {
        using Tiling = int (*)(const void *);
        static const auto read = [] {
            void *lib = dlopen("libQt6WaylandClient.so.6", RTLD_NOW | RTLD_NOLOAD);
            return reinterpret_cast<Tiling>(
                lib ? dlsym(lib, "_ZNK15QtWaylandClient14QWaylandWindow26toplevelWindowTilingStatesEv") : nullptr);
        }();
        tiling = read ? read(wl) : 0;
    }
#endif
    const QRect g = window->frameGeometry(), a = window->screen()->availableGeometry();
    const int32_t win[4] = {g.left(), g.top(), g.right(), g.bottom()}, area[4] = {a.left(), a.top(), a.right(), a.bottom()};
    return m3e_window_tiled(maximized ? 1 : 0, tiling, win, area) != 0;
}

void M3Platform::setSystemBars(bool dark)
{
#ifdef Q_OS_ANDROID
    onUiThread([dark] {
        QJniObject window = activity().callObjectMethod("getWindow", "()Landroid/view/Window;");
        if (!window.isValid())
            return;
        window.callMethod<void>("setStatusBarColor", "(I)V", jint(0));
        window.callMethod<void>("setNavigationBarColor", "(I)V", jint(0));
        if (sdk() >= 29) {
            window.callMethod<void>("setNavigationBarContrastEnforced", "(Z)V", jboolean(false));
            window.callMethod<void>("setStatusBarContrastEnforced", "(Z)V", jboolean(false));
        }
        if (sdk() >= 30) {
            // WindowInsetsController: APPEARANCE_LIGHT_STATUS_BARS (8) | APPEARANCE_LIGHT_NAVIGATION_BARS (16)
            QJniObject controller = window.callObjectMethod("getInsetsController", "()Landroid/view/WindowInsetsController;");
            if (controller.isValid())
                controller.callMethod<void>("setSystemBarsAppearance", "(II)V", jint(dark ? 0 : 8 | 16), jint(8 | 16));
        } else {
            // View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR (0x2000) | SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR (0x10)
            QJniObject view = window.callObjectMethod("getDecorView", "()Landroid/view/View;");
            if (!view.isValid())
                return;
            jint flags = view.callMethod<jint>("getSystemUiVisibility", "()I");
            flags = dark ? (flags & ~(0x2000 | 0x10)) : (flags | 0x2000 | 0x10);
            view.callMethod<void>("setSystemUiVisibility", "(I)V", flags);
        }
    });
#else
    Q_UNUSED(dark)
#endif
}

void M3Platform::setBackEnabled(bool enabled)
{
    if (enabled == m_backEnabled)
        return;
    m_backEnabled = enabled;
    emit backEnabledChanged();
#ifdef Q_OS_ANDROID
    // ab Android 13 kommt Zurück nur noch über einen angemeldeten Rückruf (Predictive Back)
    if (sdk() >= 33) {
        QJniObject::callStaticMethod<void>("de/materialos/m3e/M3Back", "setEnabled", "(Landroid/app/Activity;Z)V",
                                           activity().object(), jboolean(enabled));
    }
#endif
}

void M3Platform::firstFrameShown()
{
#ifdef Q_OS_ANDROID
    // Startbild aus dem Manifest (android.app.splash_screen_sticky) sofort weg: das gleich aussehende
    // Startbild der App (M3Splash) liegt schon darunter und blendet selbst aus. Fensterhintergrund wieder
    // ohne Icon (hinter der App nur die Farbe).
    QNativeInterface::QAndroidApplication::hideSplashScreen(0);
    QJniObject::callStaticMethod<void>("de/materialos/m3e/M3Activity", "splashDone", "()V");
#endif
}

void M3Platform::registerNatives()
{
#ifdef Q_OS_ANDROID
    const JNINativeMethod methods[] = {
        {"started", "(Z)V", reinterpret_cast<void *>(jniBackStarted)},
        {"progressed", "(F)V", reinterpret_cast<void *>(jniBackProgressed)},
        {"cancelled", "()V", reinterpret_cast<void *>(jniBackCancelled)},
        {"invoked", "()V", reinterpret_cast<void *>(jniBackInvoked)},
    };
    QJniEnvironment env;
    env.registerNativeMethods("de/materialos/m3e/M3Back", methods, 4);
#endif
}
