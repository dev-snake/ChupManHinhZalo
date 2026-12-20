Add-Type -TypeDefinition @"
using System; using System.Runtime.InteropServices;
public static class H { [DllImport("user32.dll")] public static extern bool RegisterHotKey(IntPtr h,int id,uint m,uint vk); }
"@
"held: " + [H]::RegisterHotKey([IntPtr]::Zero, 7, 0x4003, 0x5A)
Start-Process F:\ChupManHinhZalo\snapvn\target\release\snapvn.exe
Start-Sleep 3
"snapvn alive: " + ((Get-Process snapvn -ErrorAction SilentlyContinue | measure).Count)
