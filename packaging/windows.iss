; Inno Setup script for Data Watch Desktop (Windows). Build: iscc /DAppVersion=0.2.0 packaging\windows.iss
#ifndef AppVersion
  #define AppVersion "0.2.0"
#endif

[Setup]
AppId={{8C1F6A2E-4D7B-4E59-9B0A-DA7A0A7C4D11}
AppName=Data Watch
AppVersion={#AppVersion}
AppPublisher=MUH. AS'AD HABIB
DefaultDirName={autopf}\Data Watch
DefaultGroupName=Data Watch
DisableProgramGroupPage=yes
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist
OutputBaseFilename=DataWatch-{#AppVersion}-windows-x64-setup
SetupIconFile=icon.ico
UninstallDisplayIcon={app}\data-watch.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
LicenseFile=..\LICENSE

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "id"; MessagesFile: "compiler:Languages\Indonesian.isl"

[Files]
Source: "..\target\release\data-watch.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\release\data-watch-daemon.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Data Watch"; Filename: "{app}\data-watch.exe"

[Run]
Filename: "{app}\data-watch-daemon.exe"; Parameters: "install"; Flags: runhidden waituntilterminated; StatusMsg: "Installing service..."
Filename: "{app}\data-watch.exe"; Flags: nowait postinstall skipifsilent runasoriginaluser; Description: "{cm:LaunchProgram,Data Watch}"

[UninstallRun]
Filename: "{app}\data-watch-daemon.exe"; Parameters: "uninstall"; Flags: runhidden waituntilterminated; RunOnceId: "RemoveService"

[Code]
procedure CurStepChanged(CurStep: TSetupStep);
var Code: Integer;
begin
  { Stop a running service before files are replaced during an upgrade. }
  if CurStep = ssInstall then
    Exec(ExpandConstant('{sys}\sc.exe'), 'stop DataWatch', '', SW_HIDE, ewWaitUntilTerminated, Code);
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
    RegDeleteValue(HKEY_CURRENT_USER, 'Software\Microsoft\Windows\CurrentVersion\Run', 'DataWatch');
end;
