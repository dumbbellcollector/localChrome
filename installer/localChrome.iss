; localChrome-setup.exe: installs for the current user, so it asks for no administrator rights.
; Build after `cargo build --release`:  iscc /DVersion=0.3.0 installer\localChrome.iss
#ifndef Version
  #error Pass the version, e.g. /DVersion=0.3.0
#endif
#ifndef Exe
  #define Exe "..\target\release\localChrome.exe"
#endif

[Setup]
; never change this id: it is how a newer setup finds the installed copy
AppId={{B1D7E0A3-52C4-4F0E-8D36-9A4C61F2705E}
AppName=localChrome
AppVersion={#Version}
DefaultDirName={localappdata}\Programs\localChrome
DisableDirPage=yes
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir=Output
OutputBaseFilename=localChrome-setup
UninstallDisplayIcon={app}\localChrome.exe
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
Name: "{autoprograms}\localChrome"; Filename: "{app}\localChrome.exe"
Name: "{autodesktop}\localChrome"; Filename: "{app}\localChrome.exe"; Tasks: desktopicon

[Registry]
; "Start with Windows" is set by localChrome itself; uninstalling clears it
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueName: "localChrome"; ValueType: none; Flags: uninsdeletevalue dontcreatekey

[Run]
Filename: "{app}\localChrome.exe"; Description: "{cm:LaunchProgram,localChrome}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "{app}\localChrome.exe"; Parameters: "--quit"; RunOnceId: "quit"

[Code]
// localChrome stays in the tray after its window closes, so the old copy is asked to save and end first
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Code: Integer;
begin
  Result := '';
  if FileExists(ExpandConstant('{app}\localChrome.exe')) then
    Exec(ExpandConstant('{app}\localChrome.exe'), '--quit', '', SW_HIDE, ewWaitUntilTerminated, Code);
end;
