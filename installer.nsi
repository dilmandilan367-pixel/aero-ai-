Unicode true
!include "MUI2.nsh"
!define APPNAME "AERO AI"
!define VERSION "0.3.0"
Name "${APPNAME}"
OutFile "dist\AERO-AI-${VERSION}-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\AERO AI"
InstallDirRegKey HKCU "Software\AERO AI" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma
!define MUI_ICON "assets\aero.ico"
!define MUI_UNICON "assets\aero.ico"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\aero-ai.exe"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
Section "AERO AI" SEC_MAIN
  SetOutPath "$INSTDIR"
  File "target\release\aero-ai.exe"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "Software\AERO AI" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AERO AI" "DisplayName" "${APPNAME}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AERO AI" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AERO AI" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  CreateDirectory "$SMPROGRAMS\AERO AI"
  CreateShortcut "$SMPROGRAMS\AERO AI\AERO AI.lnk" "$INSTDIR\aero-ai.exe"
SectionEnd
Section "Uninstall"
  Delete "$SMPROGRAMS\AERO AI\AERO AI.lnk"
  RMDir "$SMPROGRAMS\AERO AI"
  Delete "$INSTDIR\aero-ai.exe"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "Software\AERO AI"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AERO AI"
SectionEnd
