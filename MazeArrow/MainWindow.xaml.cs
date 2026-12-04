using System.Diagnostics;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Interop;
using System.Windows.Media;
using System.Windows.Threading;
using MazeArrow.Game;

namespace MazeArrow;

public partial class MainWindow : Window
{
    readonly Settings _s;
    readonly Stopwatch _sw = new();
    readonly DispatcherTimer _timer = new() { Interval = TimeSpan.FromMilliseconds(250) };
    readonly string _version;
    Level _level = null!;
    int _lives, _errors, _combo;
    double _elapsedBase, _lastRemoveAt;
    bool _finished, _loadingOptions;

    [DllImport("dwmapi.dll")]
    static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int value, int size);

    public MainWindow(Settings settings)
    {
        _s = settings;
        InitializeComponent();
        _version = Assembly.GetExecutingAssembly().GetName().Version?.ToString(3) ?? "?";
        Title = $"MazeArrow {_version}";
        AboutText.Text = $"MazeArrow — version {_version}";

        Sounds.Enabled = _s.Sound;
        Board.Colored = _s.Colored;
        Board.ArrowRemoved += OnArrowRemoved;
        Board.ArrowBlocked += OnArrowBlocked;
        _timer.Tick += (_, _) => UpdateTime();
        SourceInitialized += (_, _) => ApplyTitleBar();
        Closing += (_, _) => SaveProgress();
        Deactivated += (_, _) => { _sw.Stop(); SaveProgress(); };
        Activated += (_, _) => { if (!_finished && Scrim.Visibility != Visibility.Visible) _sw.Start(); };
        PreviewKeyDown += OnKey;

        LoadLevel(restore: true);
    }

    double Elapsed => _elapsedBase + _sw.Elapsed.TotalSeconds;

    // ---------- Niveaux ----------

    void LoadLevel(bool restore)
    {
        int diff = _s.Difficulty, number = _s.Levels[diff];
        _level = LevelFactory.Create(diff, number);
        _lives = 3;
        _errors = 0;
        _combo = 0;
        _elapsedBase = 0;
        _finished = false;

        var saved = _s.Current;
        if (restore && saved != null && saved.GenVersion == LevelFactory.GenVersion && saved.Difficulty == diff
            && saved.Level == number && (_s.Zen || saved.Lives > 0))
        {
            foreach (int id in saved.Removed)
                if (id >= 0 && id < _level.Arrows.Count)
                    _level.Remove(_level.Arrows[id]);
            if (_level.Remaining > 0)
            {
                _errors = saved.Errors;
                _lives = Math.Clamp(saved.Lives, 1, 3);
                _elapsedBase = saved.Elapsed;
            }
            else
            {
                _level = LevelFactory.Create(diff, number);
            }
        }
        _s.Current = null;

        Board.SetLevel(_level);
        Board.InputEnabled = true;
        HideCards();
        LevelText.Text = $"Niveau {number}";
        SubText.Text = diff == 0
            ? $"{_level.DifficultyName}  ·  {_level.ShapeName}  ·  difficulté progressive"
            : $"{_level.DifficultyName}  ·  {_level.ShapeName}";
        UpdateHud();
        _sw.Restart();
        _timer.Start();
        UpdateTime();
    }

    void OnArrowRemoved(Arrow a)
    {
        double now = Elapsed;
        _combo = now - _lastRemoveAt < 1.6 ? _combo + 1 : 0;
        _lastRemoveAt = now;
        UpdateHud();
        if (_level.Remaining == 0) Win();
        else Sounds.Pop(_combo);
    }

    void OnArrowBlocked(Arrow a, Arrow blocker)
    {
        _errors++;
        _combo = 0;
        Sounds.Error();
        if (_s.Zen) return;
        _lives--;
        UpdateHud();
        if (_lives > 0) return;
        _finished = true;
        _sw.Stop();
        Board.InputEnabled = false;
        After(450, () => ShowCard(FailCard));
    }

    void Win()
    {
        _finished = true;
        _sw.Stop();
        _timer.Stop();
        UpdateTime();
        Board.InputEnabled = false;
        Sounds.Win();

        int stars = _errors == 0 ? 3 : _errors <= 2 ? 2 : 1;
        _s.TotalStars += stars;
        int number = _s.Levels[_s.Difficulty];
        _s.Levels[_s.Difficulty] = number + 1;
        _s.Current = null;
        _s.Save();

        var gold = (Brush)FindResource("StarBrush");
        var dim = (Brush)FindResource("ButtonHoverBrush");
        Star1.Foreground = gold;
        Star2.Foreground = stars >= 2 ? gold : dim;
        Star3.Foreground = stars >= 3 ? gold : dim;
        string err = _errors == 0 ? "sans aucune erreur" : _errors == 1 ? "1 erreur" : $"{_errors} erreurs";
        WinStats.Text = $"Niveau {number} en {FormatTime(Elapsed)}, {err}\n{_s.TotalStars} étoiles au total";
        After(520, () => ShowCard(WinCard));
    }

    void SaveProgress()
    {
        if (!_finished && _level != null && _level.Arrows.Any(a => a.Removed))
        {
            _s.Current = new SavedGame
            {
                GenVersion = LevelFactory.GenVersion,
                Difficulty = _s.Difficulty,
                Level = _s.Levels[_s.Difficulty],
                Removed = _level.Arrows.Where(a => a.Removed).Select(a => a.Id).ToList(),
                Errors = _errors,
                Lives = _lives,
                Elapsed = Elapsed,
            };
        }
        else if (!_finished) _s.Current = null;
        _s.Save();
    }

    // ---------- Affichage ----------

    void UpdateHud()
    {
        RemainingText.Text = _level.Remaining.ToString();
        LivesPanel.Visibility = _s.Zen ? Visibility.Collapsed : Visibility.Visible;
        ZenText.Visibility = _s.Zen ? Visibility.Visible : Visibility.Collapsed;
        var on = (Brush)FindResource("ErrorBrush");
        var off = (Brush)FindResource("ButtonHoverBrush");
        Heart1.Foreground = _lives >= 1 ? on : off;
        Heart2.Foreground = _lives >= 2 ? on : off;
        Heart3.Foreground = _lives >= 3 ? on : off;
    }

    void UpdateTime() => TimeText.Text = FormatTime(Elapsed);

    static string FormatTime(double seconds)
    {
        var t = TimeSpan.FromSeconds(seconds);
        return t.TotalHours >= 1 ? $"{(int)t.TotalHours}:{t.Minutes:00}:{t.Seconds:00}" : $"{t.Minutes:00}:{t.Seconds:00}";
    }

    void ApplyTitleBar()
    {
        try
        {
            int dark = Theme.Dark ? 1 : 0;
            DwmSetWindowAttribute(new WindowInteropHelper(this).Handle, 20, ref dark, sizeof(int));
        }
        catch { }
    }

    void After(int ms, Action action)
    {
        var t = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(ms) };
        t.Tick += (_, _) => { t.Stop(); action(); };
        t.Start();
    }

    void ShowCard(FrameworkElement card)
    {
        HideCards();
        Scrim.Visibility = Visibility.Visible;
        card.Visibility = Visibility.Visible;
        _sw.Stop();
    }

    void HideCards()
    {
        Scrim.Visibility = Visibility.Collapsed;
        WinCard.Visibility = FailCard.Visibility = OptionsCard.Visibility = Visibility.Collapsed;
    }

    // ---------- Actions ----------

    void Hint_Click(object sender, RoutedEventArgs e)
    {
        if (!_finished) Board.ShowHint();
    }

    void Restart_Click(object sender, RoutedEventArgs e) => LoadLevel(restore: false);
    void Retry_Click(object sender, RoutedEventArgs e) => LoadLevel(restore: false);
    void Next_Click(object sender, RoutedEventArgs e) => LoadLevel(restore: false);

    void Options_Click(object sender, RoutedEventArgs e) => OpenOptions();

    void OpenOptions()
    {
        if (_finished) return;
        _loadingOptions = true;
        (_s.Dark ? ThemeDark : ThemeLight).IsChecked = true;
        (_s.Zen ? ModeZen : ModeLives).IsChecked = true;
        new[] { Diff0, Diff1, Diff2, Diff3, Diff4 }[_s.Difficulty].IsChecked = true;
        (_s.Colored ? ColorOn : ColorOff).IsChecked = true;
        (_s.Sound ? SoundOn : SoundOff).IsChecked = true;
        OptLevelText.Text = $"Niveau {_s.Levels[_s.Difficulty]}";
        _loadingOptions = false;
        ShowCard(OptionsCard);
    }

    void CloseOptions()
    {
        HideCards();
        _s.Save();
        if (!_finished) _sw.Start();
    }

    void CloseOptions_Click(object sender, RoutedEventArgs e) => CloseOptions();

    void Scrim_Click(object sender, MouseButtonEventArgs e)
    {
        if (e.OriginalSource == Scrim && OptionsCard.Visibility == Visibility.Visible) CloseOptions();
    }

    void Option_Changed(object sender, RoutedEventArgs e)
    {
        if (_loadingOptions) return;
        bool dark = ThemeDark.IsChecked == true;
        if (dark != _s.Dark)
        {
            _s.Dark = dark;
            Theme.Apply(dark);
            ApplyTitleBar();
        }
        bool zen = ModeZen.IsChecked == true;
        if (zen != _s.Zen)
        {
            _s.Zen = zen;
            _lives = 3;
        }
        _s.Colored = ColorOn.IsChecked == true;
        _s.Sound = SoundOn.IsChecked == true;
        Sounds.Enabled = _s.Sound;
        Board.Colored = _s.Colored;
        Board.Refresh();
        UpdateHud();
    }

    void Difficulty_Changed(object sender, RoutedEventArgs e)
    {
        if (_loadingOptions) return;
        int diff = Array.IndexOf(new[] { Diff0, Diff1, Diff2, Diff3, Diff4 }, (RadioButton)sender);
        if (diff < 0 || diff == _s.Difficulty) return;
        _s.Difficulty = diff;
        ReloadFromOptions();
    }

    void PrevLevel_Click(object sender, RoutedEventArgs e)
    {
        if (_s.Levels[_s.Difficulty] <= 1) return;
        _s.Levels[_s.Difficulty]--;
        ReloadFromOptions();
    }

    void SkipLevel_Click(object sender, RoutedEventArgs e)
    {
        _s.Levels[_s.Difficulty]++;
        ReloadFromOptions();
    }

    void ReloadFromOptions()
    {
        LoadLevel(restore: false);
        OptLevelText.Text = $"Niveau {_s.Levels[_s.Difficulty]}";
        ShowCard(OptionsCard);
    }

    void OnKey(object sender, KeyEventArgs e)
    {
        bool options = OptionsCard.Visibility == Visibility.Visible;
        bool win = WinCard.Visibility == Visibility.Visible;
        bool fail = FailCard.Visibility == Visibility.Visible;
        switch (e.Key)
        {
            case Key.Escape when options: CloseOptions(); break;
            case Key.Enter or Key.Space when win || fail: LoadLevel(restore: false); break;
            case Key.H when !options && !_finished: Board.ShowHint(); break;
            case Key.R when !options && !win: LoadLevel(restore: false); break;
            case Key.O when !options && !_finished: OpenOptions(); break;
            case Key.D0 or Key.NumPad0 or Key.Home when !options: Board.ResetView(); break;
            default: return;
        }
        e.Handled = true;
    }
}
