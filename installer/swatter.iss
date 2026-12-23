[Setup]
AppId={{7B1E3C52-9A4D-4E0B-8F6C-2D5A71C0E9B4}
AppName=Swatter
AppVersion={#Version}
AppVerName=Swatter {#Version}
AppPublisher=Twinyao
AppPublisherURL=https://github.com/Twinyao/swatter
VersionInfoVersion={#Version}
DefaultDirName={autopf}\Swatter
DisableProgramGroupPage=yes
PrivilegesRequired=admin
SetupArchitecture=x64
MinVersion=10.0
CloseApplications=no
UsePreviousTasks=no
WizardStyle=modern dynamic windows11
ShowLanguageDialog=auto
SetupIconFile=swatter.ico
UninstallDisplayIcon={app}\swatter.exe
UninstallDisplayName=Swatter
SolidCompression=yes
OutputDir=..\target\installer
OutputBaseFilename=swatter-setup

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"

[CustomMessages]
en.Autostart=Start with Windows
ru.Autostart=Запускать вместе с Windows

[Tasks]
Name: "autostart"; Description: "{cm:Autostart}"; Flags: unchecked

[Files]
Source: "..\target\release\swatter.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Swatter"; Filename: "{app}\swatter.exe"

[Run]
Filename: "{app}\swatter.exe"; Parameters: "--enable-autostart"; Flags: runhidden runasoriginaluser; Tasks: autostart
Filename: "{app}\swatter.exe"; Parameters: "--disable-autostart"; Flags: runhidden runasoriginaluser; Tasks: not autostart; Check: IsAutostartOn and not WizardSilent
Filename: "{app}\swatter.exe"; Description: "{cm:LaunchProgram,Swatter}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "{app}\swatter.exe"; Parameters: "--disable-autostart"; Flags: runhidden; RunOnceId: "Autostart"

[Code]
const
  StartupCommands = 'Software\Microsoft\Windows\CurrentVersion\Run';
  StartupSwitches = 'Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run';
  CloseRequest = $0010;
  Attempts = 50;
  AttemptDelay = 100;

var
  AreTasksShown: Boolean;

function IsAutostartOn: Boolean;
var
  Switch: AnsiString;
begin
  Result := RegValueExists(HKEY_CURRENT_USER, StartupCommands, 'Swatter');
  if RegQueryBinaryValue(HKEY_CURRENT_USER, StartupSwitches, 'Swatter', Switch) then
    Result := Result and ((Ord(Switch[1]) and 1) = 0);
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  if (CurPageID = wpSelectTasks) and not AreTasksShown then
  begin
    AreTasksShown := True;
    if IsAutostartOn then
      WizardSelectTasks('autostart');
  end;
end;

function FindSwatter: HWND;
begin
  Result := FindWindowByClassName('SwatterAgent');
  if Result = 0 then
    Result := FindWindowByWindowName('Swatter – Settings');
  if Result = 0 then
    Result := FindWindowByWindowName('Swatter – Настройки');
end;

procedure CloseSwatter;
var
  Attempt: Integer;
  Window: HWND;
begin
  for Attempt := 1 to Attempts do
  begin
    Window := FindSwatter;
    if Window = 0 then
      Break;
    PostMessage(Window, CloseRequest, 0, 0);
    Sleep(AttemptDelay);
  end;
  Sleep(AttemptDelay);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  CloseSwatter;
  Result := '';
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
  begin
    CloseSwatter;
    DelTree(ExpandConstant('{userappdata}\Swatter'), True, True, True);
  end;
end;
