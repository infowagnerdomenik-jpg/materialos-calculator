#!/bin/sh
# Sprachen des Windows-Setups: alle App-Sprachen, für die NSIS eine Übersetzung mitbringt (Englisch zuerst =
# Rückfall für die übrigen). Der Name im Startmenü kommt aus den Sprachdateien des Rechners (app.name).
#   tools/nsis-languages.sh <m3e-Ordner>  → NSIS-Include auf die Standardausgabe
LANGS="$1/apps/rechner/sprachen"
name_of() { sed -n 's/^app\.name[[:space:]]*=[[:space:]]*//p' "$1" | head -1 | sed 's/\$/$$/g; s/"/$\\"/g'; }
# App-Sprache → NSIS-Sprache (Varianten ohne eigene NSIS-Übersetzung wie fr-CA oder zh-HK fallen auf die
# Hauptsprache, die schon dabei ist)
MAP="en:English af:Afrikaans ar:Arabic be:Belarusian bg:Bulgarian bs:Bosnian ca:Catalan cs:Czech da:Danish
de:German el:Greek es:Spanish es-419:SpanishInternational et:Estonian eu:Basque fa:Farsi fi:Finnish fr:French
gl:Galician he:Hebrew hi:Hindi hr:Croatian hu:Hungarian hy:Armenian id:Indonesian is:Icelandic it:Italian
ja:Japanese ka:Georgian ko:Korean lt:Lithuanian lv:Latvian mk:Macedonian mn:Mongolian ms:Malay nb:Norwegian
nl:Dutch pl:Polish pt-BR:PortugueseBR pt-PT:Portuguese ro:Romanian ru:Russian sk:Slovak sl:Slovenian
sq:Albanian sr:Serbian sr-Latn:SerbianLatin sv:Swedish th:Thai tr:Turkish uk:Ukrainian uz:Uzbek vi:Vietnamese
zh-CN:SimpChinese zh-TW:TradChinese"
for pair in $MAP; do
    tag=${pair%%:*}; nsis=${pair#*:}
    [ -f "$LANGS/$tag.txt" ] || continue
    echo "!insertmacro MUI_LANGUAGE \"$nsis\""
    echo "LangString APPNAME \${LANG_$(echo "$nsis" | tr '[:lower:]' '[:upper:]')} \"$(name_of "$LANGS/$tag.txt")\""
done
