#define AppName "Guard-OS"
#define AppVersion "0.1.0"

[Setup]
AppId={{B090B88A-3E49-4E9D-9E1E-17B17DAD40E8}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher=Guard-OS
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
UninstallDisplayIcon={app}\guard-os.ico
SetupIconFile=installer\guard-os.ico
OutputDir=target\installer
OutputBaseFilename=Guard-OS-Setup-{#AppVersion}
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=admin
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Dirs]
Name: "{app}\recordings"; Permissions: users-modify
Name: "{app}\compressed"; Permissions: users-modify

[Files]
Source: "target\release\guard-os.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "installer\guard-os.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "installer\windivert\x64\WinDivert.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "installer\windivert\x64\WinDivert64.sys"; DestDir: "{app}"; Flags: ignoreversion
Source: "installer\windivert\LICENSE"; DestDir: "{app}"; DestName: "WinDivert-LICENSE.txt"; Flags: ignoreversion

[Icons]
Name: "{group}\Guard-OS"; Filename: "{app}\guard-os.exe"; IconFilename: "{app}\guard-os.ico"; WorkingDir: "{app}"
Name: "{autodesktop}\Guard-OS"; Filename: "{app}\guard-os.exe"; IconFilename: "{app}\guard-os.ico"; WorkingDir: "{app}"; Tasks: desktopicon

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional shortcuts:"

[Registry]
Root: HKCU; Subkey: "Software\Classes\AppUserModelId\Guard-OS"; ValueType: string; ValueName: "DisplayName"; ValueData: "Guard-OS"; Flags: uninsdeletekey
Root: HKLM; Subkey: "Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers"; ValueType: string; ValueName: "{app}\guard-os.exe"; ValueData: "~ RUNASADMIN"; Flags: uninsdeletevalue

[Code]
var
  ModulateKeyPage: TInputQueryWizardPage;

procedure InitializeWizard;
begin
  ModulateKeyPage := CreateInputQueryPage(wpSelectDir,
    'Modulate API key', 'Configure audio analysis',
    'Enter the Modulate API key Guard-OS will use. The key is saved for the installing Windows user.');
  ModulateKeyPage.Add('API key:', True);
end;

function NextButtonClick(CurPageID: Integer): Boolean;
begin
  Result := True;
  if CurPageID = ModulateKeyPage.ID then
  begin
    if Trim(ModulateKeyPage.Values[0]) = '' then
    begin
      MsgBox('Enter a Modulate API key to continue.', mbError, MB_OK);
      Result := False;
    end;
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  ConfigDir: string;
begin
  if CurStep = ssPostInstall then
  begin
    ConfigDir := ExpandConstant('{localappdata}\Guard-OS');
    if not ForceDirectories(ConfigDir) then
      RaiseException('Could not create the Guard-OS configuration directory.');
    if not SaveStringToFile(ConfigDir + '\modulate_api_key',
      Trim(ModulateKeyPage.Values[0]), False) then
      RaiseException('Could not save the Modulate API key.');
  end;
end;
