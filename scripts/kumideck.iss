; Pemasang KumiDeck. Dipanggil oleh scripts\rilis.ps1.
; AppId harus tetap sama supaya versi baru menggantikan versi lama di tempat.
; Folder data\ tidak pernah disebut di sini: pemasang maupun pencopot tidak
; menyentuh papan, ikon, suara, dan token milik pengguna.

#ifndef Versi
  #error Jalankan lewat scripts\rilis.ps1
#endif
; IdUji hanya untuk mencoba pemasang tanpa mengganggu KumiDeck yang terpasang.
#ifdef IdUji
  #define Id IdUji
  #define Nama "KumiDeck Uji"
#else
  #define Id "{7C1B9A2E-6F44-4B0E-9F0B-2E5C0B2A9D11}"
  #define Nama "KumiDeck"
#endif

[Setup]
AppId={{#Id}
AppName={#Nama}
AppVersion={#Versi}
AppVerName={#Nama} {#Versi}
AppPublisher=Owladi
AppPublisherURL=https://github.com/Owladi-Ex/KumiDeck
AppSupportURL=https://github.com/Owladi-Ex/KumiDeck/issues
VersionInfoVersion={#Versi}
DefaultDirName={localappdata}\Programs\KumiDeck
DefaultGroupName={#Nama}
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
#ifndef IdUji
; Setup meminta KumiDeck ditutup dulu bila masih berjalan.
AppMutex=KumiDeck.Instance
#endif
DisableWelcomePage=yes
DisableDirPage=auto
DisableProgramGroupPage=yes
DisableReadyPage=yes
WizardStyle=modern
SetupIconFile=..\assets\icon.ico
UninstallDisplayIcon={app}\KumiDeck.exe
Compression=lzma2/max
SolidCompression=yes
OutputDir=..\_rilis
OutputBaseFilename=KumiDeck-{#Versi}-setup

[Languages]
Name: "id"; MessagesFile: "compiler:Default.isl,kumideck-id.isl"

[Tasks]
Name: "desktop"; Description: "Buat pintasan di desktop"; Flags: unchecked

[InstallDelete]
; Sisa 2.x: HTTPS sekarang diatur dari Setelan.
Type: files; Name: "{app}\Jalankan KumiDeck HTTPS.cmd"
Type: files; Name: "{app}\Jalankan KumiDeck.cmd"
Type: files; Name: "{group}\KumiDeck (HTTPS).lnk"

[Files]
Source: "..\_exe\KumiDeck.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#Nama}"; Filename: "{app}\KumiDeck.exe"
Name: "{group}\Copot pemasangan {#Nama}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#Nama}"; Filename: "{app}\KumiDeck.exe"; Tasks: desktop

#ifndef IdUji
[Registry]
; Setelan "Buka saat Windows menyala" menulis nilai ini; ikut dibersihkan saat dicopot.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "KumiDeck"; Flags: uninsdeletevalue dontcreatekey
#endif

[Run]
Filename: "{app}\KumiDeck.exe"; Description: "Buka KumiDeck"; Flags: nowait postinstall skipifsilent
