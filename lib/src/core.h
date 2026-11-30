// Anbindung des Rust-Kerns m3e-core (C-ABI, siehe m3e/crates/m3e-core/src/ffi.rs) – ohne Fremdbibliothek.
//
// Alles, was die Bibliothek rechnet (Farben, Formen, Federn, Maße, SVG-Pfade) und die Systemfunktionen
// auf Android (Material You, App-Sprache, Datenordner über JNI), kommt von hier.

#pragma once

#include <QColor>
#include <QHash>
#include <QPainterPath>
#include <QString>
#include <QStringList>

#include <cstdint>
#include <vector>

extern "C" {
struct M3eSpring {
    double value;
    double velocity;
    double target;
    double damping;
    double stiffness;
};

int32_t m3e_spring_step(M3eSpring *s, double dt);
void m3e_spring_preset(uint32_t which, double *out);
uint32_t m3e_shape_count();
uint32_t m3e_shape_samples_len();
void m3e_shape_samples(uint32_t index, double *out);
void m3e_shape_outline(const double *a, const double *b, uint32_t n, double t, double cx, double cy, double radius, double rotationDeg, double *out);
void m3e_type_role(uint32_t role, double *out);
void m3e_icon_button_metrics(uint32_t size, double *out);
void m3e_button_metrics(uint32_t size, double *out);
void m3e_elevation(uint32_t level, double *out);
uint32_t m3e_color_roles(uint32_t seed, uint32_t style, uint32_t dark, double contrast, uint8_t *buf, uint32_t cap);
uint32_t m3e_palette_tone(uint32_t seed, uint32_t style, uint32_t palette, double tone);
uint32_t m3e_hct_to_argb(double hue, double chroma, double tone);
void m3e_argb_to_hct(uint32_t argb, double *out);
int32_t m3e_system(uint32_t op, const uint8_t *arg, uint32_t argLen, uint8_t *out, uint32_t cap);
}

namespace m3e {

/// Federvorgaben (Reihenfolge wie `m3e_spring_preset`).
enum class SpringKind { FastSpatial, DefaultSpatial, SlowSpatial, FastEffects, DefaultEffects, SlowEffects };

/// (Dämpfung, Steifigkeit) einer Federvorgabe.
std::pair<double, double> springPreset(SpringKind kind);

/// Schriftrolle 0…14: Größe, Zeilenhöhe, Gewicht, Gewicht betont, Laufweite.
struct TypeRole {
    double size, lineHeight, weight, emphasizedWeight, tracking;
};
TypeRole typeRole(int role);

/// Icon-Button-Maße einer Größe 0 (XS) … 4 (XL).
struct IconButtonMetrics {
    double height, icon, squareRadius, pressedRadius, narrow, standard, wide, outline;
};
IconButtonMetrics iconButtonMetrics(int size);

struct ButtonMetrics {
    double height, pressedRadius, padding, icon, squareRadius, gap, outline;
};
ButtonMetrics buttonMetrics(int size);

/// Elevation 0–5: zwei Schatten (y, Unschärfe, Ausdehnung, Deckkraft).
struct Shadow {
    double y, blur, spread, alpha;
};
std::pair<Shadow, Shadow> elevation(int level);

/// Alle Farbrollen einer Quellfarbe (Spezifikation 2025): Name → Farbe.
QHash<QString, QColor> colorRoles(QRgb seed, int style, bool dark, double contrast);

/// Ton einer tonalen Palette: 0 primär, 1 sekundär, 2 tertiär, 3 neutral, 4 neutral-variant, 5 Fehler.
QColor paletteTone(QRgb seed, int style, int palette, double tone);
QColor hctToColor(double hue, double chroma, double tone);
/// (Farbton, Chroma, Ton).
std::tuple<double, double, double> colorToHct(QRgb argb);


/// Abgetastete Formen der M3E-Formbibliothek.
int shapeCount();
int shapeSamplesLength();
std::vector<double> shapeSamples(int index);
/// Umriss zwischen zwei Formen (t = 0 … 1), Mitte und Radius in Pixeln, Drehung in Grad.
QPainterPath shapeOutline(const std::vector<double> &a, const std::vector<double> &b, double t, double cx, double cy, double radius, double rotation);

/// Systemfunktion `op` (siehe `m3e_system`); leer und `ok == false`, wenn nicht verfügbar.
QString system(int op, const QString &arg = {}, bool *ok = nullptr);

} // namespace m3e
