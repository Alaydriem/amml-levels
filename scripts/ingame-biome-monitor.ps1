# one CSV row about every 2 s for the process of one pid, until the process ends or the stop file exists
param(
  [Parameter(Mandatory = $true)][int]$ProcessId,
  [Parameter(Mandatory = $true)][string]$Out,
  [Parameter(Mandatory = $true)][string]$Stop
)
$paths = @(
  "\GPU Process Memory(pid_${ProcessId}_*)\Dedicated Usage",
  "\GPU Process Memory(pid_${ProcessId}_*)\Shared Usage",
  "\GPU Engine(pid_${ProcessId}_*engtype_3D)\Utilization Percentage"
)
"utc,private_bytes,working_set,cpu_s,gpu_dedicated,gpu_shared,gpu_3d_pct" | Set-Content -Path $Out -Encoding ascii
while (-not (Test-Path $Stop)) {
  $p = Get-Process -Id $ProcessId -ErrorAction SilentlyContinue
  if (-not $p) { break }
  $ded = 0; $shared = 0; $util = 0
  $c = Get-Counter -Counter $paths -ErrorAction SilentlyContinue
  foreach ($s in $c.CounterSamples) {
    if ($s.Path -like '*dedicated usage') { $ded += $s.CookedValue }
    elseif ($s.Path -like '*shared usage') { $shared += $s.CookedValue }
    else { $util += $s.CookedValue }
  }
  $p.Refresh()
  $t = [DateTime]::UtcNow.ToString('yyyy-MM-dd HH:mm:ss.fff')
  "{0},{1},{2},{3:F2},{4},{5},{6:F1}" -f $t, $p.PrivateMemorySize64, $p.WorkingSet64, $p.TotalProcessorTime.TotalSeconds, [long]$ded, [long]$shared, $util | Add-Content -Path $Out -Encoding ascii
  Start-Sleep -Milliseconds 800
}
