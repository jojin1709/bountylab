; BountyLab NSIS installer hooks (see bundle.windows.nsis.installerHooks).
;
; NSIS_HOOK_POSTINSTALL:
;   - adds the install directory (which contains bountylab.exe) to PATH
;   - checks for docker.exe / podman.exe and offers to install Docker
;     Desktop via winget when neither is present
; NSIS_HOOK_PREUNINSTALL:
;   - removes that PATH entry again (clean, reversible install)
;
; This file runs with the same includes as Tauri's installer.nsi, which
; already includes LogicLib, StrFunc, WordFunc and MultiUser. Only fixed
; strings are executed - nothing here comes from a lab file.
;
; `${INSTALLMODE}` is Tauri's compile-time define ("currentUser",
; "perMachine" or "both"); the PATH hive follows it.

!include LogicLib.nsh

; StrFunc helpers: the plain versions for the installer, the `un.`
; prefixed ones for the uninstaller. (StrFunc.nsh is included by the
; template already.)
${StrStr}
${StrRep}
${UnStrRep}

!macro NSIS_HOOK_POSTINSTALL
  ; --- 1. Put the CLI on PATH -------------------------------------------
  !if "${INSTALLMODE}" == "perMachine"
    ReadRegStr $0 HKLM "SYSTEM\CurrentControlSet\Control\Session Manager\Environment" "Path"
  !else
    ReadRegStr $0 HKCU "Environment" "Path"
  !endif

  ; Appending ';' makes the check match whole entries only (no prefix hits).
  ${StrStr} $1 "$0;" "$INSTDIR;"
  ${If} $1 == ""
    ${If} $0 == ""
      StrCpy $0 "$INSTDIR"
    ${Else}
      StrCpy $0 "$0;$INSTDIR"
    ${EndIf}
    !if "${INSTALLMODE}" == "perMachine"
      WriteRegExpandStr HKLM "SYSTEM\CurrentControlSet\Control\Session Manager\Environment" "Path" "$0"
    !else
      WriteRegExpandStr HKCU "Environment" "Path" "$0"
    !endif
    ; Tell already-running processes (Explorer, terminals) about it.
    SendMessage 0xFFFF 0x001A 0 "STR:Environment" /TIMEOUT=1000
  ${EndIf}

  ; --- 2. Docker / Podman check ----------------------------------------
  IfSilent docker_done
  SearchPath $2 "docker.exe"
  SearchPath $3 "podman.exe"
  ${If} $2 == ""
  ${AndIf} $3 == ""
    MessageBox MB_YESNO|MB_ICONQUESTION \
      "Docker was not found on this computer.$\r$\n$\r$\nBountyLab needs Docker Desktop (or Podman) to run the labs.$\r$\n$\r$\nInstall Docker Desktop now using winget?" \
      IDNO docker_done
    SearchPath $4 "winget.exe"
    ${If} $4 == ""
      MessageBox MB_OK|MB_ICONINFORMATION \
        "winget is not available on this computer.$\r$\nInstall Docker Desktop from https://www.docker.com/products/docker-desktop/ instead."
    ${Else}
      DetailPrint "Installing Docker Desktop with winget…"
      nsExec::ExecToLog 'winget install -e --id Docker.DockerDesktop --accept-package-agreements --accept-source-agreements'
      Pop $5
      ${If} $5 == "0"
        MessageBox MB_OK|MB_ICONINFORMATION \
          "Docker Desktop was installed.$\r$\nA reboot may be required before the labs can run."
      ${Else}
        MessageBox MB_OK|MB_ICONEXCLAMATION \
          "The Docker Desktop install did not complete (winget exit code $5).$\r$\nYou can retry from a terminal: winget install -e --id Docker.DockerDesktop"
      ${EndIf}
    ${EndIf}
  ${EndIf}
  docker_done:
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ; --- remove the CLI directory from PATH (reverses POSTINSTALL) --------
  !if "${INSTALLMODE}" == "perMachine"
    ReadRegStr $0 HKLM "SYSTEM\CurrentControlSet\Control\Session Manager\Environment" "Path"
  !else
    ReadRegStr $0 HKCU "Environment" "Path"
  !endif

  StrCpy $1 "$0"
  ${UnStrRep} $1 "$1" ";$INSTDIR" ""
  ${UnStrRep} $1 "$1" "$INSTDIR;" ""
  ${UnStrRep} $1 "$1" "$INSTDIR" ""

  ${If} $1 != $0
    !if "${INSTALLMODE}" == "perMachine"
      WriteRegExpandStr HKLM "SYSTEM\CurrentControlSet\Control\Session Manager\Environment" "Path" "$1"
    !else
      WriteRegExpandStr HKCU "Environment" "Path" "$1"
    !endif
    SendMessage 0xFFFF 0x001A 0 "STR:Environment" /TIMEOUT=1000
  ${EndIf}
!macroend
