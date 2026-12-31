; Adds Decant to the right-click menu on install, and takes it out on uninstall.
!macro NSIS_HOOK_POSTINSTALL
  ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --menu-install'
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ${If} $UpdateMode = 1
    ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --menu-remove'
  ${Else}
    ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --menu-forget'
  ${EndIf}
!macroend
