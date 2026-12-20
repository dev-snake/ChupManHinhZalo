Add-Type -TypeDefinition @"
using System; using System.Runtime.InteropServices;
[StructLayout(LayoutKind.Sequential)] public struct NID { public uint cbSize; public IntPtr hWnd; public uint uID; public Guid guidItem; }
[StructLayout(LayoutKind.Sequential)] public struct RC { public int L,T,R,B; }
public static class T { [DllImport("shell32.dll")] public static extern int Shell_NotifyIconGetRect(ref NID id, out RC r);
 [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowW(string c, string t);
 [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr v); }
"@
[T]::SetProcessDpiAwarenessContext([IntPtr](-4)) | Out-Null
$n=New-Object NID; $n.cbSize=[Runtime.InteropServices.Marshal]::SizeOf($n); $n.hWnd=[T]::FindWindowW("SnapVN.Msg",[NullString]::Value); $n.uID=1
$r=New-Object RC; $hr=[T]::Shell_NotifyIconGetRect([ref]$n,[ref]$r); "$hr $([int](($r.L+$r.R)/2)) $([int](($r.T+$r.B)/2))"
