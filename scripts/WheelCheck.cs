using System;
using System.IO;
using System.Linq;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Windows.Forms;
using System.Diagnostics;
using System.Threading;
using System.Runtime.InteropServices;
using System.Text;
class Check:Form{
 [StructLayout(LayoutKind.Sequential)] public struct R{public int l,t,r,b; public int W{get{return r-l;}}}
 public delegate bool CB(IntPtr h,IntPtr arg);
 [DllImport("user32.dll")] static extern bool EnumWindows(CB cb,IntPtr arg);
 [DllImport("user32.dll")] static extern int GetWindowThreadProcessId(IntPtr hwnd,out int id);
 [DllImport("user32.dll")] static extern int GetWindowLongW(IntPtr hwnd,int idx);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetWindowTextW(IntPtr h,StringBuilder text,int n);
 [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h,out R r);
 [DllImport("user32.dll")] static extern bool PostMessageW(IntPtr h,int m,int wp,int lp);
 [DllImport("user32.dll")] static extern bool SetProcessDpiAwarenessContext(IntPtr ctx);
 [DllImport("user32.dll")] static extern bool SetCursorPos(int x,int y);
 [DllImport("user32.dll")] static extern bool GetCursorPos(out Point p);
 [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr hwnd);
 [DllImport("user32.dll")] static extern bool IsWindow(IntPtr hwnd);
 [DllImport("user32.dll")] static extern int GetGuiResources(IntPtr p,int type);
 static Process proc;
 static IntPtr visual,hit,wheel;
 static R Rect(IntPtr h){R r;GetWindowRect(h,out r);return r;}
 static void Get(){
 wheel=IntPtr.Zero;
 EnumWindows((h,a)=>{int pid;GetWindowThreadProcessId(h,out pid);
 if(pid==proc.Id && (GetWindowLongW(h,-20)&0x80000)!=0){
 StringBuilder b=new StringBuilder(120);GetWindowTextW(h,b,120);
 if(mode=="shots")Log("HWND="+h+" name="+b+" width="+Rect(h).W+" shown="+IsWindowVisible(h));if(b.ToString()=="SakuraBar.Wheel")wheel=h;
 else if((GetWindowLongW(h,-20)&32)!=0)visual=h;else hit=h;
 }return true;},IntPtr.Zero);
 }
 static void Wait(int ms){var s=Stopwatch.StartNew();while(s.ElapsedMilliseconds<ms){Application.DoEvents();Thread.Sleep(2);}}
 static void Command(int code,int value=0){PostMessageW(visual,0x8009,code,value);}
 static void Toggle(){PostMessageW(hit,517,0,0);}
 static Point Polar(double deg,double r){
 R w=Rect(wheel);double scale=w.W/456.0;double t=deg*Math.PI/180;
 return new Point((int)((228-r*Math.Cos(t))*scale),(int)((228-r*Math.Sin(t))*scale));
 }
 static void Tap(double deg,double r=125,bool cursor=false){
 var pt=Polar(deg,r);if(cursor){var w=Rect(wheel);SetCursorPos(w.l+pt.X,w.t+pt.Y);return;}
 PostMessageW(wheel,513,1,pt.X+(pt.Y<<16));PostMessageW(wheel,514,0,pt.X+(pt.Y<<16));
 }
 static string mode;static StreamWriter log;
 static void Log(string s){log.WriteLine(s);log.Flush();}
 static void Require(bool b,string s){Log(s+" "+b);if(!b)throw new Exception(s);}
 static void Start(string exe){
 visual=hit=wheel=IntPtr.Zero;
 var t=Stopwatch.StartNew();proc=Process.Start(new ProcessStartInfo(exe,mode=="cycle"?"--desktop-test --cycle":"--desktop-test"){UseShellExecute=false,CreateNoWindow=true});
 while(t.ElapsedMilliseconds<4000){Get();if(visual!=IntPtr.Zero && IsWindowVisible(visual))break;Thread.Sleep(2);}
 Log("startup_ms "+t.ElapsedMilliseconds);Require(IsWindowVisible(visual),"overlay");
 }
 static void ClosePet(){if(visual!=IntPtr.Zero)PostMessageW(visual,16,0,0);if(proc!=null){proc.WaitForExit(1500);proc.Dispose();proc=null;}}
 static void Stats(int step){proc.Refresh();Log(string.Format("sample {0} {1} {2} {3} {4} {5} {6} {7}",step,proc.WorkingSet64,proc.PrivateMemorySize64,proc.HandleCount,GetGuiResources(proc.Handle,0),GetGuiResources(proc.Handle,1),proc.TotalProcessorTime.TotalSeconds,DateTime.UtcNow.Ticks));}
 static void Open(){Toggle();Wait(305);Get();Require(IsWindowVisible(wheel),"open");}
 static void Cycle(){
 Command(69);Command(33);Command(63);Command(68,1);Command(65);Wait(550);Stats(0);
 for(int i=1;i<=100;i++){
 Toggle();Wait(280);Get();if(!IsWindowVisible(wheel))throw new Exception("open "+i);
 if(i%4==0){Tap(33.75);Wait(190);}
 if(i%2==0)Toggle();else PostMessageW(wheel,256,27,0);
 Wait(220);if(IsWindow(wheel))throw new Exception("close "+i);
 if(i==1||i%10==0)Stats(i);
 }
 Wait(1000);Stats(101);Open();Stats(102);Wait(5000);Stats(103);Toggle();Wait(280);Stats(104);
 }
 static void Edges(){
 Point prev;GetCursorPos(out prev);
 try{
 Command(65);Command(69);Command(36);Command(11);Wait(450);
 var d=Screen.PrimaryScreen.Bounds; Log(d.ToString());
 foreach(int size in new[]{50,250}){
 Command(60,size);Wait(320);
 foreach(int side in new[]{0,1}){
 var r=Rect(visual);
 SetCursorPos(r.l+(int)(r.W*0.28),r.t+(r.b-r.t)/2);Wait(65);
 PostMessageW(hit,513,1,0);Wait(90);
 Point p;GetCursorPos(out p);Log("start "+p+" window "+r.l+".."+r.r);
 SetCursorPos(side==0?d.Left+3:d.Right-4,d.Bottom-180);Wait(200);GetCursorPos(out p);Log("end "+p);
 PostMessageW(hit,514,0,0);Wait(105);
 r=Rect(visual);
 Log("result "+r.l+".."+r.r);Require(side==0?r.l==d.Left:r.r==d.Right,"drag "+size+" "+side);
 Open();Tap(56.25);Wait(195);
 SetCursorPos(d.Left+d.Width/2,d.Bottom-250);Wait(135);
 Require(Rect(visual).l==r.l,"stationary after menu click");
 var w=Rect(wheel);
 Log("x "+w.l+".."+w.r+" y "+w.t+".."+w.b+" roleTop "+r.t);
 Require(w.l>=d.Left&&w.r<=d.Right&&w.t>=d.Top&&w.b<=r.t,"bounds");
 Toggle();Wait(75);Toggle();Wait(235);Get();
 Require(IsWindowVisible(wheel),"bounce");
 Toggle();Wait(235);Require(!IsWindow(wheel),"destroyed");
 }
 }
 }finally{SetCursorPos(prev.X,prev.Y);}
 }
 static void UI(){
 Command(69);Command(35);Wait(550);Open();
 Tap(11.25);Wait(200);Tap(33.75,193);Wait(350);CheckConfig("skin","\"silver_detective\"");
 Tap(33.75);Wait(190);Tap(58.8,193);Wait(180);CheckConfig("scale","125");
 PostMessageW(wheel,522,120<<16,0);Wait(170);CheckConfig("scale","130");
 Tap(56.25);Wait(190);Tap(109.2,193);Wait(180);CheckConfig("opacity","80");
 PostMessageW(wheel,522,-120<<16,0);Wait(170);CheckConfig("opacity","75");
 Tap(101.25);Wait(180);Tap(73.5,193);Wait(190);CheckConfig("light_fx","true");
 Tap(92,193);Wait(180);CheckConfig("effects","false");
 Tap(55,193);Wait(190);CheckConfig("effects","true");
 Tap(110.5,193);Wait(190);CheckConfig("idle","false");
 Tap(129,193);Wait(1200);Tap(147.5,193);Wait(1150);
 Tap(123.75);Wait(300);CheckConfig("locked","true");Require(!IsWindow(wheel),"closed");
 Open();Tap(146.25);Wait(320);Require(!IsWindowVisible(visual),"hide");Command(54);Wait(220);Require(IsWindowVisible(visual),"restore");
 Open();Tap(78.75);Wait(1600);var panels=Process.GetProcessesByName("SakuraBar.Panel").Where(p=>p.MainModule.FileName.StartsWith(Environment.CurrentDirectory)).ToArray();
 Require(panels.Length==1,"settings");panels[0].CloseMainWindow();Wait(350);
 Open();Tap(168.75);Require(proc.WaitForExit(1400),"quit");
 }
 static void CheckConfig(string key,string val){string json=File.ReadAllText("diagnostics/config.json");Require(json.Contains("\""+key+"\": "+val),key+" "+val);}
 static Check back;
 protected override bool ShowWithoutActivation{get{return true;}}
 protected override void OnPaint(PaintEventArgs e){
 var g=e.Graphics;g.SmoothingMode=SmoothingMode.AntiAlias;
 using(var b=new LinearGradientBrush(ClientRectangle,Color.FromArgb(62,49,84),Color.FromArgb(32,51,84),24f))g.FillRectangle(b,ClientRectangle);
 using(var b=new SolidBrush(Color.FromArgb(20,214,152,234))){g.FillEllipse(b,-230,100,595,595);g.FillEllipse(b,620,-240,590,590);}
 using(var p=new Pen(Color.FromArgb(30,240,212,254),1.5f)){g.DrawEllipse(p,-242,87,620,620);g.DrawEllipse(p,608,-252,614,614);}
 using(var b=new SolidBrush(Color.FromArgb(33,28,50)))g.FillRectangle(b,0,Height-43,Width,43);
 using(var p=new Pen(Color.FromArgb(140,209,190,220),1.5f))g.DrawLine(p,0,Height-43,Width,Height-43);
 }
 static Bitmap Crop(){
 var bmp=new Bitmap(back.Width,back.Height,PixelFormat.Format24bppRgb);
 using(var g=Graphics.FromImage(bmp)){g.CopyFromScreen(back.Left,back.Top,0,0,back.Size);}
 return bmp;
 }
 static void Snap(string name){using(var b=Crop()){b.Save(name+".png",ImageFormat.Png);}}
 static void Demo(bool record){
 Point prev;GetCursorPos(out prev);
 try{
 Command(69);Command(60,200);Command(36);Wait(800);
 R r=Rect(visual);int hand=r.b-(int)Math.Round(r.W*4.0/430.0);int center=r.l+(int)(r.W*121.0/430.0);
 back=new Check{FormBorderStyle=FormBorderStyle.None,ShowInTaskbar=false,StartPosition=FormStartPosition.Manual};
 back.SetBounds(center-316,hand-393,736,436);back.Show();back.Refresh();Wait(200);
 SetCursorPos(center,hand-42);
 if(record){Record();return;}
 Toggle();Wait(440);Get();Snap("debug");Require(IsWindowVisible(wheel),"open");Snap("wheel-cat");
 Tap(11.25,125,true);Wait(140);Tap(11.25);Wait(240);Snap("wheel-skins");
 Tap(33.75,193,true);Tap(33.75,193);Wait(610);
 Tap(33.75,125,true);Wait(150);Tap(33.75);Wait(260);Snap("wheel-scale");
 Tap(56.25,125,true);Tap(56.25);Wait(250);Snap("wheel-opacity");
 Tap(101.25,125,true);Tap(101.25);Wait(260);Snap("wheel-fx");
 PostMessageW(wheel,256,27,0);Wait(300);
 Open();Tap(168.75,125,true);Wait(175);Snap("wheel-exit");
 Tap(78.75,125,true);Wait(160);Snap("wheel-silver");
 }finally{SetCursorPos(prev.X,prev.Y);if(back!=null)back.Close();}
 }
 static void Record(){
 int n=0;long last=0;
 using(var raw=new BinaryWriter(new FileStream("record.bgr",FileMode.Create,FileAccess.Write,FileShare.Read))){
 var w=Stopwatch.StartNew();
 while(n<360){
 Application.DoEvents();
 if(w.ElapsedMilliseconds<n*1000/30){Thread.Sleep(1);continue;}
 switch(n){
 case 12:Toggle();break;
 case 28:Get();Tap(11.25,125,true);break;
 case 41:Tap(11.25);break;
 case 57:Tap(33.75,193,true);break;
 case 68:Tap(33.75,193);break;
 case 96:Tap(33.75,125,true);break;
 case 107:Tap(33.75);break;
 case 131:Tap(56.25,125,true);break;
 case 138:Tap(56.25);break;
 case 160:Tap(101.25,125,true);break;
 case 171:Tap(101.25);break;
 case 188:Tap(147.5,193,true);break;
 case 196:Tap(147.5,193);break;
 case 238:Tap(129,193,true);break;
 case 250:Tap(129,193);break;
 case 290:Tap(78.75,125,true);break;
 case 310:PostMessageW(wheel,256,27,0);break;
 case 322:Command(35);break;
 case 341:Command(36);break;
 }
 using(var b=Crop()){
 Point pt;GetCursorPos(out pt);using(var g=Graphics.FromImage(b)){Cursors.Default.Draw(g,new Rectangle(pt.X-back.Left,pt.Y-back.Top,26,26));}
 var d=b.LockBits(new Rectangle(0,0,b.Width,b.Height),ImageLockMode.ReadOnly,b.PixelFormat);
 var buf=new byte[d.Stride*d.Height];Marshal.Copy(d.Scan0,buf,0,buf.Length);raw.Write(buf);b.UnlockBits(d);
 }
 last=w.ElapsedMilliseconds;n++;
 }}
 Log("recorded "+n+" frames in "+last+" ms");
 }
 [STAThread]static int Main(string[] args){
 SetProcessDpiAwarenessContext((IntPtr)(-4));mode=args[1];
 using(log=new StreamWriter(mode+".txt",false)){
 try{
 Start(args[0]);
 if(mode=="cycle" || mode=="live")Cycle();else if(mode=="edges")Edges();else if(mode=="ui")UI();else if(mode=="startup"){for(int i=1;i<7;i++){ClosePet();Start(args[0]);}}else Demo(mode=="record");
 return 0;
 }catch(Exception e){Log(e.ToString());return 1;}finally{ClosePet();}
 }}
}


