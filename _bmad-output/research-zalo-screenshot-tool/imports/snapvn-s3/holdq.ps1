Add-Type -TypeDefinition @"
using System; using System.Runtime.InteropServices;
public static class H { [DllImport("user32.dll")] public static extern bool RegisterHotKey(IntPtr h,int id,uint m,uint vk); }
"@
[H]::RegisterHotKey([IntPtr]::Zero, 7, 0x4003, 0x51) | Out-Null
Start-Sleep 15
