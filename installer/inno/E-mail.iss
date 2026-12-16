; E-mail functional setup. Inno Setup 6.7.4+.
#if VER < EncodeVer(6,7,4,0)
  #error Inno Setup 6.7.4 or newer is required.
#endif
#ifndef AppVersion
  #define AppVersion "0.1.1"
#endif
[Setup]
AppId=E-mail.SamMail.Windows
AppName=E-mail
AppVersion={#AppVersion}
AppPublisher=SamMail
DefaultDirName={localappdata}\Programs\E-mail
DefaultGroupName=E-mail
DisableProgramGroupPage=yes
DisableWelcomePage=no
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir=output
OutputBaseFilename=E-mail-Setup-x64
Compression=lzma2
SolidCompression=yes
WizardStyle=modern dark hidebevels
WizardBackColor=#000000
WizardImageBackColor=#000000
WizardSmallImageBackColor=#000000
WizardImageFile=stage\wizard.png
WizardSmallImageFile=stage\logo-small.png
WizardKeepAspectRatio=yes
WizardSizePercent=110,110
; SetupIconFile deliberately omitted: generic built-in setup icon.
UninstallDisplayIcon={app}\E-mail.exe
CloseApplications=yes
RestartApplications=no
SetupLogging=yes

[Languages]
Name: "italian"; MessagesFile: "compiler:Languages\Italian.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "stage\payload\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\E-mail"; Filename: "{app}\E-mail.exe"
Name: "{autodesktop}\E-mail"; Filename: "{app}\E-mail.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\E-mail.exe"; Description: "{cm:LaunchProgram,E-mail}"; Flags: nowait postinstall skipifsilent unchecked

[Messages]
italian.WelcomeLabel1=Installa E-mail
italian.WelcomeLabel2=Configura E-mail sul tuo PC.%n%nIl programma viene installato per il tuo account Windows.
italian.FinishedHeadingLabel=Installazione completata
italian.FinishedLabelNoIcons=E-mail è pronto per essere utilizzato.
english.WelcomeLabel1=Install E-mail
english.WelcomeLabel2=Set up E-mail on your PC.%n%nThe application is installed for your Windows account.

[Code]
procedure InitializeWizard;
begin
  WizardForm.WelcomeLabel1.Font.Size := 20;
  WizardForm.WelcomeLabel1.Font.Style := [fsBold];
  WizardForm.FinishedHeadingLabel.Font.Size := 18;
  WizardForm.FinishedHeadingLabel.Font.Style := [fsBold];
end;
