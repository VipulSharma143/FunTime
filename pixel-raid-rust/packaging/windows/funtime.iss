#ifndef MyAppVersion
  #define MyAppVersion "0.0.1"
#endif
#ifndef StageDir
  #define StageDir "..\..\dist\windows-stage"
#endif
#ifndef OutDir
  #define OutDir "..\..\dist"
#endif
#ifndef RepoRoot
  #define RepoRoot "..\..\.."
#endif

[Setup]
AppId={{7B7E8C3A-4E1C-4C3B-9C4E-1F2E8D4F51A0}
AppName=Funtime
AppVersion={#MyAppVersion}
AppVerName=Funtime {#MyAppVersion}
AppPublisher=Funtime
AppPublisherURL=https://github.com/VipulSharma143/FunTime
AppSupportURL=https://github.com/VipulSharma143/FunTime/releases
AppUpdatesURL=https://github.com/VipulSharma143/FunTime/releases
DefaultDirName={localappdata}\Funtime\app
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir={#OutDir}
OutputBaseFilename=Funtime-Windows-x64-Setup
SetupIconFile={#RepoRoot}\pixel-raid-rust\packaging\icons\funtime.ico
UninstallDisplayIcon={app}\Funtime.exe
UninstallDisplayName=Funtime
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
ChangesEnvironment=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"
Name: "addtopath"; Description: "Add 'funtime' terminal command to your user PATH"; GroupDescription: "Terminal CLI:"

[Files]
Source: "{#StageDir}\Funtime.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\bin\funtime.exe"; DestDir: "{localappdata}\Funtime\bin"; Flags: ignoreversion
Source: "{#StageDir}\web\*"; DestDir: "{app}\web"; Flags: ignoreversion recursesubdirs createallsubdirs skipifsourcedoesntexist

[Icons]
Name: "{autoprograms}\Funtime"; Filename: "{app}\Funtime.exe"; IconFilename: "{app}\Funtime.exe"; Comment: "Play retro games in Funtime"
Name: "{autodesktop}\Funtime"; Filename: "{app}\Funtime.exe"; IconFilename: "{app}\Funtime.exe"; Comment: "Play retro games in Funtime"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Environment"; ValueType: expandsz; ValueName: "Path"; ValueData: "{olddata};{localappdata}\Funtime\bin"; Tasks: addtopath; Check: NeedsAddPath(ExpandConstant('{localappdata}\Funtime\bin'))

[UninstallDelete]
; Keep {localappdata}\Funtime\data intact so player saves survive upgrades and uninstalls
Type: filesandordirs; Name: "{localappdata}\Funtime\cache"
Type: filesandordirs; Name: "{localappdata}\Funtime\logs"
Type: dirifempty; Name: "{localappdata}\Funtime\bin"
Type: dirifempty; Name: "{localappdata}\Funtime"

[Run]
Filename: "{app}\Funtime.exe"; Description: "{cm:LaunchProgram,Funtime}"; Flags: nowait postinstall skipifsilent

[Code]
function NeedsAddPath(Param: string): boolean;
var
  OrigPath: string;
begin
  if not RegQueryStringValue(HKEY_CURRENT_USER, 'Environment', 'Path', OrigPath) then
  begin
    Result := True;
    exit;
  end;
  Result := Pos(';' + UpperCase(Param) + ';', ';' + UpperCase(OrigPath) + ';') = 0;
end;

procedure RemoveFromUserPath(Param: string);
var
  OrigPath: string;
  Target: string;
  NewPath: string;
  P: Integer;
begin
  if not RegQueryStringValue(HKEY_CURRENT_USER, 'Environment', 'Path', OrigPath) then
    exit;
  Target := ';' + Param + ';';
  NewPath := ';' + OrigPath + ';';
  P := Pos(UpperCase(Target), UpperCase(NewPath));
  if P > 0 then
  begin
    Delete(NewPath, P, Length(Target) - 1);
    if (Length(NewPath) > 0) and (NewPath[1] = ';') then
      Delete(NewPath, 1, 1);
    if (Length(NewPath) > 0) and (NewPath[Length(NewPath)] = ';') then
      Delete(NewPath, Length(NewPath), 1);
    RegWriteExpandStringValue(HKEY_CURRENT_USER, 'Environment', 'Path', NewPath);
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
    RemoveFromUserPath(ExpandConstant('{localappdata}\Funtime\bin'));
end;
