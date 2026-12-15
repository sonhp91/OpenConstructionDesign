; Unsigned per-user installer. Build: ISCC /DAppVersion=1.7.1 /DSourceDir=<dir with ddc-app.exe, ddc.exe, docs> /DOutDir=<out> ddc.iss
#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef SourceDir
  #define SourceDir "."
#endif
#ifndef OutDir
  #define OutDir "."
#endif

[Setup]
AppId={{B4A108C2-FB3B-4909-99B9-71024BE7105C}
AppName=Hưng Trí Design
AppVersion={#AppVersion}
AppPublisher=Hưng Trí
AppPublisherURL=https://hungtri.com
DefaultDirName={autopf}\Hung Tri Design
DefaultGroupName=Hưng Trí Design
DisableProgramGroupPage=yes
; per-user by default (no admin); the dialog lets the user choose all-users
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog commandline
OutputDir={#OutDir}
OutputBaseFilename=HungTriDesign-{#AppVersion}-windows-x64-setup
SetupIconFile=..\..\crates\app\data\brand\hungtri.ico
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
Compression=lzma2
SolidCompression=yes
UninstallDisplayName=Hưng Trí Design
UninstallDisplayIcon={app}\ddc-app.exe
ChangesAssociations=yes
WizardStyle=modern

[Tasks]
Name: desktopicon; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"
Name: assoc; Description: "Open .ddc project files with Hưng Trí Design"; GroupDescription: "File associations:"

[Files]
Source: "{#SourceDir}\ddc-app.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\ddc.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#SourceDir}\NOTICE"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#SourceDir}\README.md"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#SourceDir}\THIRD_PARTY_LICENSES.txt"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist

[Icons]
Name: "{autoprograms}\Hưng Trí Design"; Filename: "{app}\ddc-app.exe"
Name: "{autoprograms}\Uninstall Hưng Trí Design"; Filename: "{uninstallexe}"
Name: "{userdesktop}\Hưng Trí Design"; Filename: "{app}\ddc-app.exe"; Tasks: desktopicon; Check: not IsAdminInstallMode
Name: "{commondesktop}\Hưng Trí Design"; Filename: "{app}\ddc-app.exe"; Tasks: desktopicon; Check: IsAdminInstallMode

[Registry]
Root: HKA; Subkey: "Software\Classes\.ddc"; ValueType: string; ValueData: "HungTriDesign.Project"; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\HungTriDesign.Project"; ValueType: string; ValueData: "Hưng Trí Design project"; Flags: uninsdeletekey; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\HungTriDesign.Project\DefaultIcon"; ValueType: string; ValueData: "{app}\ddc-app.exe,0"; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\HungTriDesign.Project\shell\open\command"; ValueType: string; ValueData: """{app}\ddc-app.exe"" ""%1"""; Tasks: assoc

[Run]
Filename: "{app}\ddc-app.exe"; Description: "{cm:LaunchProgram,Hưng Trí Design}"; Flags: nowait postinstall skipifsilent
