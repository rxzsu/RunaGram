#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif

#ifndef StageDir
  #define StageDir "stage"
#endif

#ifndef OutputDir
  #define OutputDir "."
#endif

#ifndef OutputName
  #define OutputName "RunaGram-v0.1.0-windows-x64-setup"
#endif

[Setup]
AppId={{8F6A4E1C-9B2D-4C3A-8E5F-7A1B2C3D4E5F}
AppName=RunaGram
AppVersion={#AppVersion}
AppVerName=RunaGram {#AppVersion}
AppPublisher=rxzsu
AppPublisherURL=https://github.com/rxzsu/RunaGram
AppSupportURL=https://github.com/rxzsu/RunaGram/issues
DefaultDirName={localappdata}\Programs\RunaGram
DefaultGroupName=RunaGram
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir={#OutputDir}
OutputBaseFilename={#OutputName}
SetupIconFile=icon.ico
UninstallDisplayIcon={app}\runagram.exe
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "{#StageDir}\runagram.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\*.dll"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\RunaGram"; Filename: "{app}\runagram.exe"
Name: "{autodesktop}\RunaGram"; Filename: "{app}\runagram.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\runagram.exe"; Description: "{cm:LaunchProgram,RunaGram}"; Flags: nowait postinstall skipifsilent
