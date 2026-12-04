using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Interop;

namespace MazeArrow;

public partial class App : Application
{
    const string MutexName = "MazeArrow.SingleInstance.7c1f4f0e";
    const string EventName = "MazeArrow.Activate.7c1f4f0e";

    Mutex? _mutex;
    EventWaitHandle? _signal;

    [DllImport("user32.dll")] static extern bool AllowSetForegroundWindow(int processId);
    [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr hWnd);

    protected override void OnStartup(StartupEventArgs e)
    {
        base.OnStartup(e);

        // Vérification interne : MazeArrow.exe --selftest <fichier de rapport>
        if (e.Args.Length == 2 && e.Args[0] == "--selftest")
        {
            System.IO.File.WriteAllText(e.Args[1], Game.SelfTest.Run());
            Shutdown();
            return;
        }

        // Parcours automatique de l'interface : MazeArrow.exe --autotest <dossier de captures>
        if (e.Args.Length == 2 && e.Args[0] == "--autotest")
        {
            Settings.ReadOnly = true;
            Sounds.Enabled = false;
            Theme.Apply(false);
            var test = new MainWindow(new Settings { Sound = false });
            MainWindow = test;
            test.Show();
            test.RunAutoTest(e.Args[1]);
            return;
        }

        // Instance unique : un second lancement réactive la fenêtre existante.
        _mutex = new Mutex(true, MutexName, out bool created);
        if (!created)
        {
            try
            {
                AllowSetForegroundWindow(-1);
                EventWaitHandle.OpenExisting(EventName).Set();
            }
            catch { }
            Shutdown();
            return;
        }

        _signal = new EventWaitHandle(false, EventResetMode.AutoReset, EventName);
        new Thread(() =>
        {
            while (_signal.WaitOne()) Dispatcher.BeginInvoke(ActivateMainWindow);
        }) { IsBackground = true }.Start();

        Sounds.Init();
        var settings = Settings.Load();
        Theme.Apply(settings.Dark);
        MainWindow = new MainWindow(settings);
        MainWindow.Show();
    }

    void ActivateMainWindow()
    {
        var w = MainWindow;
        if (w == null) return;
        if (w.WindowState == WindowState.Minimized) w.WindowState = WindowState.Normal;
        w.Show();
        w.Activate();
        w.Topmost = true;
        w.Topmost = false;
        SetForegroundWindow(new WindowInteropHelper(w).Handle);
    }
}
