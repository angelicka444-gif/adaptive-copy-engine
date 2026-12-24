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

!macro PreflightAceShellKey KEY
  !define ACE_PREFLIGHT_UID ${__LINE__}
  ReadRegStr $0 HKCU "${KEY}" "ACE.Owner"
  StrCmp $0 "Adaptive Copy Engine" ace_preflight_owned_${ACE_PREFLIGHT_UID}

  ReadRegStr $0 HKCU "${KEY}" "MUIVerb"
  StrCmp $0 "" ace_preflight_icon_${ACE_PREFLIGHT_UID}
  Goto ace_preflight_conflict_${ACE_PREFLIGHT_UID}
  ace_preflight_icon_${ACE_PREFLIGHT_UID}:

  ReadRegStr $0 HKCU "${KEY}" "Icon"
  StrCmp $0 "" ace_preflight_multi_${ACE_PREFLIGHT_UID}
  Goto ace_preflight_conflict_${ACE_PREFLIGHT_UID}
  ace_preflight_multi_${ACE_PREFLIGHT_UID}:

  ReadRegStr $0 HKCU "${KEY}" "MultiSelectModel"
  StrCmp $0 "" ace_preflight_default_${ACE_PREFLIGHT_UID}
  Goto ace_preflight_conflict_${ACE_PREFLIGHT_UID}
  ace_preflight_default_${ACE_PREFLIGHT_UID}:

  ReadRegStr $0 HKCU "${KEY}" ""
  StrCmp $0 "" ace_preflight_command_${ACE_PREFLIGHT_UID}
  Goto ace_preflight_conflict_${ACE_PREFLIGHT_UID}
  ace_preflight_command_${ACE_PREFLIGHT_UID}:

  ReadRegStr $0 HKCU "${KEY}\command" ""
  StrCmp $0 "" ace_preflight_delegate_${ACE_PREFLIGHT_UID}
  Goto ace_preflight_conflict_${ACE_PREFLIGHT_UID}
  ace_preflight_delegate_${ACE_PREFLIGHT_UID}:

  ReadRegStr $0 HKCU "${KEY}\command" "DelegateExecute"
  StrCmp $0 "" ace_preflight_free_${ACE_PREFLIGHT_UID}
  Goto ace_preflight_conflict_${ACE_PREFLIGHT_UID}

  ace_preflight_owned_${ACE_PREFLIGHT_UID}:
  ; An ACE-owned key may be reinstalled only when empty or still pointing to
  ; this exact install path. Never replace a foreign command that appeared later.
  ReadRegStr $0 HKCU "${KEY}\command" ""
  StrCmp $0 "" ace_preflight_free_${ACE_PREFLIGHT_UID}
  StrCpy $1 "$\"$INSTDIR\ace-gui.exe$\" --from-explorer %*"
  StrCmp $0 $1 ace_preflight_free_${ACE_PREFLIGHT_UID}
  StrCpy $1 "$\"$INSTDIR\ace-gui.exe$\" --paste-here %V"
  StrCmp $0 $1 ace_preflight_free_${ACE_PREFLIGHT_UID}
  Goto ace_preflight_conflict_${ACE_PREFLIGHT_UID}

  ace_preflight_conflict_${ACE_PREFLIGHT_UID}:
  IfSilent ace_preflight_abort_${ACE_PREFLIGHT_UID}
  MessageBox MB_ICONSTOP|MB_OK "Команда Проводника уже зарегистрирована другой программой. ACE не будет её перезаписывать."
  ace_preflight_abort_${ACE_PREFLIGHT_UID}:
  Abort "Explorer registration is owned by another application."

  ace_preflight_free_${ACE_PREFLIGHT_UID}:
  !undef ACE_PREFLIGHT_UID
!macroend

