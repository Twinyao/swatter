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
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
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
en.Autostart=Start with Windows, with administrator rights
ru.Autostart=Запускать вместе с Windows, с правами администратора
en.AutostartStatus=Setting up autostart...
ru.AutostartStatus=Настройка автозапуска...

[Tasks]
Name: "autostart"; Description: "{cm:Autostart}"; Flags: unchecked

[Files]
Source: "..\target\release\swatter.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Swatter"; Filename: "{app}\swatter.exe"

[Run]
Filename: "{app}\swatter.exe"; Parameters: "--enable-autostart"; StatusMsg: "{cm:AutostartStatus}"; Flags: runhidden; Check: MustEnableAutostart
Filename: "{app}\swatter.exe"; Parameters: "--disable-autostart"; StatusMsg: "{cm:AutostartStatus}"; Flags: runhidden; Check: MustDisableAutostart
Filename: "{app}\swatter.exe"; Description: "{cm:LaunchProgram,Swatter}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "{app}\swatter.exe"; Parameters: "--disable-autostart"; Flags: runhidden; RunOnceId: "Autostart"

[Code]
const
  QuitRequest = $8005;
  CloseRequest = $0010;
  Attempts = 50;
  AttemptDelay = 100;

var
  AreTasksShown: Boolean;

function IsAutostartOn: Boolean;
begin
  Result := FileExists(ExpandConstant('{commonpf}\Swatter\autostart.xml'));
end;

function MustEnableAutostart: Boolean;
begin
  Result := WizardIsTaskSelected('autostart') or (WizardSilent and IsAutostartOn);
end;

function MustDisableAutostart: Boolean;
begin
  Result := IsAutostartOn and not MustEnableAutostart;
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

function FindSettings: HWND;
begin
  Result := FindWindowByWindowName('Swatter – Settings');
  if Result = 0 then
    Result := FindWindowByWindowName('Swatter – Настройки');
end;

procedure CloseSwatter;
var
  Attempt: Integer;
  Agent, Settings: HWND;
begin
  for Attempt := 1 to Attempts do
  begin
    Agent := FindWindowByClassName('SwatterAgent');
    Settings := FindSettings;
    if (Agent = 0) and (Settings = 0) then
      Break;
    if Agent <> 0 then
      PostMessage(Agent, QuitRequest, 0, 0)
    else
      PostMessage(Settings, CloseRequest, 0, 0);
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
    CloseSwatter;
end;
