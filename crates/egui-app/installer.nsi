Unicode true
Name "Pakua Download"
OutFile "PakuaSetup.exe"
InstallDir "$PROGRAMFILES64\Pakua Download"
InstallDirRegKey HKLM "Software\Pakua\Pakua" "InstallDir"
RequestExecutionLevel admin
SetCompressor /SOLID lzma
SetCompressorDictSize 32
ShowInstDetails show
ShowUninstDetails show

!include "MUI2.nsh"
!define MUI_ABORTWARNING
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Arabic"

Section "Pakua Download" SecMain
  SetOutPath "$INSTDIR"
  File "pakua-egui.exe"
  ; the helper the browser starts for the add-in (native messaging)
  File "pakua-host.exe"
  WriteUninstaller "$INSTDIR\uninstall.exe"

  CreateDirectory "$SMPROGRAMS\Pakua Download"
  CreateShortCut "$SMPROGRAMS\Pakua Download\Pakua Download.lnk" "$INSTDIR\pakua-egui.exe"
  CreateShortCut "$SMPROGRAMS\Pakua Download\Uninstall Pakua Download.lnk" "$INSTDIR\uninstall.exe"
  CreateShortCut "$DESKTOP\Pakua Download.lnk" "$INSTDIR\pakua-egui.exe"

  WriteRegStr HKLM "Software\Pakua\Pakua" "InstallDir" "$INSTDIR"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pakua" "DisplayName" "Pakua Download"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pakua" "DisplayVersion" "0.1.0"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pakua" "Publisher" "Pakua"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pakua" "DisplayIcon" "$INSTDIR\pakua-egui.exe"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pakua" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pakua" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pakua" "NoModify" 1
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pakua" "NoRepair" 1
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pakua" "EstimatedSize" 6912
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\pakua-egui.exe"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$DESKTOP\Pakua Download.lnk"
  Delete "$SMPROGRAMS\Pakua Download\Pakua Download.lnk"
  Delete "$SMPROGRAMS\Pakua Download\Uninstall Pakua Download.lnk"
  RMDir "$SMPROGRAMS\Pakua Download"
  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pakua"
  DeleteRegKey HKLM "Software\Pakua\Pakua"
SectionEnd
