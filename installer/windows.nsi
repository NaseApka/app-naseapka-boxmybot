; Windows installer (template-rust-desktop SPEC.md §Instalátor pro Windows).
; Built by `make windows` with WINDOWS_INSTALLER = 1:
;   makensis -DAPP_ID=.. -DVERSION=.. -DARCH=<x86_64|aarch64> -DSRC=<package dir> -DOUTFILE=.. windows.nsi
; The app changes only the app-specific block below and its shortcuts.

Unicode true
!include "MUI2.nsh"
!include "nsDialogs.nsh"
!include "FileFunc.nsh"
!include "LogicLib.nsh"
!include "WinVer.nsh"
!include "x64.nsh"

; --- App-specific: name, icon, requirements, shortcuts ---------------------
!define DISPLAY_NAME "MCP Buddy"
!define PUBLISHER "NašeApka"
; !define MUI_ICON "..\assets\app.ico"
; !define MUI_UNICON "..\assets\app.ico"
; What the computer should have; an unmet one only warns. Not defined = not
; checked. Windows reports less memory than installed: 8 GB is about 7500.
!define MIN_BUILD 17763
!define MIN_RAM_MB 7000
!define MIN_CPUS 4
; -------------------------------------------------------------------------

!define UNINST_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_ID}"

Name "${DISPLAY_NAME}"
OutFile "${OUTFILE}"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\${APP_ID}"
SetCompressor /SOLID lzma

!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_CONFIRM
UninstPage custom un.DataPage un.DataPageLeave
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Czech"

Var DeleteData
Var DeleteDataBox
Var Unmet    ; unmet requirements, one per line
Var Replaced ; 1 = the previous version waits in $INSTDIR.old

; --- Requirements ---------------------------------------------------------

Function .onInit
  StrCpy $Replaced 0
  StrCpy $Unmet ""

  ; A program for another processor either cannot start at all, or (x86_64 on
  ; ARM) runs emulated.
!if "${ARCH}" == "aarch64"
  ${IfNot} ${IsNativeARM64}
    MessageBox MB_OK|MB_ICONSTOP "Tahle verze je jen pro počítače s procesorem ARM. Stáhněte si verzi x86_64." /SD IDOK
    SetErrorLevel 2
    Quit
  ${EndIf}
!else
  ${If} ${IsNativeARM64}
    StrCpy $Unmet "$Unmet$\n• procesor x86-64 (tenhle počítač má ARM, program poběží pomaleji nebo vůbec)"
  ${ElseIfNot} ${IsNativeAMD64}
    MessageBox MB_OK|MB_ICONSTOP "Program potřebuje 64bitový počítač." /SD IDOK
    SetErrorLevel 2
    Quit
  ${EndIf}
!endif

!ifdef MIN_BUILD
  ${WinVerGetBuild} $0
  ${If} $0 < ${MIN_BUILD}
    StrCpy $Unmet "$Unmet$\n• Windows sestavení ${MIN_BUILD} nebo novější (tady je $0)"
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
      StrCpy $Unmet "$Unmet$\n• paměť aspoň ${MIN_RAM_MB} MB (tady je $3 MB)"
    ${EndIf}
  ${EndIf}
!endif

!ifdef MIN_CPUS
  System::Call "kernel32::GetActiveProcessorCount(i 0xffff) i .r0"
  ${If} $0 > 0
  ${AndIf} $0 < ${MIN_CPUS}
    StrCpy $Unmet "$Unmet$\n• aspoň ${MIN_CPUS} logické procesory (tady jsou $0)"
  ${EndIf}
!endif

  ; Silent run = update of an app the user already decided to install.
  ${If} $Unmet != ""
    MessageBox MB_YESNO|MB_ICONEXCLAMATION|MB_DEFBUTTON2 "Tenhle počítač nesplňuje, co ${DISPLAY_NAME} potřebuje:$\n$Unmet$\n$\nProgram nemusí fungovat správně. Přesto nainstalovat?" /SD IDYES IDYES accepted
    SetErrorLevel 1
    Quit
    accepted:
  ${EndIf}
FunctionEnd

; --- Install --------------------------------------------------------------

; Asks the running app to quit and waits for it. The result does not matter:
; whatever still runs shows up as a locked directory.
!macro StopApp
  ${If} ${FileExists} "$INSTDIR\${APP_ID}.exe"
    ExecWait '"$INSTDIR\${APP_ID}.exe" --quit'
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

Function .onInstFailed
  Call Rollback
FunctionEnd

; Ends a failed installation. A silent update starts the previous version.
Function Fail
  Call Rollback
  SetErrorLevel 2
  ${If} ${Silent}
  ${AndIf} ${FileExists} "$INSTDIR\${APP_ID}.exe"
    Exec '"$INSTDIR\${APP_ID}.exe"'
  ${EndIf}
  Abort
FunctionEnd

