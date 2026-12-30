#define MyAppName "Himalia"
#define MyAppVersion "0.0.1"
#define MyAppPublisher "ZodiaCALs"
#define MyAppURL "https://github.com/ZodiaCALs/Himalia"

[Setup]
AppId={{8E9E4C5A-5C22-4B79-9D1A-6E14C2C7A001}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
DefaultDirName={autopf}\{#MyAppName}
OutputBaseFilename=Himalia-{#MyAppVersion}-Windows-Setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Files]
Source: "..\..\dist\win-x64\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\Himalia.cmd"
