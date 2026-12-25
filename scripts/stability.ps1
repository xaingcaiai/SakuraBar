param([Parameter(Mandatory)][string]$Exe,[int]$Seconds=120)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Windows.Forms
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public class SakuraCheck{
 public delegate bool Callback(IntPtr h,IntPtr arg);
 [DllImport("user32.dll")] static extern bool EnumWindows(Callback cb,IntPtr arg);
 [DllImport("user32.dll")] static extern int GetWindowThreadProcessId(IntPtr hwnd,out int id);
 [DllImport("user32.dll")] static extern int GetWindowLongW(IntPtr hwnd,int idx);
 [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h,int m,int wp,int lp);
 public static IntPtr Window(int pid){IntPtr result=IntPtr.Zero;EnumWindows((h,a)=>{int v;GetWindowThreadProcessId(h,out v);if(v==pid&&(GetWindowLongW(h,-20)&0x80000)!=0)result=h;return true;},IntPtr.Zero);return result;}
 public static void Cmd(IntPtr h,int c,int v){PostMessageW(h,0x8009,c,v);}
}
'@
$proc=Start-Process -FilePath $Exe -ArgumentList '--desktop-test' -WindowStyle Hidden -PassThru
$testForms=@()
function Get-SakuraCounts([string]$phase){
 [Windows.Forms.Application]::DoEvents()
 Start-Sleep -Milliseconds 600
 "$phase $(Get-Content diagnostics/counts.txt -Raw)" | Tee-Object -FilePath diagnostics/count-log.txt -Append
}
try{
 Start-Sleep -Milliseconds 750
 $hw=[SakuraCheck]::Window($proc.Id)
 if(!$hw){throw 'Missing test instance'}
 $other=Start-Process -FilePath $Exe -ArgumentList '--desktop-test' -WindowStyle Hidden -PassThru
 "duplicate exited: $($other.WaitForExit(1500))"
 Get-SakuraCounts 'baseline'
 foreach($i in 1..3){
 $form=New-Object System.Windows.Forms.Form
 $form.Text="SakuraBar check $i";$form.StartPosition='Manual';$form.SetBounds(18*$i,18*$i,175,90)
 $form.Show();$testForms+=$form
 }
 Get-SakuraCounts 'grouped'
 [SakuraCheck]::Cmd($hw,21,0)
 Get-SakuraCounts 'window-mode'
 foreach($form in $testForms){$form.WindowState='Minimized'}
 Get-SakuraCounts 'minimized'
 foreach($form in $testForms){$form.Close()}
 Get-SakuraCounts 'closed'
 [SakuraCheck]::Cmd($hw,69,0)
 [SakuraCheck]::Cmd($hw,67,1)
 [SakuraCheck]::Cmd($hw,36,0)
 $watch=[Diagnostics.Stopwatch]::StartNew()
 $samples=while($watch.Elapsed.TotalSeconds -lt $Seconds){
 $proc.Refresh()
 if($proc.HasExited){throw 'Unexpected exit'}
 $sec=[int][Math]::Floor($watch.Elapsed.TotalSeconds)
 if(($sec%10) -eq 0){[SakuraCheck]::Cmd($hw,(10+[int](($sec/10)%2)),0)}
 [SakuraCheck]::Cmd($hw,@(36,35,36,30,33,36,36,36,36,36)[$sec%10],0)
 [pscustomobject]@{sec=$sec;ws=$proc.WorkingSet64;private=$proc.PrivateMemorySize64;cpu=$proc.TotalProcessorTime.TotalSeconds;handles=$proc.HandleCount}
 Start-Sleep -Milliseconds 1000
 }
 $samples | Export-Csv diagnostics/soak.csv -NoTypeInformation
 $samples | Measure-Object ws,private,handles -Minimum -Maximum
}finally{
 foreach($form in $testForms){$form.Dispose()}
 if($hw){[void][SakuraCheck]::PostMessageW($hw,16,0,0)}
}
