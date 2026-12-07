Unicode true
Name "Pakua"
OutFile "PakuaSetup.exe"
InstallDir "$PROGRAMFILES64\Pakua"
InstallDirRegKey HKLM "Software\Pakua\Pakua" "InstallDir"
RequestExecutionLevel admin
SetCompressor /SOLID lzma
SetCompressorDictSize 32
ShowInstDetails show
ShowUninstDetails show

; the tag name from the build (v0.1.9), so the installed version is the one
; that was downloaded
!ifndef APPVER
  !define APPVER "0.1.9"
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
!define MUI_FINISHPAGE_RUN_TEXT "Run Pakua"
!define MUI_FINISHPAGE_RUN_FUNCTION LaunchPakua
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Arabic"

!include "StrFunc.nsh"
${StrStr}

; Windows will not let the installer replace a running exe. Without this check
; the copy fails with a file-in-use message, and pressing Ignore leaves the old
; build behind a registry entry that says the new version is installed.
Function .onInit
  check_running:
  nsExec::ExecToStack 'tasklist /FI "IMAGENAME eq pakua.exe" /NH'
  Pop $0
  Pop $1
  ${StrStr} $2 $1 "pakua.exe"
  StrCmp $2 "" not_running
  MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "Pakua is running. Close it, then press Retry." /SD IDCANCEL IDRETRY check_running
  Abort
  not_running:
FunctionEnd

Function LaunchPakua
  ; through explorer, which runs as the logged-in user: the program must not
  ; inherit the installer's admin rights
  Exec '"$WINDIR\explorer.exe" "$INSTDIR\pakua.exe"'
FunctionEnd

Section "Pakua" SecMain
  ; the shortcuts belong to the machine, not to whichever admin approved the
  ; elevation prompt
  SetShellVarContext all

  ; an earlier build installed itself as "Pakua": take its shortcuts
  ; and its registry entries away so there is one program, not two
  Delete "$DESKTOP\Pakua.lnk"
  Delete "$SMPROGRAMS\Pakua\Pakua.lnk"
  Delete "$SMPROGRAMS\Pakua\Uninstall Pakua.lnk"
  RMDir "$SMPROGRAMS\Pakua"
  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pakua"
  DeleteRegKey HKLM "Software\Pakua\Pakua"

  SetOutPath "$INSTDIR"
  SetOverwrite on
  File "pakua.exe"
  ; the helper the browser starts for the add-in (native messaging). Its file
  ; name stays as it is: the browser is pointed at it by the native-host
  ; manifest, which is written at run time from the program's own path.
  File "pakua-host.exe"
  ; the program's own icon, so the shortcuts show it
  File "icon.ico"
  WriteUninstaller "$INSTDIR\uninstall.exe"

  CreateDirectory "$SMPROGRAMS\Pakua"
  CreateShortCut "$SMPROGRAMS\Pakua\Pakua.lnk" "$INSTDIR\pakua.exe" "" "$INSTDIR\icon.ico" 0
  CreateShortCut "$SMPROGRAMS\Pakua\Uninstall Pakua.lnk" "$INSTDIR\uninstall.exe"
  CreateShortCut "$DESKTOP\Pakua.lnk" "$INSTDIR\pakua.exe" "" "$INSTDIR\icon.ico" 0

  WriteRegStr HKLM "Software\Pakua\Pakua" "InstallDir" "$INSTDIR"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pakua" "DisplayName" "Pakua"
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
  Delete "$DESKTOP\Pakua.lnk"
  Delete "$SMPROGRAMS\Pakua\Pakua.lnk"
  Delete "$SMPROGRAMS\Pakua\Uninstall Pakua.lnk"
  RMDir "$SMPROGRAMS\Pakua"
  SetShellVarContext current
  Delete "$DESKTOP\Pakua.lnk"
  Delete "$SMPROGRAMS\Pakua\Pakua.lnk"
  RMDir "$SMPROGRAMS\Pakua"

  Delete "$INSTDIR\pakua.exe"
  Delete "$INSTDIR\pakua-host.exe"
  Delete "$INSTDIR\icon.ico"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pakua"
  DeleteRegKey HKLM "Software\Pakua\Pakua"
SectionEnd
