; Windows installer (template-rust-desktop SPEC.md §Instalátor pro Windows).
; Built by `make windows` with WINDOWS_INSTALLER = 1:
;   makensis -DAPP_ID=.. -DVERSION=.. -DARCH=<x86_64|aarch64> -DSRC=<package dir> -DOUTFILE=.. windows.nsi
; The app changes only the app-specific block below and its shortcuts.

Unicode true
!include "MUI2.nsh"
!include "nsDialogs.nsh"
!include "LogicLib.nsh"
!include "WinVer.nsh"
!include "x64.nsh"
!include "FileFunc.nsh"

; --- App-specific: name, requirements, shortcuts ---------------------
!define DISPLAY_NAME "BoxMyBot"
!define PUBLISHER "NašeApka"
; Where the user sends the step and code of a failure: SUPPORT_CONTACT comes
; from support_contact in [package.metadata.install] through the Makefile.
; What the computer should have (MIN_BUILD, MIN_RAM_MB, MIN_CPUS) comes from
; [package.metadata.install] in Cargo.toml through the Makefile; an unmet one
; only warns, not defined = not checked.
; -------------------------------------------------------------------------

; Made from assets/media/app.png by `make windows` (SPEC.md §Ikona appky).
!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"
!define UNINST_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_ID}"
; An interrupted swap finishes at the next sign-in (SPEC.md §Přerušená výměna).
!define RUNONCE_KEY "Software\Microsoft\Windows\CurrentVersion\RunOnce"
!define PENDING "$LOCALAPPDATA\naseapka\${APP_ID}\cache\pending-install.exe"

Name "${DISPLAY_NAME}"
OutFile "${OUTFILE}"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\${APP_ID}"
; zlib, not lzma (SPEC.md §Instalátor pro Windows): on a 965 MB package
; lzma took 6x longer to build and 2-3x longer to unpack for 21 % less size.
SetCompressor /SOLID zlib

Var DeleteData
Var DeleteDataBox
Var DataSize ; size text of the user data, "" = none (un.DataSize)
Var Unmet    ; unmet requirements, one per line
Var Replaced ; 1 = the previous version waits in $INSTDIR.old
Var Recorded ; 1 = the failure is already in the record for the app
Var RunArgs  ; /RUNARGS=<switches> from the install script, for the first start
Var WasRunning ; 1 = the installer stopped the running app
Var AbortNote  ; subtitle of the page after a failure
Var Cleaned    ; 1 = FailCleanup ran
Var QuitResult ; exit code of --quit of the installed version

; How the user reports a failure, appended to every message about it. The
; step and code of the failure are in $T_step and $T_code.
!ifdef SUPPORT_CONTACT
  !define REPORT "$(installer_report_contact)"
  !define RETRY_REPORT "$(installer_retry_report_contact)"
!else
  !define REPORT "$(installer_report)"
  !define RETRY_REPORT "$(installer_report)"
!endif

