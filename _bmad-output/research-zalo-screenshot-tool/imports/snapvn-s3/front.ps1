Add-Type -TypeDefinition @"
using System; using System.Runtime.InteropServices;
public static class F { [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowW(string c, string t);
 [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
 [DllImport("user32.dll")] public static extern void keybd_event(byte vk,byte sc,uint f,IntPtr e); }
"@
$h=[F]::FindWindowW("SnapVN.Settings",[NullString]::Value)
[F]::keybd_event(0x12,0,0,[IntPtr]::Zero); [F]::SetForegroundWindow($h) | Out-Null; [F]::keybd_event(0x12,0,2,[IntPtr]::Zero)
