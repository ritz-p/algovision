Unicode true
!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "LogicLib.nsh"
!include "x64.nsh"
!ifndef PAYLOAD
 !error "Set PAYLOAD to the directory with algovision.exe and WebView2Loader.dll"
!endif

Name "algovision"
OutFile "${PAYLOAD}/../algovision-setup-x64.exe"
InstallDir "$LOCALAPPDATA\Programs\algovision"
RequestExecutionLevel user
SetCompressor /SOLID lzma
!define REGKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\algovision"
!define MUI_ICON "../src-tauri/icons/icon.ico"
!define MUI_ABORTWARNING
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\algovision.exe"
!define MUI_FINISHPAGE_RUN_NOTCHECKED
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Japanese"

Var Portable
Function .onInit
 ${IfNot} ${RunningX64}
  MessageBox MB_OK|MB_ICONSTOP "Windows x64 が必要です。" /SD IDOK
  Abort
 ${EndIf}
 ${GetParameters} $0
 ClearErrors
 ${GetOptions} $0 "/PORTABLE" $1
 ${IfNot} ${Errors}
  StrCpy $Portable "yes"
 ${EndIf}
FunctionEnd

Section "algovision"
 SetShellVarContext current
 SetRegView 64
 ; Only upgrade installations created by this package.
 ReadRegStr $0 HKCU "${REGKEY}" "InstallLocation"
 ${If} $0 != "$INSTDIR"
 ${OrIf} $Portable == "yes"
  ${If} ${FileExists} "$INSTDIR\*.*"
   MessageBox MB_OK|MB_ICONSTOP "インストール先は空のフォルダーを指定してください。" /SD IDOK
   SetErrorLevel 2
   Abort
  ${EndIf}
 ${EndIf}
 SetOutPath "$INSTDIR"
 File "${PAYLOAD}/algovision.exe"
 File "${PAYLOAD}/WebView2Loader.dll"
 File "${PAYLOAD}/SYNTAX.md"
 File "${PAYLOAD}/VISUALIZATION.md"
 File "${PAYLOAD}/はじめに.txt"
 ${If} $Portable != "yes"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\algovision.lnk" "$INSTDIR\algovision.exe"
  WriteRegStr HKCU "${REGKEY}" "DisplayName" "algovision"
  WriteRegStr HKCU "${REGKEY}" "DisplayVersion" "0.1.0"
  WriteRegStr HKCU "${REGKEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${REGKEY}" "DisplayIcon" "$INSTDIR\algovision.exe"
  WriteRegStr HKCU "${REGKEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegDWORD HKCU "${REGKEY}" "NoModify" 1
  WriteRegDWORD HKCU "${REGKEY}" "NoRepair" 1
 ${EndIf}
SectionEnd

Section "Uninstall"
 SetShellVarContext current
 SetRegView 64
 ReadRegStr $0 HKCU "${REGKEY}" "InstallLocation"
 ${If} $0 != "$INSTDIR"
  Abort
 ${EndIf}
 ClearErrors
 Delete "$INSTDIR\algovision.exe"
 Delete "$INSTDIR\WebView2Loader.dll"
 ${If} ${Errors}
  MessageBox MB_OK|MB_ICONSTOP "algovision を閉じて再試行してください。" /SD IDOK
  Abort
 ${EndIf}
 Delete "$INSTDIR\はじめに.txt"
 Delete "$INSTDIR\SYNTAX.md"
 Delete "$INSTDIR\VISUALIZATION.md"
 Delete "$INSTDIR\uninstall.exe"
 Delete "$SMPROGRAMS\algovision.lnk"
 DeleteRegKey HKCU "${REGKEY}"
 RMDir "$INSTDIR"
SectionEnd
