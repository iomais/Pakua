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

; the tag name from the build (v0.1.2), so the installed version is the one
; that was downloaded
!ifndef APPVER
  !define APPVER "0.1.2"
!endif

!include "MUI2.nsh"
!define MUI_ABORTWARNING
!define MUI_ICON "icon.ico"
!define MUI_UNICON "icon.ico"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES

; the last page offers to start the program, ticked by default
!define MUI_FINISHPAGE_RUN
!define MUI_FINISHPAGE_RUN_TEXT "Run Pakua Download"
!define MUI_FINISHPAGE_RUN_FUNCTION LaunchPakua
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Arabic"

Function LaunchPakua
  ; through explorer, which runs as the logged-in user: the program must not
  ; inherit the installer's admin rights
  Exec '"$WINDIR\explorer.exe" "$INSTDIR\pakua-egui.exe"'
FunctionEnd

Section "Pakua Download" SecMain
  ; the shortcuts belong to the machine, not to whichever admin approved the
  ; elevation prompt
  SetShellVarContext all
  SetOutPath "$INSTDIR"
  File "pakua-egui.exe"
  ; the helper the browser starts for the add-in (native messaging)
  File "pakua-host.exe"
  ; the program's own icon, so the shortcuts show it
  File "icon.ico"
  WriteUninstaller "$INSTDIR\uninstall.exe"

  CreateDirectory "$SMPROGRAMS\Pakua Download"
  CreateShortCut "$SMPROGRAMS\Pakua Download\Pakua Download.lnk" "$INSTDIR\pakua-egui.exe" "" "$INSTDIR\icon.ico" 0
  CreateShortCut "$SMPROGRAMS\Pakua Download\Uninstall Pakua Download.lnk" "$INSTDIR\uninstall.exe"
  CreateShortCut "$DESKTOP\Pakua Download.lnk" "$INSTDIR\pakua-egui.exe" "" "$INSTDIR\icon.ico" 0

  WriteRegStr HKLM "Software\Pakua\Pakua" "InstallDir" "$INSTDIR"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pakua" "DisplayName" "Pakua Download"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pakua" "DisplayVersion" "${APPVER}"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pakua" "Publisher" "Pakua"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pakua" "DisplayIcon" "$INSTDIR\icon.ico"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pakua" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pakua" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pakua" "NoModify" 1
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pakua" "NoRepair" 1
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pakua" "EstimatedSize" 6912
SectionEnd

Section "Uninstall"
  ; both contexts: the desktop link may sit on the public desktop or on the
  ; user's own, depending on how the version that made it was set up
  SetShellVarContext all
  Delete "$DESKTOP\Pakua Download.lnk"
  Delete "$SMPROGRAMS\Pakua Download\Pakua Download.lnk"
  Delete "$SMPROGRAMS\Pakua Download\Uninstall Pakua Download.lnk"
  RMDir "$SMPROGRAMS\Pakua Download"
  SetShellVarContext current
  Delete "$DESKTOP\Pakua Download.lnk"
  Delete "$SMPROGRAMS\Pakua Download\Pakua Download.lnk"
  RMDir "$SMPROGRAMS\Pakua Download"

  Delete "$INSTDIR\pakua-egui.exe"
  Delete "$INSTDIR\pakua-host.exe"
  Delete "$INSTDIR\icon.ico"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pakua"
  DeleteRegKey HKLM "Software\Pakua\Pakua"
SectionEnd
