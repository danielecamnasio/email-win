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
AppPublisher=
UninstallDisplayName=E-mail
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
WizardStyle=modern light hidebevels
WizardBackColor=#FFFFFF
WizardImageBackColor=#FFFFFF
WizardSmallImageBackColor=#FFFFFF
WizardImageFile=stage\wizard.png
WizardSmallImageFile=stage\logo-small.png
WizardKeepAspectRatio=yes
WizardImageStretch=yes
WizardSizePercent=110,110
; SetupIconFile deliberately omitted: generic built-in setup icon.
UninstallDisplayIcon={app}\E-mail.exe
CloseApplications=yes
CloseApplicationsFilter=E-mail.exe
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
Name: "{autoprograms}\E-mail"; Filename: "{app}\E-mail.exe"; WorkingDir: "{localappdata}"
Name: "{autodesktop}\E-mail"; Filename: "{app}\E-mail.exe"; WorkingDir: "{localappdata}"; Tasks: desktopicon

[Run]
Filename: "{app}\E-mail.exe"; WorkingDir: "{localappdata}"; Description: "{cm:LaunchProgram,E-mail}"; Flags: nowait postinstall skipifsilent unchecked

[Messages]
italian.WelcomeLabel1=Installa E-mail
italian.WelcomeLabel2=Configura E-mail sul tuo PC.%n%nIl programma viene installato per il tuo account Windows.
italian.FinishedHeadingLabel=Installazione completata
italian.FinishedLabelNoIcons=E-mail è pronto per essere utilizzato.
english.WelcomeLabel1=Install E-mail
english.WelcomeLabel2=Set up E-mail on your PC.%n%nThe application is installed for your Windows account.

[CustomMessages]
italian.CloseEmail=Chiudi completamente E-mail, anche dall'area di notifica (Esci), quindi riprova la disinstallazione. I tuoi messaggi e le impostazioni saranno conservati.
english.CloseEmail=Exit E-mail completely, including its notification-area icon, then retry uninstalling. Your messages and settings will be retained.

[Code]
// Check even a window hidden in the tray. Never forcibly terminate a mail database writer.
// The exact image path distinguishes an installed copy from a portable one.
function InstalledEmailRunning: Boolean;
var
  Locator, Service, Processes, Process: Variant;
  I: Integer;
  ImagePath, InstalledPath: String;
begin
  Result := False;
  InstalledPath := ExpandConstant('{app}\E-mail.exe');
  try
    Locator := CreateOleObject('WbemScripting.SWbemLocator');
    Service := Locator.ConnectServer('.', 'root\CIMV2');
    Processes := Service.ExecQuery('SELECT ExecutablePath FROM Win32_Process WHERE Name = ''E-mail.exe''');
    for I := 0 to Processes.Count - 1 do
    begin
      Process := Processes.ItemIndex(I);
      ImagePath := '';
      try
        ImagePath := Process.ExecutablePath;
      except
        // If a matching process cannot be inspected, do not risk removing a running copy.
      end;
      if (ImagePath = '') or (CompareText(ImagePath, InstalledPath) = 0) then
      begin
        Result := True;
        Exit;
      end;
    end;
  except
    Log('Could not inspect running E-mail processes; relying on Windows file-in-use checks.');
  end;
end;

function InitializeUninstall: Boolean;
begin
  Result := not InstalledEmailRunning;
  if not Result then
  begin
    Log('Uninstall blocked: E-mail is still running.');
    SuppressibleMsgBox(CustomMessage('CloseEmail'), mbInformation, MB_OK, IDOK);
  end;
end;

procedure InitializeWizard;
begin
  WizardForm.WelcomeLabel1.Font.Size := 20;
  WizardForm.WelcomeLabel1.Font.Style := [fsBold];
  WizardForm.FinishedHeadingLabel.Font.Size := 18;
  WizardForm.FinishedHeadingLabel.Font.Style := [fsBold];
end;
