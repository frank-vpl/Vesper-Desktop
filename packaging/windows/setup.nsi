Unicode True
!ifndef ROOT
  !define ROOT "..\.."
!endif
!define VERSION "0.2.0"
!include MUI2.nsh
!include x64.nsh
Name "Vesper VPS"
OutFile "${ROOT}\Vesper-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\Vesper VPS"
RequestExecutionLevel user
SetCompressor /SOLID lzma
SetCompressorDictSize 16
Icon "${ROOT}\assets\vesper.ico"
UninstallIcon "${ROOT}\assets\vesper.ico"
BrandingText "Vesper VPS by Hossein Pira"
VIProductVersion "${VERSION}.0"
VIAddVersionKey /LANG=1033 "ProductName" "Vesper VPS"
VIAddVersionKey /LANG=1033 "CompanyName" "Hossein Pira"
VIAddVersionKey /LANG=1033 "FileDescription" "Vesper VPS Setup by Hossein Pira"
VIAddVersionKey /LANG=1033 "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=1033 "LegalCopyright" "Copyright Hossein Pira"
!define MUI_ABORTWARNING
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${ROOT}\LICENSE"
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\vesper-desktop.exe"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Farsi"
Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "Vesper VPS requires 64-bit Windows."
    Abort
  ${EndIf}
  !insertmacro MUI_LANGDLL_DISPLAY
FunctionEnd
Section "Vesper VPS" SecMain
  SectionIn RO
  SetOutPath "$INSTDIR"
  File "${ROOT}\target\release\vesper-desktop.exe"
  File "${ROOT}\LICENSE"
  File "${ROOT}\assets\*-LICENSE"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Vesper VPS.lnk" "$INSTDIR\vesper-desktop.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\VesperVPS" "DisplayName" "Vesper VPS"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\VesperVPS" "Publisher" "Hossein Pira"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\VesperVPS" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\VesperVPS" "DisplayIcon" "$INSTDIR\vesper-desktop.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\VesperVPS" "UninstallString" '"$INSTDIR\Uninstall.exe"'
SectionEnd
Section "Create desktop shortcut" SecDesktop
  CreateShortcut "$DESKTOP\Vesper VPS.lnk" "$INSTDIR\vesper-desktop.exe"
SectionEnd
!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SecMain} "Install Vesper VPS and a Start menu shortcut."
  !insertmacro MUI_DESCRIPTION_TEXT ${SecDesktop} "Create a shortcut on the desktop."
!insertmacro MUI_FUNCTION_DESCRIPTION_END
Section "Uninstall"
  Delete "$DESKTOP\Vesper VPS.lnk"
  Delete "$SMPROGRAMS\Vesper VPS.lnk"
  Delete "$INSTDIR\vesper-desktop.exe"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\*-LICENSE"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\VesperVPS"
SectionEnd
