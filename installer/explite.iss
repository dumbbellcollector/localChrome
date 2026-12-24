; explite-setup.exe: installs for the current user, so it asks for no administrator rights.
; Build after `cargo build --release`:  iscc /DVersion=0.3.0 installer\explite.iss
#ifndef Version
  #error Pass the version, e.g. /DVersion=0.3.0
#endif
#ifndef Exe
  #define Exe "..\target\release\explite.exe"
#endif

[Setup]
; never change this id: it is how a newer setup finds the installed copy
AppId={{6C0F4B52-7A5E-4B39-9E0B-3E1B7C5D2A84}
AppName=explite
AppVersion={#Version}
DefaultDirName={localappdata}\Programs\explite
DisableDirPage=yes
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir=Output
OutputBaseFilename=explite-setup
UninstallDisplayIcon={app}\explite.exe
WizardStyle=modern
SolidCompression=yes
CloseApplications=no

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
#if FileExists(AddBackslash(CompilerPath) + "Languages\Korean.isl")
Name: "ko"; MessagesFile: "compiler:Languages\Korean.isl"
#endif

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked

[Files]
Source: "{#Exe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\THIRD-PARTY-NOTICES.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\explite"; Filename: "{app}\explite.exe"
Name: "{autodesktop}\explite"; Filename: "{app}\explite.exe"; Tasks: desktopicon

[Registry]
; "Start with Windows" is set by explite itself; uninstalling clears it
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueName: "explite"; ValueType: none; Flags: uninsdeletevalue dontcreatekey

[Run]
Filename: "{app}\explite.exe"; Description: "{cm:LaunchProgram,explite}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "{app}\explite.exe"; Parameters: "--quit"; RunOnceId: "quit"

[Code]
// explite stays in the tray after its window closes, so the old copy is asked to save and end first
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Code: Integer;
begin
  Result := '';
  if FileExists(ExpandConstant('{app}\explite.exe')) then
    Exec(ExpandConstant('{app}\explite.exe'), '--quit', '', SW_HIDE, ewWaitUntilTerminated, Code);
end;
