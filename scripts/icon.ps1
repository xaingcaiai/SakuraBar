param([Parameter(Mandatory)] [string]$Exe)
$ErrorActionPreference='Stop'
if(!('PetIcon' -as [type])){
 Add-Type -TypeDefinition @'
using System;
using System.IO;
using System.Runtime.InteropServices;
using System.ComponentModel;
public class PetIcon{
 [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)]static extern IntPtr BeginUpdateResource(string path,bool clear);
 [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)]static extern bool UpdateResource(IntPtr file,IntPtr type,IntPtr name,ushort lang,byte[] data,int size);
 [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)]static extern bool EndUpdateResource(IntPtr file,bool discard);
 public static void Add(string dest,string png){
 var img=File.ReadAllBytes(png);
 var f=BeginUpdateResource(dest,false);
 if(f==IntPtr.Zero)throw new Win32Exception();
 var ms=new MemoryStream();var w=new BinaryWriter(ms);
 w.Write((ushort)0);w.Write((ushort)1);w.Write((ushort)1);w.Write(0);w.Write((ushort)1);w.Write((ushort)32);w.Write(img.Length);w.Write((ushort)1);
 var group=ms.ToArray();
 if(!UpdateResource(f,(IntPtr)3,(IntPtr)1,0,img,img.Length)||!UpdateResource(f,(IntPtr)14,(IntPtr)1,0,group,group.Length)){
 var e=new Win32Exception();EndUpdateResource(f,true);throw e;
 }
 if(!EndUpdateResource(f,false))throw new Win32Exception();
 }
}
'@
}
[PetIcon]::Add((Resolve-Path $Exe).Path,(Resolve-Path "$PSScriptRoot/../assets/flowers/lit.png").Path)
