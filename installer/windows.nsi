Unicode True
!include "MUI2.nsh"

Name "Guardiano EU"
OutFile "..\dist-native\Guardiano EU_1.00.02_x64-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\Guardiano EU"
InstallDirRegKey HKCU "Software\MCProjectLab\Guardiano EU" "InstallDir"
RequestExecutionLevel user

!define MUI_ABORTWARNING
!define MUI_ICON "..\src-tauri\icons\icon.ico"
!define MUI_UNICON "..\src-tauri\icons\icon.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\Guardiano EU.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Avvia Guardiano EU"
!define MUI_UNCONFIRMPAGE_TEXT_TOP "La disinstallazione rimuoverà il programma, i dati locali e i report esportati da Guardiano EU. L'operazione è definitiva."

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Italian"

Section "Guardiano EU" SEC_MAIN
  SectionIn RO
  SetOutPath "$INSTDIR"
  File "/oname=Guardiano EU.exe" "..\src-tauri\target\release\guardiano-eu.exe"
  File "/oname=Guardiano EU.ico" "..\src-tauri\icons\icon.ico"
  WriteUninstaller "$INSTDIR\Disinstalla Guardiano EU.exe"

  CreateDirectory "$SMPROGRAMS\Guardiano EU"
  CreateShortcut "$SMPROGRAMS\Guardiano EU\Guardiano EU.lnk" "$INSTDIR\Guardiano EU.exe" "" "$INSTDIR\Guardiano EU.ico" 0
  CreateShortcut "$SMPROGRAMS\Guardiano EU\Disinstalla Guardiano EU.lnk" "$INSTDIR\Disinstalla Guardiano EU.exe"
  Delete "$DESKTOP\Guardiano EU.lnk"

  WriteRegStr HKCU "Software\MCProjectLab\Guardiano EU" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Guardiano EU" "DisplayName" "Guardiano EU"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Guardiano EU" "DisplayVersion" "1.00.02"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Guardiano EU" "Publisher" "MCProjectLab"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Guardiano EU" "UninstallString" '"$INSTDIR\Disinstalla Guardiano EU.exe"'
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Guardiano EU" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Guardiano EU" "NoRepair" 1
SectionEnd

Section "Crea collegamento sul Desktop" SEC_DESKTOP
  CreateShortcut "$DESKTOP\Guardiano EU.lnk" "$INSTDIR\Guardiano EU.exe" "" "$INSTDIR\Guardiano EU.ico" 0
SectionEnd

Section "Uninstall"
  Delete "$SMPROGRAMS\Guardiano EU\Guardiano EU.lnk"
  Delete "$SMPROGRAMS\Guardiano EU\Disinstalla Guardiano EU.lnk"
  Delete "$DESKTOP\Guardiano EU.lnk"
  RMDir /r "$SMPROGRAMS\Guardiano EU"
  RMDir /r "$APPDATA\eu.mcprojectlab.guardiano\guardiano-eu"
  RMDir "$APPDATA\eu.mcprojectlab.guardiano"
  RMDir /r "$DOCUMENTS\Guardiano EU"
  DeleteRegKey HKCU "Software\MCProjectLab\Guardiano EU"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Guardiano EU"
  ExecShell "open" "https://www.mcprojectlab.com/guardiano-eu-feedback.html"
  RMDir /r "$INSTDIR"
SectionEnd
