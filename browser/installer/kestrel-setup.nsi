!include "MUI2.nsh"

Unicode True

!ifndef VERSION
  !define VERSION "0.2.0-beta.1"
!endif

!ifndef STAGING_DIR
  !define STAGING_DIR "..\..\dist\kestrel-browser-v${VERSION}"
!endif

!ifndef OUTFILE
  !define OUTFILE "..\..\kestrel-browser-windows-x64-v${VERSION}-setup.exe"
!endif

Name "Kestrel Browser ${VERSION}"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\Programs\Kestrel Browser"
InstallDirRegKey HKCU "Software\KestrelBrowser" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma

!define MUI_ABORTWARNING
!define MUI_ICON "..\assets\kestrel.ico"
!define MUI_UNICON "..\assets\kestrel.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\kestrel-browser.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Launch Kestrel Browser"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Section "Kestrel Browser" SecMain
  SetOutPath "$INSTDIR"
  File /r "${STAGING_DIR}\*.*"

  WriteRegStr HKCU "Software\KestrelBrowser" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\KestrelBrowser" "Version" "${VERSION}"

  WriteUninstaller "$INSTDIR\Uninstall.exe"

  CreateDirectory "$SMPROGRAMS\Kestrel Browser"
  CreateShortcut "$SMPROGRAMS\Kestrel Browser\Kestrel Browser.lnk" "$INSTDIR\kestrel-browser.exe" "" "$INSTDIR\kestrel-browser.exe" 0
  CreateShortcut "$SMPROGRAMS\Kestrel Browser\Uninstall Kestrel Browser.lnk" "$INSTDIR\Uninstall.exe" "" "$INSTDIR\Uninstall.exe" 0
  CreateShortcut "$DESKTOP\Kestrel Browser.lnk" "$INSTDIR\kestrel-browser.exe" "" "$INSTDIR\kestrel-browser.exe" 0

  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\KestrelBrowser" "DisplayName" "Kestrel Browser"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\KestrelBrowser" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\KestrelBrowser" "Publisher" "Kestrel Browser Contributors"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\KestrelBrowser" "DisplayIcon" "$INSTDIR\kestrel-browser.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\KestrelBrowser" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\KestrelBrowser" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\KestrelBrowser" "NoRepair" 1
SectionEnd

Section "Uninstall"
  Delete "$DESKTOP\Kestrel Browser.lnk"
  RMDir /r "$SMPROGRAMS\Kestrel Browser"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\KestrelBrowser"
  DeleteRegKey HKCU "Software\KestrelBrowser"
  RMDir /r "$INSTDIR"
SectionEnd
