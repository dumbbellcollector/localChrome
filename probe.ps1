$ErrorActionPreference = 'Continue'
[Environment]::OSVersion.Version.ToString()
$root = 'C:\probe'; New-Item -ItemType Directory $root -Force | Out-Null
1..4 | % { Set-Content "$root\file$_.txt" "hello $_" }
New-Item -ItemType Directory "$root\folder" -Force | Out-Null
Add-Type -AssemblyName System.Runtime.WindowsRuntime
[void][Windows.Storage.Provider.StorageProviderSyncRootManager,Windows.Storage.Provider,ContentType=WindowsRuntime]
[void][Windows.Storage.Provider.StorageProviderSyncRootInfo,Windows.Storage.Provider,ContentType=WindowsRuntime]
[void][Windows.Storage.StorageFolder,Windows.Storage,ContentType=WindowsRuntime]
[void][Windows.Security.Cryptography.CryptographicBuffer,Windows.Security.Cryptography,ContentType=WindowsRuntime]
$asTask = ([System.WindowsRuntimeSystemExtensions].GetMethods() | ? { $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' })[0]
function Await($op, $t) { $k = $asTask.MakeGenericMethod($t).Invoke($null, @($op)); [void]$k.Wait(20000); $k.Result }
$folder = Await ([Windows.Storage.StorageFolder]::GetFolderFromPathAsync($root)) ([Windows.Storage.StorageFolder])
$sid = [Security.Principal.WindowsIdentity]::GetCurrent().User.Value
$i = New-Object Windows.Storage.Provider.StorageProviderSyncRootInfo
$i.Id = "Probe!$sid!one"; $i.Path = $folder; $i.DisplayNameResource = 'Probe'; $i.IconResource = '%SystemRoot%\system32\imageres.dll,-1043'
$i.HydrationPolicy = 'Full'; $i.PopulationPolicy = 'AlwaysFull'; $i.Version = '1.0'
$i.InSyncPolicy = 'FileCreationTime'; $i.HardlinkPolicy = 'None'
$i.Context = [Windows.Security.Cryptography.CryptographicBuffer]::ConvertStringToBinary('probe', 'Utf8')
try { [Windows.Storage.Provider.StorageProviderSyncRootManager]::Register($i); 'registered' } catch { "register: $_" }
Add-Type @'
using System; using System.Runtime.InteropServices; using Microsoft.Win32.SafeHandles;
public static class Cf {
  [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)] public static extern SafeFileHandle CreateFileW(string p, uint a, uint s, IntPtr x, uint d, uint f, IntPtr t);
  [DllImport("cldapi.dll")] public static extern int CfConvertToPlaceholder(SafeFileHandle h, IntPtr id, uint n, uint flags, IntPtr usn, IntPtr ov);
  [DllImport("cldapi.dll")] public static extern int CfSetPinState(SafeFileHandle h, int state, int flags, IntPtr ov);
  public static string Go(string p, bool pin) { using (var h = CreateFileW(p, 0xC0000000, 7, IntPtr.Zero, 3, 0x02000000, IntPtr.Zero)) {
    int r = CfConvertToPlaceholder(h, IntPtr.Zero, 0, 1, IntPtr.Zero, IntPtr.Zero); int q = pin ? CfSetPinState(h, 1, 0, IntPtr.Zero) : 0; return p + " " + r.ToString("X") + " " + q.ToString("X"); } }
}
'@
[Cf]::Go("$root\file1.txt", $false); [Cf]::Go("$root\file2.txt", $true); [Cf]::Go("$root\folder", $false)
$sh = New-Object -ComObject Shell.Application
$ns = $sh.NameSpace($root)
0..400 | % { $n = $ns.GetDetailsOf($null, $_); if ($n -match 'tatus|vailab') { "$_ $n = " + $ns.GetDetailsOf($ns.ParseName('file1.txt'), $_) } }
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
function Shot($name) {
  $b = [Windows.Forms.Screen]::PrimaryScreen.Bounds; $bmp = New-Object Drawing.Bitmap $b.Width, $b.Height
  $g = [Drawing.Graphics]::FromImage($bmp); $g.CopyFromScreen(0, 0, 0, 0, $bmp.Size)
  $m = New-Object IO.MemoryStream; $bmp.Save($m, [Drawing.Imaging.ImageFormat]::Png)
  $t = [Convert]::ToBase64String($m.ToArray()); "IMG $name $($b.Width)x$($b.Height)"
  for ($k = 0; $k -lt $t.Length; $k += 4000) { "B64 $name " + $t.Substring($k, [Math]::Min(4000, $t.Length - $k)) }
}
New-Item -ItemType Directory "$env:APPDATA\localChrome" -Force | Out-Null
[IO.File]::WriteAllText("$env:APPDATA\localChrome\session.txt", "explite`t1`nlang`ten`nnet`t0`nintro`t1`nmotion`t0`ntray`t0`t1`nwindow`t0`t0`t1000`t700`t0`nlayout`t1`ntree`t0`t240`nactive`t0`npane`t0`ntab`tC:\probe`t`n")
Start-Process ./lc.exe; Start-Sleep 8
$w = New-Object -ComObject WScript.Shell
$w.SendKeys('{DOWN}{DOWN}{DOWN}{DOWN}'); Start-Sleep 1; Shot app
Stop-Process -Name lc -Force; Start-Sleep 1; Start-Process ./lc.exe; Start-Sleep 7; $w.SendKeys('{DOWN}{DOWN}{DOWN}{DOWN}'); Start-Sleep 1; Shot app2
New-Item -ItemType Directory C:\denied -Force | Out-Null
icacls C:\denied /deny "$($env:USERNAME):(OI)(CI)(RX)"
$w.SendKeys('^l'); Start-Sleep 1; $w.SendKeys('C:\denied{ENTER}'); Start-Sleep 4; Shot denied
$w.SendKeys('{ENTER}'); Start-Sleep 3; $w.SendKeys('{ENTER}'); Start-Sleep 2; Shot denied2; $w.SendKeys('{ENTER}'); Start-Sleep 5; Shot denied3
exit 0