!macro UnregisterAceShellKey KEY LABEL COMMAND
  !define ACE_UNREGISTER_UID ${__LINE__}
  ReadRegStr $0 HKCU "${KEY}" "ACE.Owner"
  StrCmp $0 "Adaptive Copy Engine" ace_unreg_owned_${ACE_UNREGISTER_UID}
  Goto ace_unreg_done_${ACE_UNREGISTER_UID}
  ace_unreg_owned_${ACE_UNREGISTER_UID}:

  ReadRegStr $0 HKCU "${KEY}" "MUIVerb"
  StrCmp $0 "${LABEL}" 0 ace_unreg_icon_${ACE_UNREGISTER_UID}
  DeleteRegValue HKCU "${KEY}" "MUIVerb"
  ace_unreg_icon_${ACE_UNREGISTER_UID}:

  ReadRegStr $0 HKCU "${KEY}" "Icon"
  StrCmp $0 "$INSTDIR\ace-gui.exe" 0 ace_unreg_multi_${ACE_UNREGISTER_UID}
  DeleteRegValue HKCU "${KEY}" "Icon"
  ace_unreg_multi_${ACE_UNREGISTER_UID}:

  ReadRegStr $0 HKCU "${KEY}" "MultiSelectModel"
  StrCmp $0 "Player" 0 ace_unreg_command_${ACE_UNREGISTER_UID}
  DeleteRegValue HKCU "${KEY}" "MultiSelectModel"
  ace_unreg_command_${ACE_UNREGISTER_UID}:

  ReadRegStr $0 HKCU "${KEY}\command" ""
  StrCpy $1 "$\"$INSTDIR\ace-gui.exe$\" ${COMMAND}"
  StrCmp $0 $1 0 ace_unreg_owner_${ACE_UNREGISTER_UID}
  DeleteRegValue HKCU "${KEY}\command" ""
  ace_unreg_owner_${ACE_UNREGISTER_UID}:

  DeleteRegValue HKCU "${KEY}" "ACE.Owner"
  ; /ifempty never deletes third-party values or child registry keys.
  DeleteRegKey /ifempty HKCU "${KEY}\command"
  DeleteRegKey /ifempty HKCU "${KEY}"
  ace_unreg_done_${ACE_UNREGISTER_UID}:
  !undef ACE_UNREGISTER_UID
!macroend


Section "ACE" SEC_MAIN
  SetShellVarContext current
  !insertmacro PreflightAceShellKey "Software\Classes\*\shell\ACE.Copy"
  !insertmacro PreflightAceShellKey "Software\Classes\Directory\shell\ACE.Copy"
  !insertmacro PreflightAceShellKey "Software\Classes\Directory\Background\shell\ACE.Paste"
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
  !insertmacro UnregisterAceShellKey "Software\Classes\*\shell\ACE.Copy" "Копировать с помощью ACE" "--from-explorer %*"
  !insertmacro UnregisterAceShellKey "Software\Classes\Directory\shell\ACE.Copy" "Копировать с помощью ACE" "--from-explorer %*"
  !insertmacro UnregisterAceShellKey "Software\Classes\Directory\Background\shell\ACE.Paste" "Вставить с помощью ACE" "--paste-here %V"

  ; Explicit final owner-marker cleanup. Keep unrelated values/subkeys intact;
  ; this removes only ACE's exact marker from its three reserved shell paths.
  ReadRegStr $0 HKCU "Software\Classes\*\shell\ACE.Copy" "ACE.Owner"
  StrCmp $0 "Adaptive Copy Engine" 0 +2
  DeleteRegValue HKCU "Software\Classes\*\shell\ACE.Copy" "ACE.Owner"
  ReadRegStr $0 HKCU "Software\Classes\Directory\shell\ACE.Copy" "ACE.Owner"
  StrCmp $0 "Adaptive Copy Engine" 0 +2
  DeleteRegValue HKCU "Software\Classes\Directory\shell\ACE.Copy" "ACE.Owner"
  ReadRegStr $0 HKCU "Software\Classes\Directory\Background\shell\ACE.Paste" "ACE.Owner"
  StrCmp $0 "Adaptive Copy Engine" 0 +2
  DeleteRegValue HKCU "Software\Classes\Directory\Background\shell\ACE.Paste" "ACE.Owner"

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
