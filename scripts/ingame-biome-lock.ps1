# Disables the window of one test game, so that the mouse and keyboard of a person cannot act on it. Keys posted to the
# window still arrive. Waits up to 60 s for the window. Refuses a game that is not in an instance ending in -test.
param([Parameter(Mandatory)][int]$ProcessId)
Add-Type -Namespace Biome -Name Window -MemberDefinition @'
[DllImport("user32.dll")] public static extern bool EnableWindow(IntPtr window, bool enable);
[DllImport("user32.dll")] public static extern bool IsWindowEnabled(IntPtr window);
'@
$deadline = (Get-Date).AddSeconds(60)
do {
    $game = Get-Process -Id $ProcessId -ErrorAction Stop
    if ($game.MainWindowHandle -ne 0) { break }
    Start-Sleep -Milliseconds 500
} while ((Get-Date) -lt $deadline)
if ($game.Path -notlike '*-test\*') { throw "pid $ProcessId is not a test game" }
if ($game.MainWindowHandle -eq 0) { throw "pid $ProcessId has no window" }
$enabled = [Biome.Window]::IsWindowEnabled($game.MainWindowHandle)
[void][Biome.Window]::EnableWindow($game.MainWindowHandle, $false)
"window of pid $ProcessId locked: enabled before $enabled, enabled now $([Biome.Window]::IsWindowEnabled($game.MainWindowHandle))"
