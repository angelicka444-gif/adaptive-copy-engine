Unicode true
!include "MUI2.nsh"

!ifndef PRODUCT_VERSION
  !error "PRODUCT_VERSION must be provided from Cargo.toml"
!endif

Name "ACE — Adaptive Copy Engine"
Caption "Установка ACE"
OutFile "..\dist\ACE-Setup-${PRODUCT_VERSION}.exe"
Icon "..\assets\ace.ico"
UninstallIcon "..\assets\ace.ico"
InstallDir "$LOCALAPPDATA\Programs\ACE"
InstallDirRegKey HKCU "Software\ACE" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma
ShowInstDetails show
ShowUnInstDetails show

!define MUI_ABORTWARNING
!define MUI_WELCOMEPAGE_TITLE "Установка ACE"
!define MUI_WELCOMEPAGE_TEXT "Мастер установит Adaptive Copy Engine и добавит команды в контекстное меню Проводника для текущего пользователя."
!define MUI_FINISHPAGE_RUN "$INSTDIR\ace-gui.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Запустить ACE"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "Russian"

Section "ACE" SEC_MAIN
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File "..\target\x86_64-pc-windows-msvc\release\ace-gui.exe"
  File "..\target\x86_64-pc-windows-msvc\release\ace.exe"
  WriteUninstaller "$INSTDIR\uninstall.exe"

  CreateDirectory "$SMPROGRAMS\ACE"
  CreateShortcut "$SMPROGRAMS\ACE\ACE.lnk" "$INSTDIR\ace-gui.exe"
  CreateShortcut "$SMPROGRAMS\ACE\Удалить ACE.lnk" "$INSTDIR\uninstall.exe"
  CreateShortcut "$DESKTOP\ACE.lnk" "$INSTDIR\ace-gui.exe"

  WriteRegStr HKCU "Software\ACE" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ACE" "DisplayName" "Adaptive Copy Engine"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ACE" "DisplayVersion" "${PRODUCT_VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ACE" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ACE" "UninstallString" "$\"$INSTDIR\uninstall.exe$\""
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ACE" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ACE" "NoRepair" 1

  ; Per-user static verb for file selections. %* forwards the complete selection.
  WriteRegStr HKCU "Software\Classes\*\shell\ACE.Copy" "ACE.Owner" "Adaptive Copy Engine"
  WriteRegStr HKCU "Software\Classes\*\shell\ACE.Copy" "MUIVerb" "Копировать с помощью ACE"
  WriteRegStr HKCU "Software\Classes\*\shell\ACE.Copy" "Icon" "$INSTDIR\ace-gui.exe"
  WriteRegStr HKCU "Software\Classes\*\shell\ACE.Copy" "MultiSelectModel" "Player"
  WriteRegStr HKCU "Software\Classes\*\shell\ACE.Copy\command" "" "$\"$INSTDIR\ace-gui.exe$\" --from-explorer %*"

  ; Per-user static verb for folders.
  WriteRegStr HKCU "Software\Classes\Directory\shell\ACE.Copy" "ACE.Owner" "Adaptive Copy Engine"
  WriteRegStr HKCU "Software\Classes\Directory\shell\ACE.Copy" "MUIVerb" "Копировать с помощью ACE"
  WriteRegStr HKCU "Software\Classes\Directory\shell\ACE.Copy" "Icon" "$INSTDIR\ace-gui.exe"
  WriteRegStr HKCU "Software\Classes\Directory\shell\ACE.Copy" "MultiSelectModel" "Player"
  WriteRegStr HKCU "Software\Classes\Directory\shell\ACE.Copy\command" "" "$\"$INSTDIR\ace-gui.exe$\" --from-explorer %*"

  ; Directory background static verb reads CF_HDROP after launching ACE.
  WriteRegStr HKCU "Software\Classes\Directory\Background\shell\ACE.Paste" "ACE.Owner" "Adaptive Copy Engine"
  WriteRegStr HKCU "Software\Classes\Directory\Background\shell\ACE.Paste" "MUIVerb" "Вставить с помощью ACE"
  WriteRegStr HKCU "Software\Classes\Directory\Background\shell\ACE.Paste" "Icon" "$INSTDIR\ace-gui.exe"
  WriteRegStr HKCU "Software\Classes\Directory\Background\shell\ACE.Paste\command" "" "$\"$INSTDIR\ace-gui.exe$\" --paste-here %V"

  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  ReadRegStr $0 HKCU "Software\Classes\*\shell\ACE.Copy" "ACE.Owner"
  StrCmp $0 "Adaptive Copy Engine" 0 +2
  DeleteRegKey HKCU "Software\Classes\*\shell\ACE.Copy"
  ReadRegStr $0 HKCU "Software\Classes\Directory\shell\ACE.Copy" "ACE.Owner"
  StrCmp $0 "Adaptive Copy Engine" 0 +2
  DeleteRegKey HKCU "Software\Classes\Directory\shell\ACE.Copy"
  ReadRegStr $0 HKCU "Software\Classes\Directory\Background\shell\ACE.Paste" "ACE.Owner"
  StrCmp $0 "Adaptive Copy Engine" 0 +2
  DeleteRegKey HKCU "Software\Classes\Directory\Background\shell\ACE.Paste"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ACE"
  DeleteRegKey HKCU "Software\ACE"

  Delete "$SMPROGRAMS\ACE\ACE.lnk"
  Delete "$SMPROGRAMS\ACE\Удалить ACE.lnk"
  RMDir "$SMPROGRAMS\ACE"
  Delete "$DESKTOP\ACE.lnk"

  Delete "$INSTDIR\ace-gui.exe"
  Delete "$INSTDIR\ace.exe"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"

  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
SectionEnd
