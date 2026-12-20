param([int]$Id)
Add-Type -TypeDefinition @"
using System; using System.Runtime.InteropServices;
public static class W { [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowW(string c, string t);
 [DllImport("user32.dll")] public static extern IntPtr PostMessageW(IntPtr h, uint m, IntPtr w, IntPtr l); }
"@
$h=[W]::FindWindowW("SnapVN.Msg",[NullString]::Value); [W]::PostMessageW($h,0x111,[IntPtr]$Id,[IntPtr]::Zero) | Out-Null; "posted to $h"
