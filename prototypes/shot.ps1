# Screenshot and window size: shot.ps1 -Exe <path> -ExeArgs "..." -Out <png>
param($Exe, $ExeArgs, $Out, $Wait = 6)
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Runtime.InteropServices;
public struct RECT { public int L, T, R, B; }
public static class W {
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint flags);
}
"@
[void][W]::SetProcessDPIAware()
$p = Start-Process $Exe -ArgumentList $ExeArgs -PassThru
Start-Sleep $Wait
$p.Refresh()
$r = New-Object RECT
[void][W]::GetWindowRect($p.MainWindowHandle, [ref]$r)
$bmp = New-Object Drawing.Bitmap ($r.R - $r.L), ($r.B - $r.T)
$g = [Drawing.Graphics]::FromImage($bmp)
$dc = $g.GetHdc()
[void][W]::PrintWindow($p.MainWindowHandle, $dc, 2)
$g.ReleaseHdc($dc)
$bmp.Save($Out)
"$($r.R - $r.L)x$($r.B - $r.T)"
Stop-Process -Id $p.Id
