; MaterialOS Rechner – Windows-Setup (NSIS). Installiert nur für den eigenen Benutzer, ohne Administratorrechte,
; legt einen Startmenü-Eintrag an und legt die Rechner-Taste der Tastatur auf diesen Rechner (beim
; Deinstallieren wieder frei). Bau: tools/build-windows.sh (übergibt VERSION, SRC, ICON, OUTFILE).

Unicode true
!include "MUI2.nsh"

!define APPID "de.materialos.qt.Calculator"
!define UNINSTKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPID}"
; Rechner-Taste: Windows startet, was hier steht (AppKey 18 = Rechner)
!define APPKEY "Software\Microsoft\Windows\CurrentVersion\Explorer\AppKey\18"

Name "MaterialOS $(APPNAME)"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\Programs\MaterialOS Rechner"
RequestExecutionLevel user
SetCompressor /SOLID lzma
BrandingText "MaterialOS"

!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"
!define MUI_FINISHPAGE_RUN "$INSTDIR\rechner.exe"
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
; alle App-Sprachen mit NSIS-Übersetzung, Name im Startmenü je Sprache (erzeugt von tools/nsis-languages.sh);
; das Setup nimmt von selbst die Sprache von Windows, sonst Englisch
!include "${LANGUAGES}"

VIProductVersion "${VERSION}.0"
VIAddVersionKey /LANG=${LANG_ENGLISH} "ProductName" "MaterialOS Calculator"
VIAddVersionKey /LANG=${LANG_ENGLISH} "FileDescription" "MaterialOS Calculator"
VIAddVersionKey /LANG=${LANG_ENGLISH} "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=${LANG_ENGLISH} "ProductVersion" "${VERSION}"
VIAddVersionKey /LANG=${LANG_ENGLISH} "CompanyName" "MaterialOS"
VIAddVersionKey /LANG=${LANG_ENGLISH} "LegalCopyright" "MIT"

Section "Install"
  SetOutPath "$INSTDIR"
  RMDir /r "$INSTDIR\qml"
  RMDir /r "$INSTDIR\plugins"
  File /r "${SRC}\*.*"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  ; alte Verknüpfung (andere Sprache) entfernen, neue im Namen der Sprache anlegen und merken
  ReadRegStr $0 HKCU "${UNINSTKEY}" "Shortcut"
  StrCmp $0 "" +2
    Delete "$0"
  CreateShortCut "$SMPROGRAMS\$(APPNAME).lnk" "$INSTDIR\rechner.exe" "" "$INSTDIR\rechner.exe" 0
  WriteRegStr HKCU "${UNINSTKEY}" "Shortcut" "$SMPROGRAMS\$(APPNAME).lnk"
  ; Rechner-Taste
  WriteRegStr HKCU "${APPKEY}" "ShellExecute" '"$INSTDIR\rechner.exe"'
  ; Apps & Features
  WriteRegStr HKCU "${UNINSTKEY}" "DisplayName" "$(APPNAME) (MaterialOS)"
  WriteRegStr HKCU "${UNINSTKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTKEY}" "Publisher" "MaterialOS"
  WriteRegStr HKCU "${UNINSTKEY}" "DisplayIcon" "$INSTDIR\rechner.exe"
  WriteRegStr HKCU "${UNINSTKEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTKEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegDWORD HKCU "${UNINSTKEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTKEY}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  ; Rechner-Taste nur freigeben, wenn sie noch auf diesen Rechner zeigt (dann öffnet sie wieder den Windows-Rechner)
  ReadRegStr $0 HKCU "${APPKEY}" "ShellExecute"
  StrCmp $0 '"$INSTDIR\rechner.exe"' 0 +2
    DeleteRegKey HKCU "${APPKEY}"
  ReadRegStr $0 HKCU "${UNINSTKEY}" "Shortcut"
  StrCmp $0 "" +2
    Delete "$0"
  DeleteRegKey HKCU "${UNINSTKEY}"
  RMDir /r "$INSTDIR"
SectionEnd