; After a failure the page keeps the step, the code and what stayed installed.
!define MUI_INSTFILESPAGE_ABORTHEADER_TEXT "$(installer_not_finished)"
!define MUI_INSTFILESPAGE_ABORTHEADER_SUBTEXT "$AbortNote"
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_CONFIRM
UninstPage custom un.DataPage un.DataPageLeave
!insertmacro MUI_UNPAGE_INSTFILES
; The last page without the default picture of an old computer, like the
; other steps (U-57).
UninstPage custom un.DonePage
; Languages and texts from locales/*/install.ftl (SPEC.md §Jazyk instalace),
; made by scripts/install_texts.py. NSIS picks the language of Windows, or the
; first one. A text's variable { $x } is $T_x, set before the text is shown.
!include "${LANG_NSH}"

; Values the texts show; the rest is set where it is known.
!macro SetTexts
  !insertmacro ClearTextVariables
  StrCpy $T_app "${DISPLAY_NAME}"
!ifdef SUPPORT_CONTACT
  StrCpy $T_contact "${SUPPORT_CONTACT}"
!endif
!macroend

; --- Record of a failure --------------------------------------------------

; For the app, which takes it over after its next start (SPEC.md §Záznam
; o selhání instalace). Only codes, never a path or a text. A record that
; cannot be written changes nothing.
!macro RecordFailure STEP CODE
  Push "${STEP}"
  Push "${CODE}"
  Call RecordFailure
!macroend

Function RecordFailure
  Exch $R1 ; code
  Exch
  Exch $R0 ; step
  StrCpy $T_step $R0
  StrCpy $T_code $R1
  Push $R2
  Push $R3
  Push $R4
  Push $R5
  Push $R6
  Push $R7
  Push $R8
  StrCpy $Recorded 1
  ; SYSTEMTIME in UTC: year, month, day of week, day, hour, minute, second, ms
  System::Call "*(&i2, &i2, &i2, &i2, &i2, &i2, &i2, &i2) p .R2"
  System::Call "kernel32::GetSystemTime(p R2)"
  System::Call "*$R2(&i2 .R3, &i2 .R4, &i2, &i2 .R5, &i2 .R6, &i2 .R7, &i2 .R8, &i2)"
  System::Free $R2
  IntFmt $R4 "%02d" $R4
  IntFmt $R5 "%02d" $R5
  IntFmt $R6 "%02d" $R6
  IntFmt $R7 "%02d" $R7
  IntFmt $R8 "%02d" $R8
  CreateDirectory "$LOCALAPPDATA\naseapka\${APP_ID}\cache"
  ClearErrors
  FileOpen $R2 "$LOCALAPPDATA\naseapka\${APP_ID}\cache\install-failure.txt" w
  ${IfNot} ${Errors}
    FileWrite $R2 "time=$R3-$R4-$R5T$R6:$R7:$R8Z$\r$\n"
    FileWrite $R2 "version=${VERSION}$\r$\n"
    FileWrite $R2 "source=installer$\r$\n"
    FileWrite $R2 "step=$R0$\r$\n"
    FileWrite $R2 "code=$R1$\r$\n"
    FileClose $R2
  ${EndIf}
  ClearErrors
  Pop $R8
  Pop $R7
  Pop $R6
  Pop $R5
  Pop $R4
  Pop $R3
  Pop $R2
  Pop $R0
  Pop $R1
FunctionEnd

; --- Requirements ---------------------------------------------------------

Function .onInit
  !insertmacro SetTexts
  StrCpy $Recorded 0
  StrCpy $Replaced 0
  StrCpy $WasRunning 0
  StrCpy $AbortNote ""
  StrCpy $Cleaned 0

  StrCpy $Unmet ""
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/RUNARGS=" $RunArgs
  ${If} ${Errors}
    StrCpy $RunArgs ""
  ${EndIf}

  ; A program for another processor either cannot start at all, or (x86_64 on
  ; ARM) runs emulated.
!if "${ARCH}" == "aarch64"
  ${IfNot} ${IsNativeARM64}
    !insertmacro RecordFailure "check-computer" "unsupported-processor"
    MessageBox MB_OK|MB_ICONSTOP "$(installer_arm_only)$\n$\n${REPORT}" /SD IDOK
    SetErrorLevel 2
    Quit
  ${EndIf}
!else
  ${If} ${IsNativeARM64}
    StrCpy $Unmet "$Unmet$\n• $(installer_unmet_arm)"
  ${ElseIfNot} ${IsNativeAMD64}
    !insertmacro RecordFailure "check-computer" "unsupported-processor"
    MessageBox MB_OK|MB_ICONSTOP "$(installer_needs_64bit)$\n$\n${REPORT}" /SD IDOK
    SetErrorLevel 2
    Quit
  ${EndIf}
!endif

!ifdef MIN_BUILD
  ${WinVerGetBuild} $0
  ${If} $0 < ${MIN_BUILD}
    StrCpy $T_required ${MIN_BUILD}
    StrCpy $T_found $0
    StrCpy $Unmet "$Unmet$\n• $(install_unmet_windows)"
  ${EndIf}
!endif

!ifdef MIN_RAM_MB
  ; MEMORYSTATUSEX: dwLength, dwMemoryLoad, ullTotalPhys, ...
  System::Alloc 64
  Pop $1
  System::Call "*$1(i 64)"
  System::Call "kernel32::GlobalMemoryStatusEx(p r1) i .r2"
  System::Call "*$1(i, i, l .r3)"
  System::Free $1
  ${If} $2 <> 0
    System::Int64Op $3 / 1048576
    Pop $3
    ${If} $3 < ${MIN_RAM_MB}
      StrCpy $T_required ${MIN_RAM_MB}
      StrCpy $T_found $3
      StrCpy $Unmet "$Unmet$\n• $(install_unmet_memory)"
    ${EndIf}
  ${EndIf}
!endif

!ifdef MIN_CPUS
  System::Call "kernel32::GetActiveProcessorCount(i 0xffff) i .r0"
  ${If} $0 > 0
  ${AndIf} $0 < ${MIN_CPUS}
    StrCpy $T_required ${MIN_CPUS}
    StrCpy $T_found $0
    StrCpy $Unmet "$Unmet$\n• $(install_unmet_cpus)"
  ${EndIf}
!endif

  ; Silent run = update of an app the user already decided to install.
  ${If} $Unmet != ""
    MessageBox MB_YESNO|MB_ICONEXCLAMATION|MB_DEFBUTTON2 "$(install_unmet_title)$\n$Unmet$\n$\n$(install_unmet_risk) $(installer_ask)" /SD IDYES IDYES accepted
    SetErrorLevel 1
    Quit
    accepted:
  ${EndIf}
FunctionEnd

; --- Install --------------------------------------------------------------

; Asks the running app to quit and waits for it. Exit code 10 means it ran
; (cli.rs QUIT_STOPPED); a failed install starts it again. A manual run lets
; the user confirm the app's running work first (--confirm, no time limit);
; 11 (QUIT_CANCELLED) means the user kept the app running, left in $0 for the
; caller. Any other result does not matter: whatever still runs shows up as
; a locked directory.
!macro StopApp
  StrCpy $0 ""
  ${If} ${FileExists} "$INSTDIR\${APP_ID}.exe"
    ${If} ${Silent}
      ExecWait '"$INSTDIR\${APP_ID}.exe" --quit' $0
    ${Else}
      ExecWait '"$INSTDIR\${APP_ID}.exe" --quit --confirm' $0
    ${EndIf}
    ${If} $0 == 10
      StrCpy $WasRunning 1
    ${EndIf}
  ${EndIf}
!macroend

; Puts the previous version back; safe to call more than once.
Function Rollback
  ${If} $Replaced == 1
    StrCpy $Replaced 0
    SetOutPath "$TEMP"
    RMDir /r "$INSTDIR"
    Rename "$INSTDIR.old" "$INSTDIR"
  ${EndIf}
FunctionEnd

; Every failed or cancelled install ends here, still inside the section:
; puts the previous version back, starts it again if it ran (or after
; a silent update) and leaves the step and code on the page. NSIS calls
; .onInstFailed only after the user closes the final page, too late for its
; header and details. The installer runs as the user, so the app starts in
; the user's session.
Function FailCleanup
  ${If} $Cleaned == 1
    Return
  ${EndIf}
  StrCpy $Cleaned 1
  ${If} $Recorded <> 1
    !insertmacro RecordFailure "install" "unexpected"
  ${EndIf}
  Call Rollback
  RMDir /r "$INSTDIR.new"
  DeleteRegValue HKCU "${RUNONCE_KEY}" "${APP_ID}-install"
  ${If} "$EXEPATH" != "${PENDING}"
    Delete "${PENDING}"
  ${EndIf}
  SetErrorLevel 2
  ${If} ${FileExists} "$INSTDIR\${APP_ID}.exe"
    StrCpy $AbortNote "$(installer_kept_previous) ${REPORT}"
    ${If} $WasRunning == 1
    ${OrIf} ${Silent}
      Exec '"$INSTDIR\${APP_ID}.exe"'
    ${EndIf}
  ${Else}
    StrCpy $AbortNote "${REPORT}"
  ${EndIf}
  SetDetailsPrint both
  DetailPrint "$AbortNote"
FunctionEnd

; Ends a failed installation; the page header then shows $AbortNote.
Function Fail
  Call FailCleanup
  Abort
FunctionEnd

; The user kept the app running: nothing was changed, the app still runs.
Function Cancelled
  StrCpy $Cleaned 1
  SetErrorLevel 1
  StrCpy $AbortNote "$(installer_kept_previous)"
  SetDetailsPrint both
  DetailPrint "$AbortNote"
  Abort
FunctionEnd

; Safety net for an abort that did not go through Fail.
Function .onInstFailed
  Call FailCleanup
FunctionEnd

Section "Install"
  SetOutPath "$TEMP" ; do not hold the install directory open
  !insertmacro StopApp
  ${If} $0 == 11
    Call Cancelled
  ${EndIf}
  StrCpy $QuitResult $0
  ${If} $QuitResult == ""
    StrCpy $QuitResult 0
  ${EndIf}
  RMDir /r "$INSTDIR.old"
  RMDir /r "$INSTDIR.new"

  ; The new version goes next to the old one first (SPEC.md §Přerušená
  ; výměna): an interruption here leaves the old one untouched.
  ClearErrors
  SetOverwrite try
  SetOutPath "$INSTDIR.new"
  ; Listing every file makes a run with a window several times slower.
  DetailPrint "$(installer_unpacking)"
  SetDetailsPrint none
  File /r "${SRC}\*.*"
  SetDetailsPrint lastused
  WriteUninstaller "$INSTDIR.new\uninstall.exe"
  SetOutPath "$TEMP"
  ${If} ${Errors}
    RMDir /r "$INSTDIR.new"
    !insertmacro RecordFailure "unpack" "write-failed"
    MessageBox MB_OK|MB_ICONSTOP "$(installer_write_failed)$\n$\n${REPORT}" /SD IDOK
    Call Fail
  ${EndIf}

  ; From here until the mark below, a power cut or a crash is finished by
  ; this installer at the next sign-in, or by the app at its next start.
  CreateDirectory "$LOCALAPPDATA\naseapka\${APP_ID}\cache"
  ${If} "$EXEPATH" != "${PENDING}"
    CopyFiles /SILENT "$EXEPATH" "${PENDING}"
  ${EndIf}
  WriteRegStr HKCU "${RUNONCE_KEY}" "${APP_ID}-install" '"${PENDING}" /S'

  ${If} ${FileExists} "$INSTDIR\*.*"
    ; The old program may not be able to quit its core (0.3.4 crashes at
    ; every start, U-170): the new one asks again, also before each retry.
    ${If} $QuitResult != 0
    ${AndIf} $QuitResult != 10
      ExecWait '"$INSTDIR.new\${APP_ID}.exe" --quit' $0
      ${If} $0 == 10
        StrCpy $WasRunning 1
      ${EndIf}
    ${EndIf}
    Goto move
    retry:
    ExecWait '"$INSTDIR.new\${APP_ID}.exe" --quit' $0
    ${If} $0 == 10
      StrCpy $WasRunning 1
    ${EndIf}
    move:
    StrCpy $0 0
    ${Do}
      ClearErrors
      Rename "$INSTDIR" "$INSTDIR.old"
      ${IfNot} ${Errors}
        StrCpy $Replaced 1
        ${ExitDo}
      ${EndIf}
      IntOp $0 $0 + 1
      ${If} $0 >= 20
        ${ExitDo}
      ${EndIf}
      Sleep 500
    ${Loop}
    ${If} $Replaced <> 1
      StrCpy $T_step "replace"
      StrCpy $T_code "app-running"
      MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(installer_files_locked)$\n$\n${RETRY_REPORT}" /SD IDCANCEL IDRETRY retry
      !insertmacro RecordFailure "replace" "app-running"
      Call Fail
    ${EndIf}
  ${EndIf}
  ClearErrors
  Rename "$INSTDIR.new" "$INSTDIR"
  ${If} ${Errors}
    !insertmacro RecordFailure "replace" "rename-failed"
    MessageBox MB_OK|MB_ICONSTOP "$(installer_write_failed)$\n$\n${REPORT}" /SD IDOK
    Call Fail
  ${EndIf}
  ; The mark of a complete installation, checked by the app at its start.
  FileOpen $0 "$INSTDIR\install-complete" w
  FileWrite $0 "${VERSION}"
  FileClose $0
  DeleteRegValue HKCU "${RUNONCE_KEY}" "${APP_ID}-install"
  ${If} "$EXEPATH" != "${PENDING}"
    Delete "${PENDING}"
  ${EndIf}
  StrCpy $Replaced 0
  ; Leftovers are removed by the next installation.
  RMDir /r "$INSTDIR.old"

  CreateShortcut "$SMPROGRAMS\${DISPLAY_NAME}.lnk" "$INSTDIR\${APP_ID}.exe"

  WriteRegStr HKCU "${UNINST_KEY}" "DisplayName" "${DISPLAY_NAME}"
  WriteRegStr HKCU "${UNINST_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINST_KEY}" "Publisher" "${PUBLISHER}"
  WriteRegStr HKCU "${UNINST_KEY}" "DisplayIcon" "$INSTDIR\${APP_ID}.exe"
  WriteRegStr HKCU "${UNINST_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINST_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${UNINST_KEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINST_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINST_KEY}" "NoRepair" 1
  SetAutoClose true ; reached only after success: a failure leaves the window open
SectionEnd

; Starts the new version: the first installation goes on in its window, after
; an update the agents connect again (U-28). Silent = the auto-update or the
; install script with its switches.
Function .onInstSuccess
  Exec '"$INSTDIR\${APP_ID}.exe" $RunArgs'
FunctionEnd

; Adds the size of all files under the directory on the stack to $R7 (bytes).
; Does not open the files: ${GetSize} does, and counts a file that a running
; program holds open for writing as empty. $R8 = 1 when something could not be
; read. $R9 = buffer for WIN32_FILE_ATTRIBUTE_DATA (36 bytes).
Function un.AddDirSize
  Exch $R0 ; directory
  Push $R1 ; search handle
  Push $R2 ; path of the item
  Push $R4 ; attributes
  Push $R5 ; size, high half
  Push $R6 ; size, low half
  ClearErrors
  FindFirst $R1 $R2 "$R0\*.*"
  ${If} ${Errors}
    StrCpy $R8 1
  ${Else}
    ${Do}
      ${If} $R2 != "."
      ${AndIf} $R2 != ".."
        StrCpy $R2 "$R0\$R2"
        System::Call "kernel32::GetFileAttributesExW(w R2, i 0, p R9) i .R4"
        ${If} $R4 = 0
          ; A file deleted in the meantime is not an error.
          ${If} ${FileExists} "$R2"
            StrCpy $R8 1
          ${EndIf}
        ${Else}
          System::Call "*$R9(i .R4, i, i, i, i, i, i, i .R5, i .R6)"
          IntOp $R4 $R4 & 0x10 ; FILE_ATTRIBUTE_DIRECTORY
          ${If} $R4 <> 0
            Push $R2
            Call un.AddDirSize
          ${Else}
            System::Int64Op $R5 * 4294967296
            Pop $R5
            System::Int64Op $R6 & 4294967295 ; the low half is unsigned
            Pop $R6
            System::Int64Op $R7 + $R5
            Pop $R7
            System::Int64Op $R7 + $R6
            Pop $R7
          ${EndIf}
        ${EndIf}
      ${EndIf}
      ClearErrors
      FindNext $R1 $R2
      ${If} ${Errors}
        ${ExitDo}
      ${EndIf}
    ${Loop}
    FindClose $R1
  ${EndIf}
  Pop $R6
  Pop $R5
  Pop $R4
  Pop $R2
  Pop $R1
  Pop $R0
FunctionEnd

!macro un.AddDirSizeIfExists DIR
  ${If} ${FileExists} "${DIR}\*.*"
    Push "${DIR}"
    Call un.AddDirSize
  ${EndIf}
!macroend

Function un.onInit
  !insertmacro SetTexts
FunctionEnd

Function un.DataSize
  ; Total of the config, data, local data and cache directories (SPEC.md §Instalátor).
  StrCpy $R7 0
  StrCpy $R8 0
  System::Alloc 36
  Pop $R9
  !insertmacro un.AddDirSizeIfExists "$APPDATA\naseapka\${APP_ID}"
  !insertmacro un.AddDirSizeIfExists "$LOCALAPPDATA\naseapka\${APP_ID}"
  System::Free $R9
  System::Int64Op $R7 / 1024
  Pop $R3
  ${If} $R8 <> 0
    StrCpy $R4 "$(uninstaller_size_unknown)"
  ${ElseIf} $R3 == 0
    ${If} ${FileExists} "$APPDATA\naseapka\${APP_ID}\*.*"
    ${OrIf} ${FileExists} "$LOCALAPPDATA\naseapka\${APP_ID}\*.*"
      StrCpy $R4 "$(uninstaller_size_small)"
    ${Else}
      StrCpy $DataSize ""
      Return ; no user data: do not ask
    ${EndIf}
  ${ElseIf} $R3 < 1024
    StrCpy $T_whole $R3
    StrCpy $R4 "$(uninstaller_size_kb)"
  ${ElseIf} $R3 >= 1048576
    IntOp $R5 $R3 / 1048576
    IntOp $R6 $R3 % 1048576
    IntOp $R6 $R6 * 10
    IntOp $R6 $R6 / 1048576
    StrCpy $T_whole $R5
    StrCpy $T_tenths $R6
    StrCpy $R4 "$(uninstaller_size_gb)"
  ${Else}
    IntOp $R5 $R3 / 1024
    IntOp $R6 $R3 % 1024
    IntOp $R6 $R6 * 10
    IntOp $R6 $R6 / 1024
    StrCpy $T_whole $R5
    StrCpy $T_tenths $R6
    StrCpy $R4 "$(uninstaller_size_mb)"
  ${EndIf}
  StrCpy $DataSize $R4
FunctionEnd

Function un.DataPage
  !insertmacro MUI_HEADER_TEXT "$(uninstaller_data_title)" "$(uninstaller_data_subtitle)"
  Call un.DataSize
  ${If} $DataSize == ""
    Abort ; no user data: do not ask
  ${EndIf}
  nsDialogs::Create 1018
  Pop $0
  StrCpy $T_size $DataSize
  ${NSD_CreateCheckbox} 0 0 100% 12u "$(uninstaller_delete_data)"
  Pop $DeleteDataBox
  ${NSD_CreateLabel} 12u 16u -12u 36u "$(uninstaller_data_note)"
  Pop $0
  ; Windows left the confirm page painted over this one until something
  ; redrew the window, so the choice was not seen (U-172).
  ${NSD_CreateTimer} un.DataPageRedraw 1
  nsDialogs::Show
FunctionEnd

; The app does not change the agents' settings (spec distribution.md §Odinstalace).
Function un.DonePage
  !insertmacro MUI_HEADER_TEXT "$(uninstaller_done_title)" "$(uninstaller_done_subtitle)"
  nsDialogs::Create 1018
  Pop $0
  StrCpy $T_file "$PROFILE\.codex\config.toml"
  ; "Finish", not "Close": the tray menu has its own Close/Quit (U-78).
  GetDlgItem $1 $HWNDPARENT 1
  SendMessage $1 ${WM_SETTEXT} 0 "STR:$(uninstaller_finish)"
  ${NSD_CreateLabel} 0 0 100% 100% "$(uninstaller_done_agents)$\r$\n$\r$\n- $(uninstaller_done_claude)$\r$\n- $(uninstaller_done_codex)$\r$\n$\r$\n$(uninstaller_done_guide)"
  Pop $0
  nsDialogs::Show
FunctionEnd

Function un.DataPageRedraw
  ${NSD_KillTimer} un.DataPageRedraw
  ; RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN | RDW_UPDATENOW
  System::Call "user32::RedrawWindow(p $HWNDPARENT, p 0, p 0, i 0x185)"
FunctionEnd

Function un.DataPageLeave
  ${NSD_GetState} $DeleteDataBox $DeleteData
FunctionEnd

Section "Uninstall"
  SetOutPath "$TEMP"
  !insertmacro StopApp
  ${If} $0 == 11
    MessageBox MB_OK|MB_ICONINFORMATION "$(uninstaller_cancelled)"
    SetErrorLevel 1
    Abort
  ${EndIf}

  ; What the app created outside its directories (the app's cleanup.rs).
  ${If} ${FileExists} "$INSTDIR\${APP_ID}.exe"
    StrCpy $1 ""
    ${If} $DeleteData == ${BST_CHECKED}
      StrCpy $1 " --delete-data"
    ${EndIf}
    InitPluginsDir
    StrCpy $2 "$PLUGINSDIR\cleanup.txt"
    ClearErrors
    ExecWait '"$INSTDIR\${APP_ID}.exe" --uninstall-cleanup$1 "--report=$2"' $0
    ${If} ${Errors}
      StrCpy $0 "$(uninstaller_not_started)"
    ${EndIf}
    ${If} $0 != 0
      StrCpy $T_number $0
      StrCpy $3 "$(uninstaller_exit_code)"
      ${If} ${FileExists} "$2"
        FileOpen $4 "$2" r
        FileReadUTF16LE $4 $3
        FileClose $4
      ${EndIf}
      StrCpy $T_reason $3
      MessageBox MB_YESNO|MB_ICONEXCLAMATION "$(uninstaller_cleanup_failed)$\n$\n$(uninstaller_continue)" /SD IDYES IDYES continue
      SetErrorLevel 2
      Abort
      continue:
    ${EndIf}
  ${EndIf}

  ; Programs may need a moment to end and release their files.
  StrCpy $0 0
  ${Do}
    ClearErrors
    RMDir /r "$INSTDIR"
    ${IfNot} ${Errors}
      ${ExitDo}
    ${EndIf}
    IntOp $0 $0 + 1
    ${If} $0 >= 20
      MessageBox MB_OK|MB_ICONEXCLAMATION "$(uninstaller_files_left)$\n$INSTDIR" /SD IDOK
      ${ExitDo}
    ${EndIf}
    Sleep 500
  ${Loop}
  RMDir /r "$INSTDIR.old"
  RMDir /r "$INSTDIR.new"
  DeleteRegValue HKCU "${RUNONCE_KEY}" "${APP_ID}-install"
  Delete "${PENDING}"
  Delete "$SMPROGRAMS\${DISPLAY_NAME}.lnk"
  DeleteRegKey HKCU "${UNINST_KEY}"
  ; User data (SPEC.md §Uživatelská data a nastavení) only on explicit choice.
  ${If} $DeleteData == ${BST_CHECKED}
    ClearErrors
    RMDir /r "$APPDATA\naseapka\${APP_ID}"
    RMDir /r "$LOCALAPPDATA\naseapka\${APP_ID}"
    ${If} ${Errors}
      MessageBox MB_OK|MB_ICONEXCLAMATION "$(uninstaller_data_left)$\n$APPDATA\naseapka\${APP_ID}$\n$LOCALAPPDATA\naseapka\${APP_ID}" /SD IDOK
    ${EndIf}
    ; The shared parents only when no other app of ours uses them.
    RMDir "$APPDATA\naseapka"
    RMDir "$LOCALAPPDATA\naseapka"
  ${EndIf}
  ; Straight to the last page: no extra "complete" page with Next (U-77).
  ; A failure aborts above and keeps this page open.
  SetAutoClose true
SectionEnd
