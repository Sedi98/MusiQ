# Task 10 measurement. measure.ps1 -Out <csv> [-Runs 2] [-Seconds 30]
# CPU: percent of one core (100% = one core fully loaded).
param([string]$Out, [int]$Runs = 2, [int]$Seconds = 30, [int]$Warmup = 8)
$root = Split-Path -Parent $PSScriptRoot
$file = '"' + "$root\crates\musiq-core\tests\fixtures\sine.flac" + '"'
$log = [IO.Path]::GetTempFileName()
Add-Type @"
using System; using System.Runtime.InteropServices;
public static class U { [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c); }
"@
$cases = @(
  @('560-idle',      '--size 560x160'),
  @('560-playing',   "$file --size 560x160"),
  @('1280-idle',     '--size 1280x800'),
  @('1280-playing',  "$file --size 1280x800"),
  @('1280-paused',   "$file --size 1280x800 --toggle-at 3"),
  @('1280-full',     "$file --size 1280x800 --full"),
  @('1280-full-min', "$file --size 1280x800 --full"),
  @('max-full',      "$file --maximized --full"),
  @('max-full-paused', "$file --maximized --full --toggle-at 3")
)
foreach ($run in 1..$Runs) {
  foreach ($case in $cases) {
    foreach ($ui in 'cpui', 'gpui') {
      $name, $arguments = $case
      $p = Start-Process "$PSScriptRoot\target\release\bench-$ui.exe" -ArgumentList "$arguments --log `"$log`"" -PassThru
      Start-Sleep $Warmup
      $p.Refresh()
      if ($name -like '*-min') { [void][U]::ShowWindow($p.MainWindowHandle, 6); Start-Sleep 3; $p.Refresh() }
      $before = $p.TotalProcessorTime; $watch = [Diagnostics.Stopwatch]::StartNew()
      $first = Get-Content $log | Select-String ' frames ' | Select-Object -Last 1
      $gpu = @()
      foreach ($i in 1..3) {
        Start-Sleep ($Seconds / 3)
        $sample = Get-Counter "\GPU Engine(pid_$($p.Id)_*)\Utilization Percentage" -ErrorAction SilentlyContinue
        $gpu += ($sample.CounterSamples | Measure-Object CookedValue -Sum).Sum
      }
      $p.Refresh()
      $cpu = ($p.TotalProcessorTime - $before).TotalSeconds / $watch.Elapsed.TotalSeconds * 100
      $last = Get-Content $log | Select-String ' frames ' | Select-Object -Last 1
      $fps = 0
      if ($first -and $last) {
        $a = "$first" -split ' '; $b = "$last" -split ' '
        if ([int]$b[0] -gt [int]$a[0]) { $fps = ([int]$b[2] - [int]$a[2]) / (([int]$b[0] - [int]$a[0]) / 1000) }
      }
      $mem = Get-Counter "\GPU Process Memory(pid_$($p.Id)_*)\Dedicated Usage", "\GPU Process Memory(pid_$($p.Id)_*)\Shared Usage" -ErrorAction SilentlyContinue
      $dedicated = ($mem.CounterSamples | Where-Object Path -like '*dedicated*' | Measure-Object CookedValue -Sum).Sum
      $shared = ($mem.CounterSamples | Where-Object Path -like '*shared*' | Measure-Object CookedValue -Sum).Sum
      [pscustomobject]@{
        run = $run; ui = $ui; case = $name
        private_mb = [math]::Round($p.PrivateMemorySize64 / 1MB, 1)
        ws_mb = [math]::Round($p.WorkingSet64 / 1MB, 1)
        cpu_pct = [math]::Round($cpu, 2)
        fps = [math]::Round($fps, 1)
        gpu_pct = [math]::Round(($gpu | Measure-Object -Average).Average, 2)
        gpu_dedicated_mb = [math]::Round($dedicated / 1MB, 1)
        gpu_shared_mb = [math]::Round($shared / 1MB, 1)
      } | Export-Csv $Out -Append -NoTypeInformation
      Stop-Process -Id $p.Id; $p.WaitForExit()
    }
  }
}
Remove-Item $log
