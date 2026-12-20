param([int]$N=10,[string]$Combo='a')
Add-Type -TypeDefinition @"
using System; using System.Runtime.InteropServices;
public static class T {
 [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr v);
 [DllImport("user32.dll")] public static extern void keybd_event(byte vk,byte sc,uint f,IntPtr e);
 [DllImport("user32.dll")] public static extern IntPtr GetDC(IntPtr h);
 [DllImport("user32.dll")] public static extern int ReleaseDC(IntPtr h,IntPtr dc);
 [DllImport("gdi32.dll")] public static extern uint GetPixel(IntPtr dc,int x,int y);
}
"@
[T]::SetProcessDpiAwarenessContext([IntPtr](-4))|Out-Null
function key([byte[]]$ks){foreach($k in $ks){[T]::keybd_event($k,0,0,[IntPtr]::Zero)}; [array]::Reverse($ks); foreach($k in $ks){[T]::keybd_event($k,0,2,[IntPtr]::Zero)}}
$dc=[T]::GetDC([IntPtr]::Zero)
$res=@()
for($i=0;$i -lt $N;$i++){
 key @(0x1B); Start-Sleep -m 1500
 $base=[T]::GetPixel($dc,2400,1000)
 $sw=[Diagnostics.Stopwatch]::StartNew()
 key @(0x11,0x12,[byte][char]$Combo.ToUpper())
 $ms=-1
 while($sw.ElapsedMilliseconds -lt 3000){ if([T]::GetPixel($dc,2400,1000) -eq 0x242424){$ms=$sw.ElapsedMilliseconds;break} }
 Start-Sleep -m 1500; $res+=$ms; "trial $i base=$('{0:X6}' -f $base) now=$('{0:X6}' -f [T]::GetPixel($dc,2400,1000)) ms=$ms"
}
[T]::ReleaseDC([IntPtr]::Zero,$dc)|Out-Null
"all: $($res -join ',')"
