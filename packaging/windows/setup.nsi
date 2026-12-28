Unicode True
!include "MUI2.nsh"
Name "Vesper VPS"
OutFile "../../Vesper-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\Vesper VPS"
RequestExecutionLevel user
SetCompressor /SOLID lzma
!define MUI_ICON "../../assets/vesper.ico"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "../../LICENSE"
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\vesper-desktop.exe"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
Section
 SetOutPath "$INSTDIR"
 File "../../target/release/vesper-desktop.exe"
 File "../../LICENSE"
 File "../../assets/*-LICENSE"
 WriteUninstaller "$INSTDIR\Uninstall.exe"
 CreateShortcut "$SMPROGRAMS\Vesper VPS.lnk" "$INSTDIR\vesper-desktop.exe"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\VesperVPS" "DisplayName" "Vesper VPS"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\VesperVPS" "UninstallString" '"$INSTDIR\Uninstall.exe"'
SectionEnd
Section "Uninstall"
 Delete "$SMPROGRAMS\Vesper VPS.lnk"
 Delete "$INSTDIR\vesper-desktop.exe"
 Delete "$INSTDIR\LICENSE"
 Delete "$INSTDIR\*-LICENSE"
 Delete "$INSTDIR\Uninstall.exe"
 RMDir "$INSTDIR"
 DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\VesperVPS"
SectionEnd
