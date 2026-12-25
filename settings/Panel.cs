using System;
using System.IO;
using System.Linq;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using System.Windows.Threading;
using System.Runtime.InteropServices;
using System.Web.Script.Serialization;
using System.Collections.Generic;
using System.Threading;
using System.Text;
using System.Windows.Markup;
using System.Text.RegularExpressions;
using IO=System.IO.Path;

class PanelWindow:Window {
 [DllImport("user32.dll")] static extern bool PostMessage(IntPtr hwnd,int message,IntPtr wp,IntPtr lp);
 [DllImport("user32.dll")] static extern bool IsWindow(IntPtr h);
 static string home,cache;
 static IntPtr host;
 static JavaScriptSerializer json=new JavaScriptSerializer();
 Dictionary<string,object> data;
 string[] pages={"角色与皮肤","外观与尺寸","动画与特效","樱花计数","任务栏行为","性能与节能","启动与通用","关于与更新"};
 string[] glyphs={"\uE77B","\uE790","\uE945","\uE8EF","\uE7F4","\uE945","\uE713","\uE946"};
 StackPanel body=new StackPanel();
 StackPanel nav=new StackPanel();
 TextBlock title;
 Canvas stage;
 Image hero,sleep;
 List<Image> flowers=new List<Image>();
 DateTime lastRead;int page,preview=81;
 DateTime clock=DateTime.Now;
 string skin;
 string unit="朵",what="樱花";
 UniformGrid previews=new UniformGrid{Rows=1,Columns=4};
 void ReadTheme(){
   var dir=Root(skin);unit="朵";what="樱花";bool local=false;
   try{
    var m=json.Deserialize<Dictionary<string,object>>(File.ReadAllText(IO.Combine(dir,"manifest.json")));
    if(m.ContainsKey("counter")){
     var ct=(Dictionary<string,object>)m["counter"];
     if(ct.ContainsKey("name"))what=(string)ct["name"];
     if(ct.ContainsKey("unit"))unit=(string)ct["unit"];
     local=ct.ContainsKey("icons") && (string)ct["icons"]=="local";
    }
   }catch{}
   iconDir=local && File.Exists(IO.Combine(dir,"counter","lit.png"))?IO.Combine(dir,"counter"):IO.Combine(cache,"flowers");
   pages[3]=what+"计数";
   previews.Children.Clear();
   string[] names={"休眠","全亮","点亮第六"+unit,"熄灭第六"+unit};
   for(int i=0;i<4;i++){int j=i;previews.Children.Add(Btn(names[i],()=>{preview=j+80;clock=DateTime.Now;Send(preview);Animate();}));}
 }
 string iconDir;List<Image> shadows=new List<Image>();
 static Brush ColorOf(string hex){return (Brush)new BrushConverter().ConvertFromString(hex);}
 static TextBlock Label(string t,double size=14,string color="#403346",bool bold=false){
 return new TextBlock{Text=t,FontSize=size,Foreground=ColorOf(color),FontWeight=bold?FontWeights.SemiBold:FontWeights.Normal,VerticalAlignment=VerticalAlignment.Center,TextWrapping=TextWrapping.Wrap};
 }
 static Border Box(UIElement child,string bg,double radius=14,double pad=12){return new Border{Child=child,Background=ColorOf(bg),CornerRadius=new CornerRadius(radius),Padding=new Thickness(pad)};}
 static Button Btn(object text,Action action,bool primary=false){
 var b=new Button{Content=text,Background=ColorOf(primary?"#755295":"#F0EAF6"),Foreground=ColorOf(primary?"#FFFFFF":"#624774"),Margin=new Thickness(0,0,7,0),Padding=new Thickness(13,8,13,8),BorderThickness=new Thickness(0),Cursor=System.Windows.Input.Cursors.Hand,FontSize=13};
 b.Template=(ControlTemplate)XamlReader.Parse(@"<ControlTemplate xmlns='http://schemas.microsoft.com/winfx/2006/xaml/presentation' TargetType='Button'><Border Name='b' CornerRadius='9' Background='{TemplateBinding Background}' Padding='{TemplateBinding Padding}'><ContentPresenter HorizontalAlignment='Center' VerticalAlignment='Center'/></Border><ControlTemplate.Triggers><Trigger Property='IsMouseOver' Value='True'><Setter TargetName='b' Property='Opacity' Value='.78'/></Trigger><Trigger Property='IsPressed' Value='True'><Setter TargetName='b' Property='Opacity' Value='.55'/></Trigger></ControlTemplate.Triggers></ControlTemplate>");
 b.Click+=(o,e)=>action();return b;
 }
 static StackPanel Row(params UIElement[] list){var r=new StackPanel{Orientation=Orientation.Horizontal,VerticalAlignment=VerticalAlignment.Center};foreach(var v in list)r.Children.Add(v);return r;}
 static Image Pic(string file,double w){var bi=new BitmapImage();bi.BeginInit();bi.CacheOption=BitmapCacheOption.OnLoad;bi.UriSource=new Uri(file);bi.EndInit();bi.Freeze();return new Image{Source=bi,Width=w,Stretch=Stretch.Uniform};}
 static string Root(string id){return IO.Combine(id=="original"||id=="silver_detective"?cache:home,"characters",id);}
 static void Send(int id,int value=0){if(host!=IntPtr.Zero)PostMessage(host,0x8009,(IntPtr)id,(IntPtr)value);}
 void Add(UIElement item){var b=Box(item,"#EDFffDff",13,13);b.Margin=new Thickness(0,0,7,9);body.Children.Add(b);}
 void Note(string txt){var t=Label(txt,12,"#766887");t.LineHeight=21;t.Margin=new Thickness(3,4,10,9);body.Children.Add(t);}
 void Toggle(string text,string key,int code){
 var b=new CheckBox{IsChecked=Convert.ToBoolean(data[key]),VerticalContentAlignment=VerticalAlignment.Center,HorizontalAlignment=HorizontalAlignment.Right,Cursor=System.Windows.Input.Cursors.Hand};
 b.Template=(ControlTemplate)XamlReader.Parse(@"<ControlTemplate xmlns='http://schemas.microsoft.com/winfx/2006/xaml/presentation' TargetType='CheckBox'><Border Name='bg' Background='#D4C9DC' Width='42' Height='23' CornerRadius='12'><Ellipse Name='knob' Fill='White' Margin='3' Width='17' HorizontalAlignment='Left'/></Border><ControlTemplate.Triggers><Trigger Property='IsChecked' Value='True'><Setter TargetName='knob' Property='HorizontalAlignment' Value='Right'/><Setter TargetName='bg' Property='Background' Value='#956BB7'/></Trigger></ControlTemplate.Triggers></ControlTemplate>");
 b.Click+=(o,e)=>{data[key]=b.IsChecked==true;Send(code,b.IsChecked==true?1:0);};
 var g=new Grid();g.Children.Add(Label(text));g.Children.Add(b);b.ToolTip=text;Add(g);
 }
 void Slide(string text,string key,int code,int min,int max,int step){
 var s=new Slider{Minimum=min,Maximum=max,TickFrequency=step,IsSnapToTickEnabled=true,Value=Convert.ToInt32(data[key]),Width=235,VerticalAlignment=VerticalAlignment.Center,IsMoveToPointEnabled=true};
 var t=Label(text);t.Width=158;var n=Label("   "+s.Value+(max==6?" "+unit:"%"),14,"#815799",true);
 var timer=new DispatcherTimer{Interval=TimeSpan.FromMilliseconds(80)};timer.Tick+=(o,e)=>{timer.Stop();Send(code,(int)s.Value);};
 s.ValueChanged+=(o,e)=>{n.Text="   "+s.Value+(max==6?" "+unit:"%");data[key]=(int)s.Value;timer.Stop();timer.Start();};Add(Row(t,s,n));
 }
 void Choose(string title,string key,int code,string[] names){
 var c=new ComboBox{ItemsSource=names,SelectedIndex=Convert.ToInt32(data[key]),Width=285,Padding=new Thickness(7),FontSize=13};var t=Label(title);t.Width=162;
 c.SelectionChanged+=(o,e)=>{data[key]=c.SelectedIndex;Send(code,c.SelectedIndex);};Add(Row(t,c));
 }
 void LoadPreview(){
 ReadTheme();stage.Children.Clear();flowers.Clear();shadows.Clear();var dir=Root(skin);if(!File.Exists(IO.Combine(dir,"active.png")))dir=Root("original");
 sleep=Pic(IO.Combine(dir,"inactive.png"),211);hero=Pic(IO.Combine(dir,"active.png"),211);
 foreach(var v in new[]{sleep,hero}){stage.Children.Add(v);Canvas.SetLeft(v,67);Canvas.SetTop(v,2);}
 for(int i=0;i<6;i++){
 var f=Pic(IO.Combine(iconDir,"lit.png"),28);flowers.Add(f);stage.Children.Add(f);Canvas.SetLeft(f,261+i*30);Canvas.SetTop(f,78);
 var d=Pic(IO.Combine(iconDir,"dim.png"),26);shadows.Add(d);stage.Children.Insert(0,d);Canvas.SetLeft(d,262+i*30);Canvas.SetTop(d,79);
 }
 stage.Children.Add(Box(null,"#60FFE9FC",2,0));var bar=(Border)stage.Children[stage.Children.Count-1];bar.Height=2;bar.Width=449;Canvas.SetLeft(bar,34);Canvas.SetTop(bar,111);
 Animate();
 }
 void Animate(){
 double s=(DateTime.Now-clock).TotalSeconds;double n=preview==80?0:preview==81?6:preview==82?5+(s-.58)*4:6-Math.Max(0,s-.85)*4;
 n=Math.Max(preview==82||preview==83?5:0,Math.Min(6,n));
 hero.Opacity=Math.Max(0,n-5);sleep.Opacity=1-hero.Opacity;
 for(int i=0;i<6;i++){flowers[i].Opacity=Math.Max(0,Math.Min(1,n-i));shadows[i].Opacity=1-flowers[i].Opacity;}
 
 }
 void SelectSkin(string id){
 File.WriteAllText(IO.Combine(home,"selected.txt"),id,new UTF8Encoding(false));Send(89);skin=id;data["skin"]=id;LoadPreview();ShowPage(0);
 }
 void Import(){
 using(var d=new System.Windows.Forms.FolderBrowserDialog{Description="选择包含 manifest.json 的角色文件夹"}){
 if(d.ShowDialog()!=System.Windows.Forms.DialogResult.OK)return;
 try{
 string folder=d.SelectedPath;
 Func<string,string> check=key=>{var f=new FileInfo(IO.Combine(folder,key));if(!f.Exists||f.Length>(key.EndsWith(".json")?16384:4194304)||(f.Attributes&FileAttributes.ReparsePoint)!=0||(f.Directory.Attributes&FileAttributes.ReparsePoint)!=0)throw new IOException("文件缺失、超限或链接。");return f.FullName;};
 var m=json.Deserialize<Dictionary<string,object>>(File.ReadAllText(check("manifest.json")));string id=(string)m["id"];
 if(!Regex.IsMatch(id,@"\A[a-z0-9_-]{1,48}\z")||Directory.Exists(Root(id)))throw new IOException("请使用唯一的小写角色 ID。");
 var temp=Root("."+Guid.NewGuid().ToString("N"));Directory.CreateDirectory(temp);
 var files=new List<string>{"manifest.json","animations/timing.json","active.png","inactive.png","effects/friend.png","preview.png"};
 if(m.ContainsKey("counter")){
 var ct=(Dictionary<string,object>)m["counter"];
 if(ct.ContainsKey("icons") && (string)ct["icons"]=="local"){files.Add("counter/dim.png");files.Add("counter/lit.png");}}
 foreach(string key in files){
 string src=check(key);string to=IO.Combine(temp,key);
 if(key.EndsWith(".png")){
 var b=BitmapFrame.Create(new Uri(src),BitmapCreateOptions.DelayCreation,BitmapCacheOption.None);
 if(!(b.Decoder is PngBitmapDecoder)||b.PixelWidth>1200||b.PixelHeight>1200||key.EndsWith("active.png")&&(b.PixelWidth!=720||b.PixelHeight!=384))throw new IOException("请检查 PNG 尺寸。");
 }
 Directory.CreateDirectory(IO.GetDirectoryName(to));File.Copy(src,to);
 }
 Directory.Move(temp,Root(id));SelectSkin(id);
 }catch(Exception ex){MessageBox.Show("无法导入。"+ex.Message);}
 }}
 void ShowPage(int p){
 page=p;body.Children.Clear();nav.Children.Clear();title.Text=pages[p];
 for(int i=0;i<pages.Length;i++){int j=i;var icon=Label(glyphs[j]+"   ",15,j==p?"#FFFFFF":"#856A98");icon.FontFamily=new FontFamily("Segoe MDL2 Assets");
 var btn=Btn(Row(icon,Label(pages[j],14,j==p?"#FFFFFF":"#604F70",j==p)),()=>ShowPage(j),p==j);
 btn.Height=43;btn.Margin=new Thickness(0,0,0,5);nav.Children.Add(btn);}
 switch(p){
 case 0:
 var cards=new WrapPanel();
 foreach(var id in new[]{"original","silver_detective"}.Concat(Directory.GetDirectories(IO.Combine(home,"characters")).Select(path=>IO.GetFileName(path)).Where(s=>Regex.IsMatch(s,"^[a-z0-9_-]{1,48}$")))){
 try{var root=Root(id);var d=json.Deserialize<Dictionary<string,object>>(File.ReadAllText(IO.Combine(root,"manifest.json")));
 var pic=Pic(IO.Combine(root,"active.png"),120);var txt=Label((string)d["name"],13,id==skin?"#FFFFFF":"#5F486C",true);txt.HorizontalAlignment=HorizontalAlignment.Center;
 var stack=new StackPanel();stack.Children.Add(pic);stack.Children.Add(txt);var card=Btn(stack,()=>SelectSkin(id),id==skin);card.Margin=new Thickness(0,0,10,8);cards.Children.Add(card);}catch{}
 }
 Add(cards);body.Children.Add(Btn("＋   导入本地角色包",Import));Note("选择角色即可应用。预览操作会在任务栏播放约 2.6 秒。");break;
 case 1:Slide("整体大小","scale",60,50,250,1);Slide("角色与"+what+"透明度","opacity",61,15,100,1);Toggle("锁定水平位置","locked",68);Toggle("完全鼠标穿透","pass",67);body.Children.Add(Btn("恢复默认位置",()=>Send(55)));break;
 case 2:Toggle("轻量特效","light_fx",76);Slide("过渡速度","speed",62,25,300,5);Toggle("待机星光与伙伴轻摆","idle",63);Toggle(what+"光晕与伙伴特效","effects",64);Note("关闭待机动画后，状态稳定时停止重绘。");break;
 case 3:Choose("统计方式","mode",72,new[]{"运行应用 · 合并相同程序","独立窗口","任务栏图标 · 近似值","手动模拟"});Slide("手动亮起数量","manual",71,0,6,1);Note("手动数值只在模拟模式下生效。图标模式按应用标识或程序路径进行合并，钉住但未启动的应用不计入。");break;
 case 4:Toggle("跟随系统任务栏","follow",69);Choose("收起时","hide",73,new[]{"保留暗色角色","只露出脑袋","完全隐藏","保持展开位置"});Toggle("全屏应用时隐藏","full",65);Note("右键托盘图标可选择显示器或恢复显示。每个显示器会记住独立的水平位置。");break;
 case 5:Toggle("节能模式   ·   30 FPS","eco",66);Note("正常模式以 60 FPS 为目标。完全隐藏时暂停绘制，窗口数量仍会更新。");break;
 case 6:Toggle("使用经典右键菜单","classic",74);Toggle("登录 Windows 后自动启动","startup",70);body.Children.Add(Btn("切换暂时隐藏",()=>Send(54)));Note("关闭设置会继续在后台运行。可右键系统托盘中的樱花退出。");break;
 case 7:Add(Label("SakuraBar     /     樱花任务栏     1.1.0",18,"#604B75",true));Note("角色与桌面相伴。每多运行一个应用，就点亮一"+unit+what+"。\n设置保存在本机，当前尚未配置在线发布地址。");body.Children.Add(Btn("检查更新",()=>Send(56)));break;
 }
 }
 PanelWindow(int initial,bool auto){
 data=json.Deserialize<Dictionary<string,object>>(File.ReadAllText(IO.Combine(home,"config.json")));data["startup"]=auto;skin=(string)data["skin"];
 Title="SakuraBar  ·  设置";Width=786;Height=608;WindowStartupLocation=WindowStartupLocation.CenterScreen;WindowStyle=WindowStyle.None;ResizeMode=ResizeMode.NoResize;AllowsTransparency=true;Background=Brushes.Transparent;
 FontFamily=new FontFamily("Microsoft YaHei UI");UseLayoutRounding=true;
 var grid=new Grid();grid.ColumnDefinitions.Add(new ColumnDefinition{Width=new GridLength(182)});grid.ColumnDefinitions.Add(new ColumnDefinition());
 var left=new StackPanel{Margin=new Thickness(19,27,19,18)};
 left.Children.Add(Row(Pic(IO.Combine(cache,"flowers","lit.png"),29),Label(" SakuraBar",18,"#684376",true)));
 nav.Margin=new Thickness(0,29,0,24);left.Children.Add(nav);left.Children.Add(Label("   樱花任务栏   1.1.0",11,"#8A7695"));
 grid.Children.Add(Box(left,"#F4F0E8F6",19,0));
 var right=new StackPanel{Margin=new Thickness(26,19,20,17)};
 var head=new Grid();title=Label("",20,"#45334F",true);head.Children.Add(title);var close=Btn("✕",Close);close.HorizontalAlignment=HorizontalAlignment.Right;head.Children.Add(close);right.Children.Add(head);
 stage=new Canvas{Width=520,Height=133,ClipToBounds=true};
 var heroBox=Box(stage,"#383246",16,0);heroBox.Margin=new Thickness(0,14,7,12);heroBox.ClipToBounds=true;
 heroBox.Background=new LinearGradientBrush(Color.FromRgb(63,50,78),Color.FromRgb(112,90,134),12);
 right.Children.Add(heroBox);LoadPreview();
 
 right.Children.Add(previews);
 right.Children.Add(new ScrollViewer{Content=body,Height=310,Margin=new Thickness(0,18,0,0),VerticalScrollBarVisibility=ScrollBarVisibility.Auto});
 Grid.SetColumn(right,1);grid.Children.Add(right);
 var frame=Box(grid,"#FCFAF8FD",20,1);frame.BorderBrush=ColorOf("#D8CAE5");frame.BorderThickness=new Thickness(1);
 Content=frame;frame.MouseLeftButtonDown+=(s,e)=>{if(e.LeftButton==System.Windows.Input.MouseButtonState.Pressed)DragMove();};
 ShowPage(initial);var timer=new DispatcherTimer{Interval=TimeSpan.FromMilliseconds(33)};
 timer.Tick+=(s,e)=>{if((DateTime.Now-clock).TotalSeconds<3){timer.Interval=TimeSpan.FromMilliseconds(33);Animate();}else timer.Interval=TimeSpan.FromMilliseconds(200);if(host!=IntPtr.Zero&&!IsWindow(host))Close();
 if(host!=IntPtr.Zero&&page>=0&&!IsMouseCaptureWithin)try{
 var latest=File.GetLastWriteTimeUtc(IO.Combine(home,"config.json"));
 if(lastRead!=latest){lastRead=latest;var next=json.Deserialize<Dictionary<string,object>>(File.ReadAllText(IO.Combine(home,"config.json")));
 string selected=(string)next["skin"];if(selected!=skin){next["startup"]=data["startup"];data=next;skin=selected;LoadPreview();ShowPage(page);}}
 }catch(IOException){}};timer.Start();
 KeyDown+=(s,e)=>{if(e.Key==System.Windows.Input.Key.Escape)Close();};
 if(host==IntPtr.Zero)ContentRendered+=(s,e)=>{for(int i=0;i<8;i++){ShowPage(i);UpdateLayout();var img=new RenderTargetBitmap(786,608,96,96,PixelFormats.Pbgra32);img.Render(frame);var png=new PngBitmapEncoder();png.Frames.Add(BitmapFrame.Create(img));using(var f=File.Create(IO.Combine(home,"page"+i+".png")))png.Save(f);}Close();};
 }
 [STAThread]static void Main(string[] args){
 if(args.Length!=4)return;home=args[0];cache=AppDomain.CurrentDomain.BaseDirectory;host=new IntPtr(long.Parse(args[1]));
 bool owner;using(var mutex=new Mutex(true,@"Local\SakuraBar.Panel."+args[1],out owner)){
 if(owner)new Application().Run(new PanelWindow(int.Parse(args[2])-1,bool.Parse(args[3])));
 }
 }
}

