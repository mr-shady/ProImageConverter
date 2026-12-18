[Setup]
AppId={{8D4F63C2-9A51-4B83-B7C9-3E8A4E2A11B0}
AppName=Pro Image Converter
AppVersion=2.0.0
AppPublisher=Reza Nemati
AppPublisherURL=https://reza-nemati.ir
AppSupportURL=https://github.com/mr-shady/ProImageConverter
AppUpdatesURL=https://github.com/mr-shady/ProImageConverter/releases
DefaultDirName={autopf}\Pro Image Converter
DefaultGroupName=Pro Image Converter
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=admin
OutputDir=..\dist
OutputBaseFilename=ProImageConverter-Setup
SetupIconFile=..\assets\app_icon.ico
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
UninstallDisplayIcon={app}\ProImageConverter.exe
UninstallDisplayName=Pro Image Converter
Uninstallable=yes

[Files]
Source: "..\dist\ProImageConverter.exe"; DestDir: "{app}"; Flags: ignoreversion
#if FileExists("..\dist\WebView2Loader.dll")
Source: "..\dist\WebView2Loader.dll"; DestDir: "{app}"; Flags: ignoreversion
#endif

[Icons]
Name: "{group}\Pro Image Converter"; Filename: "{app}\ProImageConverter.exe"; IconFilename: "{app}\ProImageConverter.exe"
Name: "{autodesktop}\Pro Image Converter"; Filename: "{app}\ProImageConverter.exe"; IconFilename: "{app}\ProImageConverter.exe"; Tasks: desktopicon

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional options:"
Name: "contextmenu"; Description: "Add to Windows Explorer right-click menu (Convert)"; GroupDescription: "Additional options:"

[Run]
Filename: "{app}\ProImageConverter.exe"; Parameters: "--register-context-menu"; Flags: runhidden waituntilterminated runasoriginaluser; Tasks: contextmenu
Filename: "{app}\ProImageConverter.exe"; Description: "Launch Pro Image Converter"; Flags: nowait postinstall skipifsilent runasoriginaluser

[UninstallRun]
Filename: "{app}\ProImageConverter.exe"; Parameters: "--unregister-context-menu"; Flags: runhidden waituntilterminated; RunOnceId: "UnregisterContextMenu"
