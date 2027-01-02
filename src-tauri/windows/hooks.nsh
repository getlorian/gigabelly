; "Scan with GigaBelly" in the context menu of folders and disks, for the current user.
; The app translates the label when it starts, see explorer.rs.
!macro GIGABELLY_MENU CLASS
  WriteRegStr HKCU "Software\Classes\${CLASS}\shell\GigaBelly" "" "Scan with GigaBelly"
  WriteRegStr HKCU "Software\Classes\${CLASS}\shell\GigaBelly" "Icon" "$INSTDIR\${MAINBINARYNAME}.exe"
  WriteRegStr HKCU "Software\Classes\${CLASS}\shell\GigaBelly\command" "" '"$INSTDIR\${MAINBINARYNAME}.exe" "%1"'
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ; "bundle.publisher" would also move the registry key that remembers the install folder.
  WriteRegStr SHCTX "${UNINSTKEY}" "Publisher" "Lorian"
  ; Without it, "winget uninstall --silent" opens the window of the uninstaller.
  WriteRegStr SHCTX "${UNINSTKEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  !insertmacro GIGABELLY_MENU "Directory"
  !insertmacro GIGABELLY_MENU "Drive"
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  DeleteRegKey HKCU "Software\Classes\Directory\shell\GigaBelly"
  DeleteRegKey HKCU "Software\Classes\Drive\shell\GigaBelly"
!macroend
