; MusiQ Windows installer: per-user, no administrator rights.
; Build: pwsh packaging/windows/build.ps1
Unicode true
!include "MUI2.nsh"
!include "FileFunc.nsh"

!ifndef VERSION
  !error "VERSION is not set (build with build.ps1)"
!endif

Name "MusiQ"
OutFile "${OUTDIR}\MusiQ-windows-x64-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\MusiQ"
InstallDirRegKey HKCU "Software\MusiQ" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma

!define UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\MusiQ"
!define MUI_ICON "..\icons\musiq.ico"
!define MUI_UNICON "..\icons\musiq.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\musiq.exe"

!define CLASSES "Software\Classes"
!define PROGID "MusiQ.Audio"

; Adds to / removes from the "Open with" list. The default player is not changed.
!macro OpenWith EXT
  WriteRegStr HKCU "${CLASSES}\${EXT}\OpenWithProgids" "${PROGID}" ""
  WriteRegStr HKCU "${CLASSES}\Applications\musiq.exe\SupportedTypes" "${EXT}" ""
!macroend
!macro un.OpenWith EXT
  DeleteRegValue HKCU "${CLASSES}\${EXT}\OpenWithProgids" "${PROGID}"
!macroend
; Make Explorer reread the associations (SHCNE_ASSOCCHANGED).
!macro RefreshShell
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
!macroend

!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

; $1 = "update" when MusiQ runs the installer on itself (`/S /UPDATE`): it waits
; for the app to exit, and starts it again at the end.
Section "MusiQ"
  StrCpy $1 ""
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/UPDATE" $2
  IfErrors installing
  StrCpy $1 "update"
  StrCpy $3 0
waiting:
  IfFileExists "$INSTDIR\musiq.exe" 0 installing
  ; A running program cannot be opened for writing.
  ClearErrors
  FileOpen $4 "$INSTDIR\musiq.exe" a
  IfErrors 0 closed
  IntOp $3 $3 + 1
  IntCmp $3 300 stuck
  Sleep 100
  Goto waiting
stuck:
  ; Nothing is changed.
  Abort
closed:
  FileClose $4
installing:
  SetOutPath "$INSTDIR"
  File "${BINARY}"
  File "..\..\LICENSE"
  File "..\..\crates\musiq-app\fonts\OFL.txt"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\MusiQ.lnk" "$INSTDIR\musiq.exe"
  WriteRegStr HKCU "Software\MusiQ" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayName" "MusiQ"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayIcon" "$INSTDIR\musiq.exe"
  WriteRegStr HKCU "${UNINSTALL}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINSTALL}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL}" "NoRepair" 1
  WriteRegStr HKCU "${CLASSES}\${PROGID}" "" "Audio file"
  WriteRegStr HKCU "${CLASSES}\${PROGID}\DefaultIcon" "" "$INSTDIR\musiq.exe,0"
  WriteRegStr HKCU "${CLASSES}\${PROGID}\shell\open\command" "" '"$INSTDIR\musiq.exe" "%1"'
  WriteRegStr HKCU "${CLASSES}\Applications\musiq.exe" "FriendlyAppName" "MusiQ"
  WriteRegStr HKCU "${CLASSES}\Applications\musiq.exe\shell\open\command" "" '"$INSTDIR\musiq.exe" "%1"'
  !insertmacro OpenWith ".mp3"
  !insertmacro OpenWith ".flac"
  !insertmacro OpenWith ".m4a"
  !insertmacro OpenWith ".aac"
  !insertmacro OpenWith ".ogg"
  !insertmacro OpenWith ".opus"
  !insertmacro OpenWith ".wav"
  !insertmacro OpenWith ".aif"
  !insertmacro OpenWith ".aiff"
  !insertmacro RefreshShell
  StrCmp $1 "update" 0 done
  Exec '"$INSTDIR\musiq.exe"'
done:
SectionEnd

; The library and settings are kept so a reinstall does not lose them.
Section "Uninstall"
  Delete "$INSTDIR\musiq.exe"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\OFL.txt"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\MusiQ.lnk"
  DeleteRegKey HKCU "${UNINSTALL}"
  DeleteRegKey HKCU "Software\MusiQ"
  !insertmacro un.OpenWith ".mp3"
  !insertmacro un.OpenWith ".flac"
  !insertmacro un.OpenWith ".m4a"
  !insertmacro un.OpenWith ".aac"
  !insertmacro un.OpenWith ".ogg"
  !insertmacro un.OpenWith ".opus"
  !insertmacro un.OpenWith ".wav"
  !insertmacro un.OpenWith ".aif"
  !insertmacro un.OpenWith ".aiff"
  DeleteRegKey HKCU "${CLASSES}\${PROGID}"
  DeleteRegKey HKCU "${CLASSES}\Applications\musiq.exe"
  !insertmacro RefreshShell
SectionEnd
