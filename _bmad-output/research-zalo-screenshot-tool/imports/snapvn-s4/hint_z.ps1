Add-Type -TypeDefinition @"
using System; using System.Runtime.InteropServices;
public static class T {
 [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr v);
 [DllImport("user32.dll")] public static extern void keybd_event(byte vk,byte sc,uint f,IntPtr e);
 [DllImport("user32.dll")] public static extern IntPtr GetDC(IntPtr h);
 [DllImport("gdi32.dll")] public static extern uint GetPixel(IntPtr dc,int x,int y);
}
"@
[T]::SetProcessDpiAwarenessContext([IntPtr](-4))|Out-Null
function key([byte[]]$ks){foreach($k in $ks){[T]::keybd_event($k,0,0,[IntPtr]::Zero)}; [array]::Reverse($ks); foreach($k in $ks){[T]::keybd_event($k,0,2,[IntPtr]::Zero)}}
$dc=[T]::GetDC([IntPtr]::Zero)
for($i=0;$i -lt 3;$i++){
 key @(0x1B); Start-Sleep -m 1500
 $sw=[Diagnostics.Stopwatch]::StartNew(); key @(0x11,0x12,0x5A)
 while([T]::GetPixel($dc,2400,1000) -ne 0x242424 -and $sw.ElapsedMilliseconds -lt 3000){}
 $tOpen=$sw.ElapsedMilliseconds; Start-Sleep -m 300
 $v=[T]::GetPixel($dc,975,36); $last=$v; $log=@()
 while($sw.ElapsedMilliseconds -lt 15000){ $n=[T]::GetPixel($dc,975,36); if($n -ne $last){$log+="$($sw.ElapsedMilliseconds):$('{0:X6}' -f $n)"; $last=$n}; Start-Sleep -m 20 }
 "trial $i open=$tOpen start=$('{0:X6}' -f $v) changes=$($log -join ' ')"
}
