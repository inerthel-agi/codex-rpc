; Per-user installer for Codex RPC. scripts/build.js runs it as:
;   makensis /DVERSION=x.y.z /DSOURCE=<built exe> /DOUTFILE=<setup exe> installer/windows.nsi
; Install folder, Start menu shortcut and uninstall key match the ones in
; Tauri 2's NSIS template (currentUser mode), so it upgrades those installs in place.
Unicode true
ManifestDPIAware true
RequestExecutionLevel user
SetCompressor /SOLID lzma

!include "MUI2.nsh"

!define PRODUCT "Codex RPC"
!define EXE "codex-rich-presence.exe"
!define APP_ID "io.github.inerthel-agi.codex-rich-presence"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT}"
!define NOTIFY_KEY "Software\Classes\AppUserModelId\${APP_ID}"

Name "${PRODUCT}"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\${PRODUCT}"
InstallDirRegKey HKCU "${UNINSTALL_KEY}" "InstallLocation"
; VIProductVersion takes X.Y.Z.W only: drop any pre-release suffix such as -beta.1.
!searchparse "${VERSION}-" "" VI_VERSION "-"
VIProductVersion "${VI_VERSION}.0"
VIAddVersionKey "ProductName" "${PRODUCT}"
VIAddVersionKey "FileDescription" "${PRODUCT} installer"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "Inerthel, MIT license"

!define MUI_ICON "..\assets\app.ico"
!define MUI_UNICON "..\assets\app.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\${EXE}"
!define MUI_FINISHPAGE_RUN_PARAMETERS "--settings"

!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

; The running app keeps its executable locked.
!macro StopApp
  nsExec::Exec '"$SYSDIR\taskkill.exe" /F /IM "${EXE}"'
  Pop $0
  Sleep 500
!macroend

Section "Install"
  !insertmacro StopApp
  ; Web view caches of the Tauri builds (0.5.1 and older); nothing reads them any more.
  RMDir /r "$LOCALAPPDATA\${APP_ID}\EBWebView"
  RMDir "$LOCALAPPDATA\${APP_ID}"
  RMDir /r "$LOCALAPPDATA\eu.stealthylabs.codex-rich-presence\EBWebView"
  RMDir "$LOCALAPPDATA\eu.stealthylabs.codex-rich-presence"
  SetOutPath "$INSTDIR"
  File "/oname=${EXE}" "${SOURCE}"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\${PRODUCT}.lnk" "$INSTDIR\${EXE}" "--settings"
  ; Lets Windows attribute the app's notifications to it.
  WriteRegStr HKCU "${NOTIFY_KEY}" "DisplayName" "${PRODUCT}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${PRODUCT}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "Inerthel"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\${EXE}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
  ; Values and keys left by the Tauri builds (0.5.1 and older).
  DeleteRegValue HKCU "${UNINSTALL_KEY}" "EstimatedSize"
  DeleteRegValue HKCU "${UNINSTALL_KEY}" "MainBinaryName"
  DeleteRegKey HKCU "Software\github\Codex RPC"
  DeleteRegKey /ifempty HKCU "Software\github"
  ; Start with Windows points at the folder this install uses.
  ReadRegStr $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "CodexRichPresence"
  StrCmp $0 "" +2 0
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "CodexRichPresence" '"$INSTDIR\${EXE}"'
SectionEnd

; Settings and usage history in %LOCALAPPDATA%\codex-rich-presence are kept.
Section "Uninstall"
  !insertmacro StopApp
  ; A running app can hold the exe for a moment after taskkill.
  StrCpy $0 0
retry:
  Delete "$INSTDIR\${EXE}"
  IfFileExists "$INSTDIR\${EXE}" 0 removed
  IntOp $0 $0 + 1
  Sleep 500
  IntCmp $0 5 0 retry 0
  ; Keep uninstall.exe and the uninstall key, so the uninstall can run again.
  IfSilent +2 0
  MessageBox MB_OK|MB_ICONEXCLAMATION "${PRODUCT} is still running and could not be removed. Close it, then run the uninstaller again."
  Abort
removed:
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${PRODUCT}.lnk"
  ; The Tauri installers could also leave a desktop shortcut.
  Delete "$DESKTOP\${PRODUCT}.lnk"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "CodexRichPresence"
  DeleteRegKey HKCU "${NOTIFY_KEY}"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
SectionEnd