Section "Install"
  SetOutPath "$TEMP" ; do not hold the install directory open
  !insertmacro StopApp
  RMDir /r "$INSTDIR.old"

  ${If} ${FileExists} "$INSTDIR\*.*"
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
      MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "${DISPLAY_NAME} nebo jeho součást ještě běží. Zavřete ho i programy, které ho používají, a zkuste to znovu." /SD IDCANCEL IDRETRY move
      Call Fail
    ${EndIf}
  ${EndIf}

  ClearErrors
  SetOverwrite try
  SetOutPath "$INSTDIR"
  File /r "${SRC}\*.*"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  ${If} ${Errors}
    MessageBox MB_OK|MB_ICONSTOP "Soubory se nepodařilo zapsat. Zůstává předchozí stav." /SD IDOK
    Call Fail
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

  ; Silent run = auto-update: start the new version again.
  IfSilent 0 +2
    Exec '"$INSTDIR\${APP_ID}.exe"'
SectionEnd

; Size of one user directory in kB into $R0 (0 when it does not exist).
!macro un.DirSizeKB DIR
  StrCpy $R0 0
  ${If} ${FileExists} "${DIR}\*.*"
    ${GetSize} "${DIR}" "/S=0K" $R0 $R1 $R2
  ${EndIf}
!macroend

Function un.DataPage
  ; Total of the config, data, local data and cache directories (SPEC.md §Instalátor).
  !insertmacro un.DirSizeKB "$APPDATA\naseapka\${APP_ID}"
  StrCpy $R3 $R0
  !insertmacro un.DirSizeKB "$LOCALAPPDATA\naseapka\${APP_ID}"
  IntOp $R3 $R3 + $R0
  ${If} $R3 == 0
    ${If} ${FileExists} "$APPDATA\naseapka\${APP_ID}\*.*"
    ${OrIf} ${FileExists} "$LOCALAPPDATA\naseapka\${APP_ID}\*.*"
      StrCpy $R4 "méně než 1 kB"
    ${Else}
      Abort ; no user data: do not ask
    ${EndIf}
  ${ElseIf} $R3 < 1024
    StrCpy $R4 "$R3 kB"
  ${ElseIf} $R3 >= 1048576
    IntOp $R5 $R3 / 1048576
    IntOp $R6 $R3 % 1048576
    IntOp $R6 $R6 * 10
    IntOp $R6 $R6 / 1048576
    StrCpy $R4 "$R5,$R6 GB"
  ${Else}
    IntOp $R5 $R3 / 1024
    IntOp $R6 $R3 % 1024
    IntOp $R6 $R6 * 10
    IntOp $R6 $R6 / 1024
    StrCpy $R4 "$R5,$R6 MB"
  ${EndIf}
  !insertmacro MUI_HEADER_TEXT "Uživatelská data" "Data a nastavení se běžně ponechávají."
  nsDialogs::Create 1018
  Pop $0
  ${NSD_CreateCheckbox} 0 0 100% 12u "Smazat i moje data a nastavení ($R4)"
  Pop $DeleteDataBox
  nsDialogs::Show
FunctionEnd

Function un.DataPageLeave
  ${NSD_GetState} $DeleteDataBox $DeleteData
FunctionEnd

Section "Uninstall"
  SetOutPath "$TEMP"
  !insertmacro StopApp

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
      StrCpy $0 "nespuštěno"
    ${EndIf}
    ${If} $0 != 0
      StrCpy $3 "kód $0"
      ${If} ${FileExists} "$2"
        FileOpen $4 "$2" r
        FileReadUTF16LE $4 $3
        FileClose $4
      ${EndIf}
      MessageBox MB_YESNO|MB_ICONEXCLAMATION "Úklid před odinstalací se nepovedl: $3$\n$\nPokračovat v odinstalaci? Něco po programu může v počítači zůstat." /SD IDYES IDYES continue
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
      MessageBox MB_OK|MB_ICONEXCLAMATION "Některé soubory ještě používá běžící program a zůstaly v:$\n$INSTDIR" /SD IDOK
      ${ExitDo}
    ${EndIf}
    Sleep 500
  ${Loop}
  RMDir /r "$INSTDIR.old"
  Delete "$SMPROGRAMS\${DISPLAY_NAME}.lnk"
  DeleteRegKey HKCU "${UNINST_KEY}"
  ; User data (SPEC.md §Uživatelská data a nastavení) only on explicit choice.
  ${If} $DeleteData == ${BST_CHECKED}
    ClearErrors
    RMDir /r "$APPDATA\naseapka\${APP_ID}"
    RMDir /r "$LOCALAPPDATA\naseapka\${APP_ID}"
    ${If} ${Errors}
      MessageBox MB_OK|MB_ICONEXCLAMATION "Některá data se nepodařilo smazat. Zůstala v:$\n$APPDATA\naseapka\${APP_ID}$\n$LOCALAPPDATA\naseapka\${APP_ID}" /SD IDOK
    ${EndIf}
  ${EndIf}
SectionEnd
