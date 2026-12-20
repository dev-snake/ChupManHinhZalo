param([string]$C)
$Cmds=$C.Split(";")|%{$_.Trim()}|?{$_}
Add-Type -TypeDefinition @"
using System; using System.Runtime.InteropServices; using System.Text;
public static class U {
 [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr v);
 [DllImport("user32.dll")] public static extern bool SetCursorPos(int x,int y);
 [DllImport("user32.dll")] public static extern void mouse_event(uint f,int x,int y,int d,IntPtr e);
 [DllImport("user32.dll")] public static extern void keybd_event(byte vk,byte sc,uint f,IntPtr e);
 [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
 [DllImport("user32.dll")] public static extern int GetWindowText(IntPtr h,StringBuilder s,int n);
 [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h,out RECT r);
 [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h,out uint p);
 public struct RECT{public int L,T,R,B;}
}
"@
[U]::SetProcessDpiAwarenessContext([IntPtr](-4)) | Out-Null
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$vk=@{ctrl=0x11;alt=0x12;shift=0x10;enter=0x0D;esc=0x1B;tab=0x09;del=0x2E;left=0x25;up=0x26;right=0x27;down=0x28;space=0x20;f1=0x70}
function K($combo){ $ks=$combo.Split('+')|%{ if($vk.ContainsKey($_)){[byte]$vk[$_]}else{[byte][char]$_.ToUpper()} }
 foreach($k in $ks){[U]::keybd_event($k,0,0,[IntPtr]::Zero);Start-Sleep -m 30}
 [array]::Reverse($ks); foreach($k in $ks){[U]::keybd_event($k,0,2,[IntPtr]::Zero);Start-Sleep -m 30} }
function M($x,$y){ [U]::mouse_event(0x8001,[int]([double]$x*65535/2559),[int]([double]$y*65535/1599),0,[IntPtr]::Zero) }
function Shot($p){ $b=[System.Windows.Forms.Screen]::PrimaryScreen.Bounds; $bmp=New-Object System.Drawing.Bitmap $b.Width,$b.Height
 $g=[System.Drawing.Graphics]::FromImage($bmp); $g.CopyFromScreen(0,0,0,0,$bmp.Size); $bmp.Save($p,[System.Drawing.Imaging.ImageFormat]::Png); $g.Dispose(); $bmp.Dispose() }
foreach($c in $Cmds){ $a=$c.Split(' ')
 switch($a[0]){
  'key' {K $a[1]}
  'type' {[System.Windows.Forms.SendKeys]::SendWait(($a[1..99] -join ' '))}
  'move' {M $a[1] $a[2]}
  'down' {[U]::mouse_event(2,0,0,0,[IntPtr]::Zero)}
  'up' {[U]::mouse_event(4,0,0,0,[IntPtr]::Zero)}
  'click' {M $a[1] $a[2];Start-Sleep -m 50;[U]::mouse_event(2,0,0,0,[IntPtr]::Zero);Start-Sleep -m 50;[U]::mouse_event(4,0,0,0,[IntPtr]::Zero)}
  'rclick' {M $a[1] $a[2];Start-Sleep -m 50;[U]::mouse_event(8,0,0,0,[IntPtr]::Zero);Start-Sleep -m 50;[U]::mouse_event(16,0,0,0,[IntPtr]::Zero)}
  'drag' {$x1=[int]$a[1];$y1=[int]$a[2];$x2=[int]$a[3];$y2=[int]$a[4];M $x1 $y1;Start-Sleep -m 80;[U]::mouse_event(2,0,0,0,[IntPtr]::Zero)
          for($i=1;$i -le 20;$i++){M ($x1+($x2-$x1)*$i/20) ($y1+($y2-$y1)*$i/20);Start-Sleep -m 15}; Start-Sleep -m 80;[U]::mouse_event(4,0,0,0,[IntPtr]::Zero)}
  'kd' {[U]::keybd_event([byte]$vk[$a[1]],0,0,[IntPtr]::Zero)}
  'ku' {[U]::keybd_event([byte]$vk[$a[1]],0,2,[IntPtr]::Zero)}
  'sleep' {Start-Sleep -m ([int]$a[1])}
  'shot' {Shot $a[1]; "shot $($a[1])"}
  'fg' {$h=[U]::GetForegroundWindow();$s=New-Object Text.StringBuilder 256;[U]::GetWindowText($h,$s,256)|Out-Null;$r=New-Object U+RECT;[U]::GetWindowRect($h,[ref]$r)|Out-Null;$p=0;[U]::GetWindowThreadProcessId($h,[ref]$p)|Out-Null;"fg='$s' pid=$p proc=$((Get-Process -Id $p).Name) rect=$($r.L),$($r.T),$($r.R),$($r.B)"}
  'px' {$bmp=[System.Drawing.Bitmap]::FromFile($a[1]); for($i=2;$i -lt $a.Count;$i+=2){$col=$bmp.GetPixel([int]$a[$i],[int]$a[$i+1]);"($($a[$i]),$($a[$i+1]))=#{0:X2}{1:X2}{2:X2}" -f $col.R,$col.G,$col.B};$bmp.Dispose()}
 }}
