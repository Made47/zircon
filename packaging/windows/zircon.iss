; Instalator Windows dla Zircon XIII (Inno Setup 6.5+ / 7).
; Pliki języków są w lang\ (z Inno Setup 7.2, rumuński nieoficjalny), żeby instalator
; miał wszystkie 15 języków niezależnie od wersji Inno Setup zainstalowanej na komputerze budującym.
;
; Budowanie (robi to GitHub Actions, patrz .github/workflows/build.yml):
;   iscc /DAppVersion=1.2.0 /DArch=x86_64 /DSourceDir=..\..\zircon-windows-x86_64 /O..\.. zircon.iss
;
;   AppVersion - wersja programu (z Cargo.toml)
;   Arch       - x86_64 albo arm64
;   SourceDir  - katalog z zircon-gui.exe, zirconctl.exe i plikami Qt (po windeployqt)
;   VCRedist   - (opcjonalnie) ścieżka do vc_redist.<arch>.exe; instalator uruchomi go,
;                jeśli w systemie brakuje aktualnego Microsoft Visual C++ Runtime
;
; Domyślnie instalacja dla bieżącego użytkownika (bez uprawnień administratora) do
; %LOCALAPPDATA%\Programs\Zircon XIII; na pierwszej stronie można wybrać instalację dla wszystkich.

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef Arch
  #define Arch "x86_64"
#endif
#ifndef SourceDir
  #define SourceDir "..\..\zircon-windows-" + Arch
#endif

#if Arch == "arm64"
  #define InnoArch "arm64"
  #define VCArch "arm64"
#else
  #define InnoArch "x64compatible"
  #define VCArch "x64"
#endif

#define AppName "Zircon XIII"
#define AppExe "zircon-gui.exe"
#define AppUrl "https://github.com/Made47/zircon"

