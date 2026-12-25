param([Parameter(Mandatory)] [string]$Exe,[Parameter(Mandatory)] [string]$Msi)
$ErrorActionPreference='Stop'
$source=(Resolve-Path -LiteralPath $Exe).Path
$out=$ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Msi)
$version=(Get-Content "$PSScriptRoot/../VERSION" -Raw).Trim()
$work=Join-Path $env:TEMP ("SakuraBar-msi-"+[guid]::NewGuid())
New-Item -ItemType Directory -Path $work | Out-Null
$payload=Join-Path $work 'SakuraBar.exe'
Copy-Item -LiteralPath $source -Destination $payload
$len=(Get-Item $payload).Length
$cab=Join-Path $work 'app.cab'
& makecab.exe /D CompressionType=MSZIP $payload $cab | Out-Null
if($LASTEXITCODE -ne 0){throw 'CAB creation failed'}
$installer=New-Object -ComObject WindowsInstaller.Installer
function Invoke-MsiMethod($Obj,$Name,[object[]]$Params=@()){
 $Obj.GetType().InvokeMember($Name,'InvokeMethod',$null,$Obj,$Params)
}
function Set-MsiField($Obj,$Name,$Index,$Value){
 [void]$Obj.GetType().InvokeMember($Name,'SetProperty',$null,$Obj,@($Index,$Value))
}
$db=Invoke-MsiMethod $installer 'OpenDatabase' @($out,3)
function Invoke-MsiSql([string]$Query,$Record=$null){
 try{
 $view=Invoke-MsiMethod $db 'OpenView' @($Query)
 if($null -eq $Record){[void](Invoke-MsiMethod $view 'Execute')}else{[void](Invoke-MsiMethod $view 'Execute' @($Record.PSObject.BaseObject))}
 [void](Invoke-MsiMethod $view 'Close')
 }catch{throw "$Query   $($_.Exception.Message)"}
}
function New-MsiTable($Table,$Definition){
 $def=($Definition -replace '(?m)(^|, )([A-Za-z_]+) ', '$1`$2` ') -replace 'PRIMARY KEY ([a-zA-Z_]+)$','PRIMARY KEY `$1`'
 Invoke-MsiSql "CREATE TABLE ``$Table`` ($def)"
}
function Add-MsiRow($Table,[string]$Cols,[string]$Values){
 $col=($Cols.Split(',') | ForEach-Object {"``$_``"}) -join ','
 Invoke-MsiSql "INSERT INTO ``$Table`` ($col) VALUES ($Values)"
}
New-MsiTable Property 'Property CHAR(72) NOT NULL, Value CHAR(0) NOT NULL LOCALIZABLE PRIMARY KEY Property'
$props=@{ProductCode='{A24E972C-589F-40A3-8A56-C87395EF374F}';UpgradeCode='{C93330C7-0D04-43D1-8EC4-32810D9F8774}';ProductName='SakuraBar';Manufacturer='SakuraBar';ProductLanguage='1033';ProductVersion=$version;ARPNOMODIFY='1';MSIFASTINSTALL='1'}
foreach($key in $props.Keys){Add-MsiRow Property 'Property,Value' "'$key','$($props[$key])'"}
New-MsiTable Directory 'Directory CHAR(72) NOT NULL, Directory_Parent CHAR(72), DefaultDir CHAR(255) NOT NULL LOCALIZABLE PRIMARY KEY Directory'
Add-MsiRow Directory 'Directory,DefaultDir' "'TARGETDIR','SourceDir'"
Add-MsiRow Directory 'Directory,Directory_Parent,DefaultDir' "'LocalAppDataFolder','TARGETDIR','.'"
Add-MsiRow Directory 'Directory,Directory_Parent,DefaultDir' "'ProgramMenuFolder','TARGETDIR','.'"
Add-MsiRow Directory 'Directory,Directory_Parent,DefaultDir' "'APPDIR','LocalAppDataFolder','SakuraBar'"
New-MsiTable Component 'Component CHAR(72) NOT NULL, ComponentId CHAR(38), Directory_ CHAR(72) NOT NULL, Attributes SHORT NOT NULL, Condition CHAR(255), KeyPath CHAR(72) PRIMARY KEY Component'
Add-MsiRow Component 'Component,ComponentId,Directory_,Attributes,KeyPath' "'Main','{90FE25D4-57A5-4979-8080-7C3F289DE827}','APPDIR',260,'Installed'"
New-MsiTable Registry 'Registry CHAR(72) NOT NULL, Root SHORT NOT NULL, Key CHAR(255) NOT NULL LOCALIZABLE, Name CHAR(255) LOCALIZABLE, Value CHAR(0) LOCALIZABLE, Component_ CHAR(72) NOT NULL PRIMARY KEY Registry'
Add-MsiRow Registry 'Registry,Root,Key,Name,Value,Component_' "'Installed',1,'Software\SakuraBar','Version','$version','Main'"
New-MsiTable Feature 'Feature CHAR(38) NOT NULL, Feature_Parent CHAR(38), Title CHAR(64) LOCALIZABLE, Description CHAR(255) LOCALIZABLE, Display SHORT, Level SHORT NOT NULL, Directory_ CHAR(72), Attributes SHORT NOT NULL PRIMARY KEY Feature'
Add-MsiRow Feature 'Feature,Title,Display,Level,Directory_,Attributes' "'Pet','SakuraBar',1,1,'APPDIR',0"
Invoke-MsiSql 'CREATE TABLE `FeatureComponents` (`Feature_` CHAR(38) NOT NULL, `Component_` CHAR(72) NOT NULL PRIMARY KEY `Feature_`, `Component_`)'
Add-MsiRow FeatureComponents 'Feature_,Component_' "'Pet','Main'"
New-MsiTable File 'File CHAR(72) NOT NULL, Component_ CHAR(72) NOT NULL, FileName CHAR(255) NOT NULL LOCALIZABLE, FileSize LONG NOT NULL, Version CHAR(72), Language CHAR(20), Attributes SHORT, Sequence SHORT NOT NULL PRIMARY KEY File'
Add-MsiRow File 'File,Component_,FileName,FileSize,Attributes,Sequence' "'SakuraBar.exe','Main','SAKURA~1.EXE|SakuraBar.exe',$len,512,1"
New-MsiTable Shortcut 'Shortcut CHAR(72) NOT NULL, Directory_ CHAR(72) NOT NULL, Name CHAR(128) NOT NULL LOCALIZABLE, Component_ CHAR(72) NOT NULL, Target CHAR(72) NOT NULL, Arguments CHAR(255), Description CHAR(255) LOCALIZABLE, Hotkey SHORT, Icon_ CHAR(72), IconIndex SHORT, ShowCmd SHORT, WkDir CHAR(72) PRIMARY KEY Shortcut'
Add-MsiRow Shortcut 'Shortcut,Directory_,Name,Component_,Target,WkDir' "'StartMenu','ProgramMenuFolder','SAKURA~1|SakuraBar','Main','[#SakuraBar.exe]','APPDIR'"
New-MsiTable Media 'DiskId SHORT NOT NULL, LastSequence SHORT NOT NULL, DiskPrompt CHAR(64) LOCALIZABLE, Cabinet CHAR(255), VolumeLabel CHAR(32), Source CHAR(72) PRIMARY KEY DiskId'
Add-MsiRow Media 'DiskId,LastSequence,Cabinet' "1,1,'#app.cab'"
foreach($seq in @('InstallExecuteSequence','AdminExecuteSequence')){
 New-MsiTable $seq 'Action CHAR(72) NOT NULL, Condition CHAR(255), Sequence SHORT PRIMARY KEY Action'
 $actions=@('CostInitialize','FileCost','CostFinalize','InstallValidate','InstallInitialize')
 if($seq -eq 'InstallExecuteSequence'){$actions+=@('ProcessComponents','UnpublishFeatures','RemoveRegistryValues','RemoveShortcuts','RemoveFiles','InstallFiles','CreateShortcuts','WriteRegistryValues','RegisterUser','RegisterProduct','PublishFeatures','PublishProduct')}
 else{$actions+=@('InstallAdminPackage','InstallFiles')}
 $actions+='InstallFinalize'
 $n=500;foreach($action in $actions){$n+=100;Add-MsiRow $seq 'Action,Sequence' "'$action',$n"}
}
$rec=Invoke-MsiMethod $installer 'CreateRecord' @(1)
[void](Invoke-MsiMethod $rec 'SetStream' @(1,$cab.ToString()))
Invoke-MsiSql "INSERT INTO ``_Streams`` (``Name``,``Data``) VALUES ('app.cab', ?)" $rec
$summary=$db.GetType().InvokeMember('SummaryInformation','GetProperty',$null,$db,@(20))
Set-MsiField $summary Property 2 'Installation Database'
Set-MsiField $summary Property 3 'SakuraBar'
Set-MsiField $summary Property 4 'SakuraBar'
Set-MsiField $summary Property 7 'x64;1033'
Set-MsiField $summary Property 9 ([guid]::NewGuid().ToString('B').ToUpperInvariant())
Set-MsiField $summary Property 14 500
Set-MsiField $summary Property 15 10
Set-MsiField $summary Property 18 'SakuraBar build'
[void](Invoke-MsiMethod $summary 'Persist')
[void](Invoke-MsiMethod $db 'Commit')
Write-Output $out


