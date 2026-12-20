Add-Type -TypeDefinition @"
using System; using System.Runtime.InteropServices;
public static class C { [DllImport("user32.dll")] public static extern bool OpenClipboard(IntPtr h); [DllImport("user32.dll")] public static extern bool CloseClipboard();
 [DllImport("user32.dll")] public static extern IntPtr FindWindowW(string c, string t); [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h); }
"@
[C]::OpenClipboard([IntPtr]::Zero) | Out-Null
Start-Sleep -Milliseconds 4000
$h=[C]::FindWindowW("SnapVN.Overlay",$null); "overlay open while locked: " + ($h -ne [IntPtr]::Zero)
[C]::CloseClipboard() | Out-Null
