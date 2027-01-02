; **************************************************************************** ;
;                                                                              ;
;   File:    packaging/windows/installer.iss                                   ;
;   By:      onurdrsn <github.com/onurdrsn>                                    ;
;   Created: 2026/12/28                                                        ;
;   Project: control-panel                                                     ;
;   Purpose: Inno Setup script — Security Manager installer (.exe) with the    ;
;            GUI and its helper side by side, Start menu and desktop entries   ;
;                                                                              ;
; **************************************************************************** ;
; The publisher is the repository variable MSIX_PUBLISHER_NAME, passed as an environment variable.
; iscc /DVersion=1.0.1 /DBin=..\..\target\release /DOut=..\..\dist installer.iss

#ifndef Version
  #define Version "0.0.0"
#endif
#ifndef Bin
  #define Bin "..\..\target\release"
#endif
#ifndef Out
  #define Out "..\..\dist"
#endif
#define Publisher GetEnv("MSIX_PUBLISHER_NAME")
#if Publisher == ""
  #error MSIX_PUBLISHER_NAME is not set
#endif

[Setup]
AppId={{6E0C3C1B-5B7E-4E43-9D35-0F1E4C2B9A11}
AppName=Security Manager
AppVersion={#Version}
AppPublisher={#Publisher}
VersionInfoVersion={#Version}
VersionInfoCompany={#Publisher}
AppPublisherURL=https://github.com/onurdrsn/control-panel
DefaultDirName={autopf}\Security Manager
DefaultGroupName=Security Manager
UninstallDisplayIcon={app}\control-panel.exe
OutputDir={#Out}
OutputBaseFilename=SecurityManager-{#Version}-windows-x64-setup
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=admin
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Languages]
Name: "tr"; MessagesFile: "compiler:Languages\Turkish.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "{#Bin}\control-panel.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Bin}\control-panel-helper.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Security Manager"; Filename: "{app}\control-panel.exe"
Name: "{group}\{cm:UninstallProgram,Security Manager}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\Security Manager"; Filename: "{app}\control-panel.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\control-panel.exe"; Description: "{cm:LaunchProgram,Security Manager}"; Flags: nowait postinstall skipifsilent
