#include "layout.h"

#include <cstdint>

extern "C" {
/// gleiche Felder und Reihenfolge wie `layout::Page` in Rust
struct PageC {
    uint32_t mode;
    double rowHeight, windowHeight, contentWidth, expandRowHeight, keypadHeight, fiveRows, eightRows, compactRow;
    uint32_t canScientific;
    double keysHeight, cardTop, closedCardHeight;
    uint32_t roomy;
    double handleSize, displayRoom;
};
void rechner_page_layout(double width, double height, PageC *out);
double rechner_layout_constant(uint32_t index);
}

double RechnerLayout::constant(unsigned index)
{
    return rechner_layout_constant(index);
}

QVariantMap RechnerLayout::of(double width, double height) const
{
    PageC p{};
    rechner_page_layout(width, height, &p);
    return {{QStringLiteral("mode"), int(p.mode)},
            {QStringLiteral("rowHeight"), p.rowHeight},
            {QStringLiteral("windowHeight"), p.windowHeight},
            {QStringLiteral("contentWidth"), p.contentWidth},
            {QStringLiteral("expandRowHeight"), p.expandRowHeight},
            {QStringLiteral("keypadHeight"), p.keypadHeight},
            {QStringLiteral("fiveRows"), p.fiveRows},
            {QStringLiteral("eightRows"), p.eightRows},
            {QStringLiteral("compactRow"), p.compactRow},
            {QStringLiteral("canScientific"), p.canScientific != 0},
            {QStringLiteral("keysHeight"), p.keysHeight},
            {QStringLiteral("cardTop"), p.cardTop},
            {QStringLiteral("closedCardHeight"), p.closedCardHeight},
            {QStringLiteral("roomy"), p.roomy != 0},
            {QStringLiteral("handleSize"), p.handleSize},
            {QStringLiteral("displayRoom"), p.displayRoom}};
}
