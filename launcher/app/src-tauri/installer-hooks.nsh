; BountyLab NSIS installer hooks (see bundle.windows.nsis.installerHooks).
;
; PATH is NOT edited with NSIS string variables anymore: NSIS strings are
; limited to 1024 characters (a long PATH would be truncated), and the old
; StrRep-based removal could delete $INSTDIR when it appeared inside another
; entry. Instead a tiny PowerShell script is written to $PLUGINSDIR at
; install time and run with [Environment]::SetEnvironmentVariable, which
; handles long values and exact entry matching.
;
; NSIS_HOOK_POSTINSTALL:
;   - adds the install directory (which contains bountylab.exe) to PATH
;   - checks for docker.exe / podman.exe and offers to install Docker
;     Desktop via winget when neither is present
; NSIS_HOOK_PREUNINSTALL:
;   - removes exactly that PATH entry again
;
; `${INSTALLMODE}` is Tauri's compile-time define ("currentUser",
; "perMachine" or "both"); the PATH hive follows it.

!include LogicLib.nsh

!macro NSIS_HOOK_POSTINSTALL
  !if "${INSTALLMODE}" == "perMachine"
    StrCpy $R1 "Machine"
  !else
    StrCpy $R1 "User"
  !endif

  ; --- 1. Put the CLI on PATH (PowerShell, no 1024-char limit) ----------
  DetailPrint "Adding $INSTDIR to PATH…"
  FileOpen $R2 "$PLUGINSDIR\path-add.ps1" w
  FileWrite $R2 "$$scope = '$R1'$\r$\n"
  FileWrite $R2 "$$dir = '$INSTDIR'$\r$\n"
  FileWrite $R2 "$$p = [Environment]::GetEnvironmentVariable('Path', $$scope)$\r$\n"
  FileWrite $R2 "$$entries = @($$p -split ';' | Where-Object { $$_ -ne '' })$\r$\n"
  FileWrite $R2 "if ($$entries -notcontains $$dir) {$\r$\n"
  FileWrite $R2 "  $$entries += $$dir$\r$\n"
  FileWrite $R2 "  [Environment]::SetEnvironmentVariable('Path', ($$entries -join ';'), $$scope)$\r$\n"
  FileWrite $R2 "}$\r$\n"
  FileClose $R2
  nsExec::ExecToLog 'powershell -NoProfile -ExecutionPolicy Bypass -File "$PLUGINSDIR\path-add.ps1"'
  Pop $R3
  ${If} $R3 != "0"
    DetailPrint "PATH update skipped (PowerShell exit $R3) - add $INSTDIR manually if you need bountylab on PATH"
  ${EndIf}
  ; Tell already-running processes (Explorer, terminals) about it.
  SendMessage 0xFFFF 0x001A 0 "STR:Environment" /TIMEOUT=1000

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
  !if "${INSTALLMODE}" == "perMachine"
    StrCpy $R1 "Machine"
  !else
    StrCpy $R1 "User"
  !endif

  ; --- remove exactly this PATH entry (reverses POSTINSTALL) ------------
  FileOpen $R2 "$PLUGINSDIR\path-remove.ps1" w
  FileWrite $R2 "$$scope = '$R1'$\r$\n"
  FileWrite $R2 "$$dir = '$INSTDIR'$\r$\n"
  FileWrite $R2 "$$p = [Environment]::GetEnvironmentVariable('Path', $$scope)$\r$\n"
  FileWrite $R2 "$$entries = @($$p -split ';' | Where-Object { $$_ -ne '' -and $$_ -ne $$dir })$\r$\n"
  FileWrite $R2 "[Environment]::SetEnvironmentVariable('Path', ($$entries -join ';'), $$scope)$\r$\n"
  FileClose $R2
  nsExec::ExecToLog 'powershell -NoProfile -ExecutionPolicy Bypass -File "$PLUGINSDIR\path-remove.ps1"'
  Pop $R3
  SendMessage 0xFFFF 0x001A 0 "STR:Environment" /TIMEOUT=1000
!macroend
