param([string]$Exe)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Collections.Generic;
public class PetTest {
 public struct R{public int x,y,right,bottom;}
 public struct P{public int x,y;public P(int a,int b){x=a;y=b;}}
 public delegate bool CB(IntPtr h,IntPtr arg);
 [DllImport("user32.dll")] static extern bool EnumWindows(CB cb,IntPtr arg);
 [DllImport("user32.dll")] static extern int GetWindowThreadProcessId(IntPtr hwnd,out int id);
 [DllImport("user32.dll")] public static extern int GetWindowLongW(IntPtr hwnd,int idx);
 [DllImport("user32.dll")] public static extern IntPtr WindowFromPoint(P p);
 [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h,out R r);
 [DllImport("user32.dll")] public static extern IntPtr FindWindowW([MarshalAs(UnmanagedType.LPWStr)]string c,IntPtr t);
 [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr ctx);
 [DllImport("user32.dll")] public static extern bool GetCursorPos(out P p);
 [DllImport("user32.dll")] public static extern bool SetCursorPos(int x,int y);
 [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h,int m,int wp,int lp);
 public static IntPtr[] Windows(int pid){List<IntPtr> l=new List<IntPtr>(); EnumWindows((h,a)=>{int v;GetWindowThreadProcessId(h,out v);if(v==pid&&(GetWindowLongW(h,-20)&0x80000)!=0)l.Add(h);return true;},IntPtr.Zero);return l.ToArray();}
 public static R Rect(IntPtr h){R r;GetWindowRect(h,out r);return r;}
 public static void Cmd(IntPtr h,int c,int v){PostMessageW(h,0x8009,c,v);}
}
'@
$context=[PetTest]::SetThreadDpiAwarenessContext(-4)
$point=[PetTest+P]::new(0,0)
[void][PetTest]::GetCursorPos([ref]$point)
$proc=Start-Process -FilePath $Exe -ArgumentList '--desktop-test' -WindowStyle Hidden -PassThru
function Save-SpriteCrop([string]$name) {
 $r=[PetTest]::Rect($visual)
 $width=$r.right-$r.x
 if($width -lt 40 -or $width -gt 1000){throw 'Unexpected overlay bounds'}
 $pic=[Drawing.Bitmap]::new($width+68,$r.bottom-$r.y+48)
 $g=[Drawing.Graphics]::FromImage($pic)
 $g.CopyFromScreen($r.x-34,$r.y-15,0,0,$pic.Size)
 $pic.Save("$PWD/$name.png",[Drawing.Imaging.ImageFormat]::Png)
 $g.Dispose();$pic.Dispose()
}
try{
 Start-Sleep -Milliseconds 650
 $handles=[PetTest]::Windows($proc.Id)
 $hit=$handles | Where-Object {([PetTest]::GetWindowLongW($_,-20) -band 32) -eq 0} | Select-Object -First 1
 $visual=$handles | Where-Object {([PetTest]::GetWindowLongW($_,-20) -band 32) -ne 0} | Select-Object -First 1
 $tray=[PetTest]::FindWindowW("Shell_TrayWnd",0)
 if(!$hit -or !$visual -or !$tray){throw 'Missing window'}
 $start=[PetTest]::Rect($visual)
 $bar=[PetTest]::Rect($tray)
 $bottom=[Math]::Min($bar.y+2,$start.bottom-2)
 [PetTest]::Cmd($visual,36,0)
 [PetTest]::Cmd($visual,60,150)
 Start-Sleep -Milliseconds 350
 $s=[PetTest]::Rect($visual)
 $screenBottom=$bar.y+2
 Save-SpriteCrop 'asleep'
 $list=[Collections.Generic.List[object]]::new()
 for($i=0;$i -lt 2;$i++){
 [void][PetTest]::SetCursorPos($bar.x+164,$screenBottom-1)
 $watch=[Diagnostics.Stopwatch]::StartNew()
 while($watch.ElapsedMilliseconds -lt 2000){
 $ms=$watch.ElapsedMilliseconds
 if($ms -gt 720 -and $ms -lt 755){[void][PetTest]::SetCursorPos($bar.x+164,$screenBottom-310)}
 $edge=[PetTest]::Rect($tray);$r=[PetTest]::Rect($visual)
 $list.Add([pscustomobject]@{round=$i;ms=$ms;tray=$edge.y;hand=$r.bottom-[Math]::Round(4*($r.right-$r.x)/430)})
 if($ms -gt 555 -and $ms -lt 590 -and !$done){Save-SpriteCrop "awake$i";$done=$true}
 Start-Sleep -Milliseconds 8
 }
 $done=$false
 [PetTest]::Cmd($visual,11,0)
 }
 $list|Export-Csv -Path follow.csv -NoTypeInformation
 $list | Measure-Object tray,hand -Minimum -Maximum
 [PetTest]::Cmd($visual,69,0);Start-Sleep -Milliseconds 850
 Save-SpriteCrop 'silver'
 $r=[PetTest]::Rect($visual);$w=$r.right-$r.x;$x=$r.x+[int]($w*0.28);$y=$r.y+[int](($r.bottom-$r.y)*0.6)
 "character hit: $([PetTest]::WindowFromPoint([PetTest+P]::new($x,$y)) -eq $hit)"
 "background clear: $([PetTest]::WindowFromPoint([PetTest+P]::new($r.x+2,$r.y+1)) -ne $hit)"
 "flowers clear: $([PetTest]::WindowFromPoint([PetTest+P]::new($r.right-35,$r.bottom-24)) -ne $hit)"
 [void][PetTest]::SetCursorPos($x,$y)
 [void][PetTest]::PostMessageW($hit,513,1,0);Start-Sleep -Milliseconds 100
 [void][PetTest]::SetCursorPos($x+75,$y-45);Start-Sleep -Milliseconds 200
 [void][PetTest]::PostMessageW($hit,514,0,0);Start-Sleep -Milliseconds 100
 $rr=[PetTest]::Rect($visual)
 "drag dx=$($rr.x-$r.x) dy=$($rr.y-$r.y)"
 [PetTest]::Cmd($visual,67,1);Start-Sleep -Milliseconds 180
 "pass-through: $([PetTest]::WindowFromPoint([PetTest+P]::new($x+75,$y)) -ne $hit)"
}finally{
 [void][PetTest]::SetCursorPos($point.x,$point.y)
 if($visual){[void][PetTest]::PostMessageW($visual,16,0,0)}
 [void][PetTest]::SetThreadDpiAwarenessContext($context)
}


