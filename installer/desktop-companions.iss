; Desktop Companions installer. Build:
;   iscc /DAppVersion=x.y.z /DBinDir=<staged files> /DOutDir=<dir> installer\desktop-companions.iss
; Normally driven by scripts\release.ps1, which stages BinDir: the three exes,
; assets\{animals,accessories,items} for the settings window and THIRD_PARTY_LICENSES.txt
; (scripts\third-party-notices.ps1).
#ifndef AppVersion
  #error Pass /DAppVersion=x.y.z
#endif
#ifndef BinDir
  #error Pass /DBinDir=path\to\staged\files (scripts\release.ps1)
#endif
#ifndef OutDir
  #define OutDir "."
#endif

[Setup]
AppId={{CF1230C0-B194-4ED9-BCD5-7026DF01C27F}
AppName=Desktop Companions
AppVersion={#AppVersion}
AppPublisher=Jonas Leiner
AppPublisherURL=https://github.com/MinecollYT/desktop-companions
AppSupportURL=https://github.com/MinecollYT/desktop-companions/issues
AppUpdatesURL=https://github.com/MinecollYT/desktop-companions/releases
AppCopyright=Copyright 2026 Jonas Leiner
VersionInfoVersion={#AppVersion}
VersionInfoProductVersion={#AppVersion}
VersionInfoDescription=Desktop Companions Setup
DefaultDirName={autopf}\Desktop Companions
; Per-user by default (%LOCALAPPDATA%\Programs\Desktop Companions); the dialog offers all-users.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
DisableDirPage=no
DisableProgramGroupPage=yes
DefaultGroupName=Desktop Companions
UninstallDisplayIcon={app}\companions.exe
OutputDir={#OutDir}
OutputBaseFilename=DesktopCompanions-Setup-{#AppVersion}
SetupIconFile=..\assets\icon\app.ico
LicenseFile=..\LICENSE
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ArchitecturesInstallIn64BitMode=x64compatible
ArchitecturesAllowed=x64compatible
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "german"; MessagesFile: "compiler:Languages\German.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "french"; MessagesFile: "compiler:Languages\French.isl"
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"
Name: "japanese"; MessagesFile: "compiler:Languages\Japanese.isl"
Name: "korean"; MessagesFile: "compiler:Languages\Korean.isl"
; The README also comes in Simplified and Traditional Chinese, but Inno Setup ships
; no Chinese messages, so Setup is in English there.

[CustomMessages]
english.Autostart=Start Desktop Companions with Windows
german.Autostart=Desktop Companions mit Windows starten
spanish.Autostart=Iniciar Desktop Companions con Windows
french.Autostart=Lancer Desktop Companions au démarrage de Windows
brazilianportuguese.Autostart=Iniciar o Desktop Companions com o Windows
russian.Autostart=Запускать Desktop Companions вместе с Windows
japanese.Autostart=Windows の起動時に Desktop Companions を開始する
korean.Autostart=Windows 시작 시 Desktop Companions 실행
english.RemoveSettings=Also remove your Desktop Companions settings and save game (coins, items, achievements) (%1)?
german.RemoveSettings=Auch die Einstellungen und den Spielstand von Desktop Companions (Münzen, Items, Erfolge) entfernen (%1)?
spanish.RemoveSettings=¿Eliminar también los ajustes y la partida guardada de Desktop Companions (monedas, objetos, logros) (%1)?
french.RemoveSettings=Supprimer aussi les paramètres et la sauvegarde de Desktop Companions (pièces, objets, succès) (%1) ?
brazilianportuguese.RemoveSettings=Remover também as configurações e o progresso salvo do Desktop Companions (moedas, itens, conquistas) (%1)?
russian.RemoveSettings=Удалить также настройки и сохранение Desktop Companions (монеты, предметы, достижения) (%1)?
japanese.RemoveSettings=Desktop Companions の設定とセーブデータ（コイン、アイテム、実績）も削除しますか (%1)?
korean.RemoveSettings=Desktop Companions 설정과 저장 데이터(코인, 아이템, 업적)도 제거하시겠습니까(%1)?

[Tasks]
; The checkbox shows the current state on an upgrade (see CurPageChanged). Silent
; updates never change it: the app's own setting stays in charge.
Name: "autostart"; Description: "{cm:Autostart}"; Flags: unchecked
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#BinDir}\companions.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#BinDir}\companions-settings.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#BinDir}\companions-update.exe"; DestDir: "{app}"; Flags: ignoreversion
; The settings window reads these PNGs from disk; companions.exe has its own copy built in.
Source: "{#BinDir}\assets\*"; DestDir: "{app}\assets"; Flags: ignoreversion recursesubdirs createallsubdirs
; Licenses: our own and the texts of every linked crate and bundled font.
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "{#BinDir}\THIRD_PARTY_LICENSES.txt"; DestDir: "{app}"; Flags: ignoreversion

[InstallDelete]
; Sprites removed in a newer version must not linger in the settings window.
Type: filesandordirs; Name: "{app}\assets"

[Icons]
Name: "{autoprograms}\Desktop Companions"; Filename: "{app}\companions.exe"
Name: "{autodesktop}\Desktop Companions"; Filename: "{app}\companions.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\companions.exe"; Description: "{cm:LaunchProgram,Desktop Companions}"; Flags: nowait postinstall skipifsilent; Check: not RelaunchRequested
; In-app update (companions-update.exe passes /RELAUNCH=1): start the pets again even
; when silent, as the user who started Setup, never elevated.
Filename: "{app}\companions.exe"; Flags: nowait runasoriginaluser; Check: RelaunchRequested

[Code]
const
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';
  // Value name the app uses itself (AUTOSTART_NAME in crates/pets/src/app.rs).
  RunName = 'DesktopCompanions';
  // Window class and title of the hidden main window of companions.exe and the
  // message that makes it save and quit (WM_UPDATE_QUIT, crates/updater/src/pets.rs).
  PetsClass = 'DesktopCompanions';
  PetsTitle = 'Desktop Companions';
  WM_UPDATE_QUIT = $8002;
  WM_CLOSE = $0010;
  SYNCHRONIZE = $00100000;
  PROCESS_TERMINATE = $0001;
  PROCESS_QUERY_LIMITED_INFORMATION = $1000;
  WAIT_OBJECT_0 = 0;
  STOP_TIMEOUT_MS = 10000;

function EnumWindows(lpEnumFunc: LongWord; lParam: LongInt): BOOL;
  external 'EnumWindows@user32.dll stdcall';
function GetWindowThreadProcessId(hWnd: HWND; var lpdwProcessId: DWORD): DWORD;
  external 'GetWindowThreadProcessId@user32.dll stdcall';
function GetClassName(hWnd: HWND; lpClassName: String; nMaxCount: Integer): Integer;
  external 'GetClassNameW@user32.dll stdcall';
function GetWindowText(hWnd: HWND; lpString: String; nMaxCount: Integer): Integer;
  external 'GetWindowTextW@user32.dll stdcall';
function IsWindowVisible(hWnd: HWND): BOOL;
  external 'IsWindowVisible@user32.dll stdcall';
function OpenProcess(dwDesiredAccess: DWORD; bInheritHandle: BOOL; dwProcessId: DWORD): THandle;
  external 'OpenProcess@kernel32.dll stdcall';
function QueryFullProcessImageName(hProcess: THandle; dwFlags: DWORD; lpExeName: String; var lpdwSize: DWORD): BOOL;
  external 'QueryFullProcessImageNameW@kernel32.dll stdcall';
function WaitForSingleObject(hHandle: THandle; dwMilliseconds: DWORD): DWORD;
  external 'WaitForSingleObject@kernel32.dll stdcall';
function TerminateProcess(hProcess: THandle; uExitCode: LongWord): BOOL;
  external 'TerminateProcess@kernel32.dll stdcall';
function CloseHandle(hObject: THandle): BOOL;
  external 'CloseHandle@kernel32.dll stdcall';
function GetTickCount: DWORD;
  external 'GetTickCount@kernel32.dll stdcall';

var
  StopDir: String;
  StopPids: array of DWORD;
  StopHandles: array of THandle;
  AutostartShown: Boolean;

function RelaunchRequested(): Boolean;
begin
  // Only the exact value 1 counts; the value itself is never passed on.
  Result := ExpandConstant('{param:RELAUNCH|0}') = '1';
end;

function DataDir(): String;
begin
  // Same lookup as the app (crates/core/src/paths.rs): DESKTOP_COMPANIONS_DIR, else
  // %APPDATA%\DesktopCompanions.
  Result := GetEnv('DESKTOP_COMPANIONS_DIR');
  if Result = '' then
    Result := ExpandConstant('{userappdata}\DesktopCompanions');
end;

function CacheDir(): String;
begin
  // Update downloads and update.log of companions-update.exe.
  Result := ExpandConstant('{localappdata}\DesktopCompanions');
end;

// --- Stopping our own processes ----------------------------------------------------

function ImageOf(Pid: DWORD; var Handle: THandle): String;
var
  Len: DWORD;
begin
  Result := '';
  Handle := OpenProcess(SYNCHRONIZE or PROCESS_TERMINATE or PROCESS_QUERY_LIMITED_INFORMATION, False, Pid);
  if Handle = 0 then
    exit;
  Len := 1024;
  SetLength(Result, Len);
  if QueryFullProcessImageName(Handle, 0, Result, Len) then
    SetLength(Result, Len)
  else
    Result := '';
end;

function Tracked(Pid: DWORD): Boolean;
var
  I: Integer;
begin
  Result := False;
  for I := 0 to GetArrayLength(StopPids) - 1 do
    if StopPids[I] = Pid then
    begin
      Result := True;
      exit;
    end;
end;

function WindowText(Wnd: HWND; IsClass: Boolean): String;
var
  N: Integer;
begin
  SetLength(Result, 256);
  if IsClass then
    N := GetClassName(Wnd, Result, 256)
  else
    N := GetWindowText(Wnd, Result, 256);
  SetLength(Result, N);
end;

function StopWindowProc(Wnd: HWND; Param: LongInt): BOOL;
var
  Pid: DWORD;
  Handle: THandle;
  Image, Name: String;
  N: Integer;
begin
  Result := True;
  GetWindowThreadProcessId(Wnd, Pid);
  if Pid = 0 then
    exit;
  Handle := 0;
  Image := Lowercase(ImageOf(Pid, Handle));
  if Handle = 0 then
    exit;
  Name := '';
  // Only processes started from this installation; a dev build elsewhere stays.
  if Image = Lowercase(AddBackslash(StopDir) + 'companions.exe') then
  begin
    if (WindowText(Wnd, True) = PetsClass) and (WindowText(Wnd, False) = PetsTitle) then
    begin
      // Save and quit, without starting a waiting update on the way out.
      PostMessage(Wnd, WM_UPDATE_QUIT, 0, 0);
      Name := 'companions.exe';
    end;
  end
  else if Image = Lowercase(AddBackslash(StopDir) + 'companions-settings.exe') then
  begin
    if IsWindowVisible(Wnd) then
    begin
      PostMessage(Wnd, WM_CLOSE, 0, 0);
      Name := 'companions-settings.exe';
    end;
  end;
  if (Name <> '') and not Tracked(Pid) then
  begin
    N := GetArrayLength(StopPids);
    SetArrayLength(StopPids, N + 1);
    SetArrayLength(StopHandles, N + 1);
    StopPids[N] := Pid;
    StopHandles[N] := Handle;
    Log('Asked ' + Name + ' (pid ' + IntToStr(Pid) + ') to quit');
  end
  else
    CloseHandle(Handle);
end;

// Asks companions.exe and companions-settings.exe running from Dir to save and quit,
// waits for them and ends what is left after the timeout.
procedure StopOurProcesses(Dir: String);
var
  I: Integer;
  Start, Left: DWORD;
begin
  if Dir = '' then
    exit;
  StopDir := RemoveBackslashUnlessRoot(Dir);
  SetArrayLength(StopPids, 0);
  SetArrayLength(StopHandles, 0);
  EnumWindows(CreateCallback(@StopWindowProc), 0);
  Start := GetTickCount;
  for I := 0 to GetArrayLength(StopHandles) - 1 do
  begin
    Left := 0;
    if GetTickCount - Start < STOP_TIMEOUT_MS then
      Left := STOP_TIMEOUT_MS - (GetTickCount - Start);
    if WaitForSingleObject(StopHandles[I], Left) <> WAIT_OBJECT_0 then
    begin
      Log('pid ' + IntToStr(StopPids[I]) + ' did not quit in time, ending it');
      TerminateProcess(StopHandles[I], 1);
      WaitForSingleObject(StopHandles[I], 5000);
    end;
    CloseHandle(StopHandles[I]);
  end;
  SetArrayLength(StopPids, 0);
  SetArrayLength(StopHandles, 0);
end;

// --- Autostart -------------------------------------------------------------------------

function RunCommand(): String;
begin
  // Same format as current_exe_command() in crates/desktop/src/system.rs.
  Result := '"' + ExpandConstant('{app}\companions.exe') + '"';
end;

function AutostartIsOurs(): Boolean;
var
  Value: String;
begin
  Result := RegQueryStringValue(HKCU, RunKey, RunName, Value) and
            (CompareText(Value, RunCommand()) = 0);
end;

// Sets the top-level key `autostart` in config.toml. The app removes a Run entry
// whose setting is off, so the registry alone would not last.
procedure SetConfigAutostart(Enabled: Boolean);
var
  Path, Line, Value: String;
  Text: AnsiString;
  I, J, InsertAt: Integer;
  Found: Boolean;
begin
  Path := AddBackslash(DataDir()) + 'config.toml';
  if Enabled then Value := 'true' else Value := 'false';
  Text := '';
  if FileExists(Path) then
  begin
    // Raw bytes: the file is UTF-8 and only ASCII is touched here.
    if not LoadStringFromFile(Path, Text) then
    begin
      Log('Could not read ' + Path);
      exit;
    end;
  end
  else if not Enabled then
    exit; // Off is the default.
  Found := False;
  InsertAt := Length(Text) + 1;
  I := 1;
  while I <= Length(Text) do
  begin
    J := I;
    while (J <= Length(Text)) and (Text[J] <> #10) do
      J := J + 1;
    Line := Trim(Copy(Text, I, J - I));
    if (Length(Line) > 0) and (Line[1] = '[') then
    begin
      // Tables start here; top-level keys must come before them.
      InsertAt := I;
      break;
    end;
    if (Copy(Line, 1, 9) = 'autostart') and (Pos('=', Line) > 0) and
       (Trim(Copy(Line, 10, Pos('=', Line) - 10)) = '') then
    begin
      Delete(Text, I, J - I);
      Insert('autostart = ' + Value, Text, I);
      Found := True;
      break;
    end;
    I := J + 1;
  end;
  if not Found then
  begin
    if (InsertAt > Length(Text)) and (Length(Text) > 0) and (Text[Length(Text)] <> #10) then
      Text := Text + #10;
    Insert('autostart = ' + Value + #10, Text, InsertAt);
  end;
  ForceDirectories(ExtractFileDir(Path));
  if not SaveStringToFile(Path, Text, False) then
    Log('Could not write ' + Path);
end;

procedure ApplyAutostart(Enabled: Boolean);
begin
  if Enabled then
  begin
    SetConfigAutostart(True);
    RegWriteStringValue(HKCU, RunKey, RunName, RunCommand());
  end
  else
  begin
    SetConfigAutostart(False);
    if AutostartIsOurs() then
      RegDeleteValue(HKCU, RunKey, RunName);
  end;
end;

// First install: start the app in the language Setup ran in (the app knows de and en).
procedure SeedConfig();
var
  Path, Lang: String;
begin
  Path := AddBackslash(DataDir()) + 'config.toml';
  if FileExists(Path) then
    exit;
  if ActiveLanguage() = 'german' then Lang := 'de' else Lang := 'en';
  ForceDirectories(DataDir());
  if not SaveStringToFile(Path, 'language = "' + Lang + '"' + #10, False) then
    Log('Could not write ' + Path);
end;

// --- Setup events ----------------------------------------------------------------------

procedure CurPageChanged(CurPageID: Integer);
begin
  // On an upgrade show the real state, not the remembered choice: the user may have
  // changed it in the app since. /TASKS and /MERGETASKS on the command line win.
  if (CurPageID = wpSelectTasks) and not AutostartShown then
  begin
    AutostartShown := True;
    if (WizardForm.PrevAppDir = '') or (ExpandConstant('{param:TASKS|*}') <> '*') or
       (ExpandConstant('{param:MERGETASKS|*}') <> '*') then
      exit;
    if AutostartIsOurs() then
      WizardSelectTasks('autostart')
    else
      WizardSelectTasks('!autostart');
  end;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  // Let the pets save before files are replaced (an in-app update has stopped them
  // already). Restart Manager handles anything else that holds a file.
  StopOurProcesses(WizardDirValue());
  Result := '';
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Fresh: Boolean;
begin
  if CurStep = ssPostInstall then
  begin
    Fresh := not FileExists(AddBackslash(DataDir()) + 'config.toml');
    // Silent updates keep the app's own setting; a silent first install with
    // /TASKS=autostart still gets it.
    if not WizardSilent() or Fresh then
    begin
      SeedConfig();
      if WizardSilent() then
      begin
        if WizardIsTaskSelected('autostart') then
          ApplyAutostart(True);
      end
      else
        ApplyAutostart(WizardIsTaskSelected('autostart'));
    end;
  end;
end;

// --- Uninstall -------------------------------------------------------------------------

procedure RemoveAppData(Dir: String);
var
  FindRec: TFindRec;
begin
  // Only our own files: DESKTOP_COMPANIONS_DIR may point at a shared folder. Mods and
  // the meme folder hold the user's own files; they go only when empty.
  DeleteFile(Dir + '\config.toml');
  DeleteFile(Dir + '\save.toml');
  DeleteFile(Dir + '\states.log');
  DeleteFile(Dir + '\prof.log');
  if FindFirst(Dir + '\*.toml.tmp', FindRec) then
  try
    repeat
      if (FindRec.Attributes and FILE_ATTRIBUTE_DIRECTORY) = 0 then
        DeleteFile(Dir + '\' + FindRec.Name);
    until not FindNext(FindRec);
  finally
    FindClose(FindRec);
  end;
  RemoveDir(Dir + '\mods');
  RemoveDir(Dir + '\memes');
  RemoveDir(Dir); // only succeeds when empty
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Dir: String;
begin
  if CurUninstallStep = usUninstall then
  begin
    // The pets save on the way out, so they go before their files are deleted.
    StopOurProcesses(ExpandConstant('{app}'));
    if AutostartIsOurs() then
      RegDeleteValue(HKCU, RunKey, RunName);
    // Settings and save game stay unless the user ticks yes; silent uninstalls keep them.
    Dir := DataDir();
    if not UninstallSilent() and
       (FileExists(Dir + '\config.toml') or FileExists(Dir + '\save.toml')) and
       (MsgBox(FmtMessage(CustomMessage('RemoveSettings'), [Dir]), mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES) then
      RemoveAppData(Dir);
  end
  else if CurUninstallStep = usPostUninstall then
  begin
    // Downloaded updates and the update log are useless without the app.
    Dir := CacheDir();
    DelTree(Dir + '\updates', True, True, True);
    DeleteFile(Dir + '\update.log');
    RemoveDir(Dir);
  end;
end;
