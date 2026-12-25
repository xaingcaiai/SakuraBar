param([Parameter(Mandatory)][string]$Exe)
$p=Start-Process -FilePath $Exe -ArgumentList '--diagnose' -WindowStyle Hidden -PassThru
$lines=for($i=0;$i -lt 33;$i++){Start-Sleep -Milliseconds 1000
$p.Refresh()
if($p.HasExited){break}
[pscustomobject]@{seconds=([DateTime]::Now-$p.StartTime).TotalSeconds;cpu=$p.TotalProcessorTime.TotalSeconds;ws=$p.WorkingSet64;private=$p.PrivateMemorySize64;handles=$p.HandleCount;cores=[Environment]::ProcessorCount}}
$lines | Export-Csv diagnostics/perf.csv -NoTypeInformation
Get-Content diagnostics/report.txt
$lines | Select-Object -First 2