[Setup]
; Stały identyfikator - nie zmieniać (po nim Windows rozpoznaje aktualizację tej samej aplikacji).
AppId={{85E1A070-E9B1-437D-9FA3-4F3611732A57}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=Made47
AppPublisherURL={#AppUrl}
AppSupportURL={#AppUrl}/issues
AppUpdatesURL={#AppUrl}/releases
AppComments=Genesis Zircon XIII – mouse settings
VersionInfoVersion={#AppVersion}
VersionInfoProductName={#AppName}
VersionInfoDescription={#AppName} Setup
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed={#InnoArch}
ArchitecturesInstallIn64BitMode={#InnoArch}
MinVersion=10.0
OutputBaseFilename=zircon-windows-{#Arch}-setup
SetupIconFile=zircon.ico
UninstallDisplayIcon={app}\zircon.ico
UninstallDisplayName={#AppName}
WizardStyle=modern
Compression=lzma2/max
SolidCompression=yes
ShowLanguageDialog=auto
UsePreviousLanguage=no
CloseApplications=no
ChangesEnvironment=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
[CustomMessages]
english.AutoStart=Start Zircon XIII with Windows (in the system tray)
english.AddToPath=Add zirconctl (command line) to PATH
english.OtherTasks=Other options:
english.InstallingVC=Installing Microsoft Visual C++ Runtime…

[Languages]
Name: "polish"; MessagesFile: "lang\Polish.isl"
[CustomMessages]
polish.AutoStart=Uruchamiaj Zircon XIII razem z Windows (w zasobniku)
polish.AddToPath=Dodaj zirconctl (wiersz poleceń) do zmiennej PATH
polish.OtherTasks=Inne opcje:
polish.InstallingVC=Instalowanie Microsoft Visual C++ Runtime…

[Languages]
Name: "czech"; MessagesFile: "lang\Czech.isl"
[CustomMessages]
czech.AutoStart=Spouštět Zircon XIII s Windows (v oznamovací oblasti)
czech.AddToPath=Přidat zirconctl (příkazový řádek) do proměnné PATH
czech.OtherTasks=Další možnosti:
czech.InstallingVC=Instalace Microsoft Visual C++ Runtime…

[Languages]
Name: "slovak"; MessagesFile: "lang\Slovak.isl"
[CustomMessages]
slovak.AutoStart=Spúšťať Zircon XIII s Windows (v oblasti oznámení)
slovak.AddToPath=Pridať zirconctl (príkazový riadok) do premennej PATH
slovak.OtherTasks=Ďalšie možnosti:
slovak.InstallingVC=Inštalácia Microsoft Visual C++ Runtime…

[Languages]
Name: "ukrainian"; MessagesFile: "lang\Ukrainian.isl"
[CustomMessages]
ukrainian.AutoStart=Запускати Zircon XIII разом із Windows (у системному лотку)
ukrainian.AddToPath=Додати zirconctl (командний рядок) до змінної PATH
ukrainian.OtherTasks=Інші параметри:
ukrainian.InstallingVC=Встановлення Microsoft Visual C++ Runtime…

[Languages]
Name: "russian"; MessagesFile: "lang\Russian.isl"
[CustomMessages]
russian.AutoStart=Запускать Zircon XIII вместе с Windows (в системном трее)
russian.AddToPath=Добавить zirconctl (командная строка) в переменную PATH
russian.OtherTasks=Другие параметры:
russian.InstallingVC=Установка Microsoft Visual C++ Runtime…

[Languages]
Name: "romanian"; MessagesFile: "lang\Romanian.isl"
[CustomMessages]
romanian.AutoStart=Pornește Zircon XIII odată cu Windows (în zona de notificare)
romanian.AddToPath=Adaugă zirconctl (linia de comandă) în variabila PATH
romanian.OtherTasks=Alte opțiuni:
romanian.InstallingVC=Se instalează Microsoft Visual C++ Runtime…

[Languages]
Name: "hungarian"; MessagesFile: "lang\Hungarian.isl"
[CustomMessages]
hungarian.AutoStart=Zircon XIII indítása a Windowszal (a tálcán)
hungarian.AddToPath=A zirconctl (parancssor) hozzáadása a PATH változóhoz
hungarian.OtherTasks=Egyéb beállítások:
hungarian.InstallingVC=Microsoft Visual C++ Runtime telepítése…

[Languages]
Name: "lithuanian"; MessagesFile: "lang\Lithuanian.isl"
[CustomMessages]
lithuanian.AutoStart=Paleisti Zircon XIII kartu su Windows (sistemos dėkle)
lithuanian.AddToPath=Įtraukti zirconctl (komandų eilutė) į PATH kintamąjį
lithuanian.OtherTasks=Kitos parinktys:
lithuanian.InstallingVC=Diegiama Microsoft Visual C++ Runtime…

[Languages]
Name: "bulgarian"; MessagesFile: "lang\Bulgarian.isl"
[CustomMessages]
bulgarian.AutoStart=Стартирай Zircon XIII заедно с Windows (в системната лента)
bulgarian.AddToPath=Добави zirconctl (команден ред) към променливата PATH
bulgarian.OtherTasks=Други опции:
bulgarian.InstallingVC=Инсталиране на Microsoft Visual C++ Runtime…

[Languages]
Name: "dutch"; MessagesFile: "lang\Dutch.isl"
[CustomMessages]
dutch.AutoStart=Zircon XIII starten met Windows (in het systeemvak)
dutch.AddToPath=zirconctl (opdrachtregel) toevoegen aan PATH
dutch.OtherTasks=Overige opties:
dutch.InstallingVC=Microsoft Visual C++ Runtime installeren…

[Languages]
Name: "portuguese"; MessagesFile: "lang\Portuguese.isl"
[CustomMessages]
portuguese.AutoStart=Iniciar o Zircon XIII com o Windows (na área de notificação)
portuguese.AddToPath=Adicionar o zirconctl (linha de comandos) ao PATH
portuguese.OtherTasks=Outras opções:
portuguese.InstallingVC=A instalar o Microsoft Visual C++ Runtime…

[Languages]
Name: "german"; MessagesFile: "lang\German.isl"
[CustomMessages]
german.AutoStart=Zircon XIII mit Windows starten (im Infobereich)
german.AddToPath=zirconctl (Befehlszeile) zu PATH hinzufügen
german.OtherTasks=Weitere Optionen:
german.InstallingVC=Microsoft Visual C++ Runtime wird installiert…

[Languages]
Name: "french"; MessagesFile: "lang\French.isl"
[CustomMessages]
french.AutoStart=Démarrer Zircon XIII avec Windows (dans la zone de notification)
french.AddToPath=Ajouter zirconctl (ligne de commande) au PATH
french.OtherTasks=Autres options :
french.InstallingVC=Installation de Microsoft Visual C++ Runtime…

[Languages]
Name: "spanish"; MessagesFile: "lang\Spanish.isl"
[CustomMessages]
spanish.AutoStart=Iniciar Zircon XIII con Windows (en la bandeja del sistema)
spanish.AddToPath=Añadir zirconctl (línea de comandos) al PATH
spanish.OtherTasks=Otras opciones:
spanish.InstallingVC=Instalando Microsoft Visual C++ Runtime…

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "autostart"; Description: "{cm:AutoStart}"; GroupDescription: "{cm:OtherTasks}"; Flags: unchecked
Name: "addtopath"; Description: "{cm:AddToPath}"; GroupDescription: "{cm:OtherTasks}"; Flags: unchecked

[Files]
Source: "{#SourceDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "zircon.ico"; DestDir: "{app}"; Flags: ignoreversion
#ifdef VCRedist
Source: "{#VCRedist}"; DestDir: "{tmp}"; DestName: "vc_redist.exe"; Flags: deleteafterinstall; Check: VCRedistNeeded
#endif

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExe}"; IconFilename: "{app}\zircon.ico"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; IconFilename: "{app}\zircon.ico"; Tasks: desktopicon

[Registry]
; Ten sam wpis, który zakłada program (Ustawienia → Uruchamiaj razem z systemem).
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "ZirconXIII"; ValueData: """{app}\{#AppExe}"" --minimized"; Tasks: autostart; Flags: uninsdeletevalue

[Run]
#ifdef VCRedist
Filename: "{tmp}\vc_redist.exe"; Parameters: "/install /passive /norestart"; StatusMsg: "{cm:InstallingVC}"; Flags: shellexec waituntilterminated; Verb: "runas"; Check: VCRedistNeeded
#endif
Filename: "{app}\{#AppExe}"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "{sys}\taskkill.exe"; Parameters: "/f /im {#AppExe}"; Flags: runhidden; RunOnceId: "StopThorGui"

[Code]
const
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';

{ Microsoft Visual C++ 2015-2022 Runtime: Qt 6.8 wymaga wersji 14.40 lub nowszej. }
function VCRedistNeeded: Boolean;
var
  Installed, Major, Minor: Cardinal;
  Key: String;
begin
  Key := 'SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\{#VCArch}';
  Result := True;
  if RegQueryDWordValue(HKLM64, Key, 'Installed', Installed) and (Installed = 1) and
     RegQueryDWordValue(HKLM64, Key, 'Major', Major) and
     RegQueryDWordValue(HKLM64, Key, 'Minor', Minor) then
    Result := (Major < 14) or ((Major = 14) and (Minor < 40));
end;

{ Zmienna PATH: dla bieżącego użytkownika albo (instalacja dla wszystkich) systemowa. }
procedure PathRoot(var Root: Integer; var Key: String);
begin
  if IsAdminInstallMode then
  begin
    Root := HKLM;
    Key := 'SYSTEM\CurrentControlSet\Control\Session Manager\Environment';
  end
  else
  begin
    Root := HKCU;
    Key := 'Environment';
  end;
end;

function PathContains(const Paths, Dir: String): Boolean;
begin
  Result := Pos(';' + Uppercase(Dir) + ';', ';' + Uppercase(Paths) + ';') > 0;
end;

procedure AddToPath(const Dir: String);
var
  Root: Integer;
  Key, Paths: String;
begin
  PathRoot(Root, Key);
  if not RegQueryStringValue(Root, Key, 'Path', Paths) then
    Paths := '';
  if PathContains(Paths, Dir) then
    Exit;
  if (Paths <> '') and (Copy(Paths, Length(Paths), 1) <> ';') then
    Paths := Paths + ';';
  RegWriteExpandStringValue(Root, Key, 'Path', Paths + Dir);
end;

procedure RemoveFromPath(const Dir: String);
var
  Root: Integer;
  Key, Paths: String;
  P: Integer;
begin
  PathRoot(Root, Key);
  if not RegQueryStringValue(Root, Key, 'Path', Paths) then
    Exit;
  Paths := ';' + Paths + ';';
  P := Pos(';' + Uppercase(Dir) + ';', Uppercase(Paths));
  if P = 0 then
    Exit;
  Delete(Paths, P, Length(Dir) + 1);
  { usuń dodane średniki z początku i końca }
  Paths := Copy(Paths, 2, Length(Paths) - 2);
  RegWriteExpandStringValue(Root, Key, 'Path', Paths);
end;

{ Przed instalacją/aktualizacją zamknij działający program (zwykle siedzi w zasobniku). }
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Code: Integer;
begin
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/f /im {#AppExe}', '', SW_HIDE, ewWaitUntilTerminated, Code);
  Result := '';
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if (CurStep = ssPostInstall) and WizardIsTaskSelected('addtopath') then
    AddToPath(ExpandConstant('{app}'));
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
  begin
    RemoveFromPath(ExpandConstant('{app}'));
    { wpis autostartu mógł założyć sam program }
    RegDeleteValue(HKCU, RunKey, 'ZirconXIII');
  end;
end;
