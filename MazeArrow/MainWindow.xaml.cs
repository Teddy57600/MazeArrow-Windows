using System.Diagnostics;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Interop;
using System.Windows.Media;
using System.Windows.Media.Animation;
using System.Windows.Threading;
using MazeArrow.Game;

namespace MazeArrow;

public partial class MainWindow : Window
{
    const int PageSize = 50;
    const double ProgressDuration = 0.25;

    readonly Settings _s;
    readonly Stopwatch _sw = new();
    readonly DispatcherTimer _timer = new() { Interval = TimeSpan.FromMilliseconds(250) };
    readonly string _version;
    Level _level = null!;
    int _lives, _errors, _combo, _levelNumber;
    double _elapsedBase, _lastRemoveAt;
    double _progress = -1; // valeur affichée par la barre de progression ; -1 = à placer sans animation
    bool _finished, _loadingOptions, _undoUsed;

    /// <summary>Étape du tutoriel : 0 = pas de tutoriel, 1 à 3 = étapes guidées, 4 = fin libre.</summary>
    int _tutorial;

    int _levelsDiff, _levelsPage;
    bool _fullscreen, _wasMaximized;
    WindowPlacement? _normal;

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
        Board.GuideShown += _ => { if (_tutorial == 3) SetTutorialStep(4); };
        _timer.Tick += (_, _) => UpdateTime();
        SourceInitialized += (_, _) => ApplyTitleBar();
        Closing += (_, _) => { SavePlacement(); SaveProgress(); };
        Deactivated += (_, _) => { _sw.Stop(); SaveProgress(); };
        Activated += (_, _) => { if (!_finished && _tutorial == 0 && Scrim.Visibility != Visibility.Visible) _sw.Start(); };
        SizeChanged += (_, _) => TrackPlacement();
        LocationChanged += (_, _) => TrackPlacement();
        PreviewKeyDown += OnKey;

        RestorePlacement();
        Loaded += (_, _) => TrackPlacement(); // sans cela, une fenêtre jamais déplacée ne serait pas mémorisée
        if (_s.TutorialDone) LoadLevel(restore: true);
        else StartTutorial();
    }

    double Elapsed => _elapsedBase + _sw.Elapsed.TotalSeconds;

    // ---------- Niveaux ----------

    void LoadLevel(bool restore)
    {
        if (_tutorial > 0) _s.TutorialDone = true; // quitter le tutoriel par un autre chemin le termine aussi
        _tutorial = 0;
        TutorialBanner.Visibility = Visibility.Collapsed;
        Board.SetTopInset(0);

        int diff = _s.Difficulty, number = _s.Levels[diff];
        _s.Unlocked[diff] = Math.Max(_s.Unlocked[diff], number);
        _level = LevelFactory.Create(diff, number);
        _levelNumber = number;
        _lives = 3;
        _errors = 0;
        _combo = 0;
        _elapsedBase = 0;
        _finished = false;
        _undoUsed = false;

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
                _undoUsed = saved.UndoUsed;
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
        ZenText.Text = "Mode zen";
        _progress = -1; // nouvelle partie : la barre se place sans animation
        UpdateHud();
        _sw.Restart();
        _timer.Start();
        UpdateTime();
    }

    void OnArrowRemoved(Arrow a)
    {
        if (_tutorial > 0)
        {
            Sounds.Pop(0);
            UpdateHud();
            if (_level.Remaining == 0) After(520, () => { if (_tutorial > 0) FinishTutorial(); });
            else if (_tutorial == 1 || _tutorial == 2) SetTutorialStep(2);
            else if (_tutorial == 3) SetTutorialStep(4);
            return;
        }

        double now = Elapsed;
        _combo = now - _lastRemoveAt < 1.6 ? _combo + 1 : 0;
        _lastRemoveAt = now;
        UpdateHud();
        if (_level.Remaining == 0) Win();
        else Sounds.Pop(_combo);
    }

    void OnArrowBlocked(Arrow a, Arrow blocker)
    {
        Sounds.Error();
        if (_tutorial > 0)
        {
            if (_tutorial == 2) SetTutorialStep(3);
            return;
        }

        _errors++;
        _combo = 0;
        if (!_s.Zen) _lives--;
        UpdateHud();
        if (_s.Zen || _lives > 0) return;
        _finished = true;
        _sw.Stop();
        Board.InputEnabled = false;
        UpdateHud();
        After(450, () =>
        {
            if (!_finished || _lives > 0) return; // l'erreur a été annulée entre-temps
            UndoFail.Visibility = _undoUsed ? Visibility.Collapsed : Visibility.Visible;
            ShowCard(FailCard);
        });
    }

    void Win()
    {
        _finished = true;
        _sw.Stop();
        _timer.Stop();
        UpdateTime();
        UpdateHud();
        Board.InputEnabled = false;
        Sounds.Win();

        int stars = _errors == 0 ? 3 : _errors <= 2 ? 2 : 1;
        int diff = _s.Difficulty, number = _levelNumber;
        _s.TotalStars += stars;
        _s.Levels[diff] = number + 1;
        _s.Unlocked[diff] = Math.Max(_s.Unlocked[diff], number + 1);
        var record = _s.Record(diff, number);
        _s.Records[Settings.Key(diff, number)] = new LevelRecord
        {
            Stars = Math.Max(stars, record?.Stars ?? 0),
            Time = record == null ? Elapsed : Math.Min(Elapsed, record.Time),
        };
        _s.Current = null;
        _s.Save();

        var gold = (Brush)FindResource("StarBrush");
        var dim = (Brush)FindResource("ButtonHoverBrush");
        Star1.Foreground = gold;
        Star2.Foreground = stars >= 2 ? gold : dim;
        Star3.Foreground = stars >= 3 ? gold : dim;
        string err = _errors == 0 ? "sans aucune erreur" : _errors == 1 ? "1 erreur" : $"{_errors} erreurs";
        WinStats.Text = $"Niveau {number} en {FormatTime(Elapsed)}, {err}\n{_s.TotalStars} étoiles au total";
        After(520, () => { if (_finished && _tutorial == 0) ShowCard(WinCard); });
    }

    /// <summary>Annule la dernière erreur : la vie et l'étoile sont rendues. Une seule fois par niveau.</summary>
    void Undo()
    {
        if (_tutorial > 0 || _undoUsed || _errors == 0) return;
        bool failed = _finished && _level.Remaining > 0;
        if (_finished && !failed) return;

        _errors--;
        _undoUsed = true;
        if (!_s.Zen) _lives = Math.Min(3, _lives + 1);
        if (failed)
        {
            _finished = false;
            Board.InputEnabled = true;
            HideCards();
            _sw.Start();
        }
        Sounds.Pop(0);
        UpdateHud();
    }

    void SaveProgress()
    {
        if (_tutorial == 0 && !_finished && _level != null)
        {
            _s.Current = _level.Arrows.Any(a => a.Removed) || _errors > 0
                ? new SavedGame
                {
                    GenVersion = LevelFactory.GenVersion,
                    Difficulty = _s.Difficulty,
                    Level = _levelNumber,
                    Removed = _level.Arrows.Where(a => a.Removed).Select(a => a.Id).ToList(),
                    Errors = _errors,
                    Lives = _lives,
                    Elapsed = Elapsed,
                    UndoUsed = _undoUsed,
                }
                : null;
        }
        _s.Save();
    }

    // ---------- Tutoriel ----------

    void StartTutorial()
    {
        HideCards();
        _tutorial = 1;
        _level = LevelFactory.CreateTutorial();
        _lives = 3;
        _errors = 0;
        _combo = 0;
        _elapsedBase = 0;
        _finished = false;
        _undoUsed = false;
        _sw.Reset();
        _timer.Stop();

        Board.SetTopInset(70);
        Board.SetLevel(_level);
        Board.InputEnabled = true;
        LevelText.Text = "Tutoriel";
        SubText.Text = "Trois étapes pour apprendre les règles";
        ZenText.Text = "Entraînement";
        TutorialBanner.Visibility = Visibility.Visible;
        _progress = -1;
        UpdateHud();
        UpdateTime();
        SetTutorialStep(1);
    }

    void SetTutorialStep(int step)
    {
        Arrow? coach = null;
        if (step == 1) coach = _level.Arrows.FirstOrDefault(a => !a.Removed && _level.FirstBlocker(a, out _) == null);
        if (step == 2)
        {
            coach = _level.Arrows.FirstOrDefault(a => !a.Removed && _level.FirstBlocker(a, out _) != null);
            if (coach == null) step = 3; // plus aucune flèche bloquée à montrer
        }
        _tutorial = step;
        Board.SetCoach(coach);
        TutorialStep.Text = step <= 3 ? $"{step} / 3" : "Bravo";
        TutorialText.Text = step switch
        {
            1 => "Cliquez sur la flèche qui clignote : sa voie est libre, elle sort du plateau.",
            2 => "Cette flèche-ci est bloquée par une autre. Cliquez-la pour voir ce qui se passe.",
            3 => "Maintenez le clic droit sur une flèche pour voir sa trajectoire.",
            _ => "À vous de jouer : videz le plateau !",
        };
    }

    void FinishTutorial()
    {
        _s.TutorialDone = true;
        _tutorial = 0;
        Board.SetCoach(null);
        _s.Save();
        LoadLevel(restore: true);
    }

    // ---------- Affichage ----------

    void UpdateHud()
    {
        RemainingText.Text = _level.Remaining.ToString();
        bool hearts = !_s.Zen && _tutorial == 0;
        LivesPanel.Visibility = hearts ? Visibility.Visible : Visibility.Collapsed;
        ZenText.Visibility = hearts ? Visibility.Collapsed : Visibility.Visible;
        var on = (Brush)FindResource("ErrorBrush");
        var off = (Brush)FindResource("ButtonHoverBrush");
        Heart1.Foreground = _lives >= 1 ? on : off;
        Heart2.Foreground = _lives >= 2 ? on : off;
        Heart3.Foreground = _lives >= 3 ? on : off;
        UndoPill.Visibility = _tutorial == 0 && !_undoUsed && _errors > 0 && !_finished
            ? Visibility.Visible
            : Visibility.Collapsed;
        UpdateProgress();
    }

    /// <summary>Part des flèches déjà sorties, de 0 à 1.</summary>
    double Progress => _level.Arrows.Count == 0 ? 0 : 1 - (double)_level.Remaining / _level.Arrows.Count;

    /// <summary>Barre de progression : elle avance en douceur à chaque flèche sortie.</summary>
    void UpdateProgress()
    {
        double value = Progress;
        if (value == _progress) return;
        bool animate = _progress >= 0;
        _progress = value;
        ProgressScale.BeginAnimation(ScaleTransform.ScaleXProperty, animate
            ? new DoubleAnimation(value, TimeSpan.FromSeconds(ProgressDuration)) { EasingFunction = new CubicEase { EasingMode = EasingMode.EaseOut } }
            : null);
        if (!animate) ProgressScale.ScaleX = value;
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
        WinCard.Visibility = FailCard.Visibility = OptionsCard.Visibility = LevelsCard.Visibility = Visibility.Collapsed;
    }

    void ResumeClock()
    {
        if (!_finished && _tutorial == 0) _sw.Start();
    }

    // ---------- Fenêtre : taille, position, plein écran ----------

    void RestorePlacement()
    {
        var w = _s.Window;
        if (w == null || w.W < 300 || w.H < 200) return;
        _normal = new WindowPlacement { X = w.X, Y = w.Y, W = w.W, H = w.H };

        // La taille enregistrée est celle de la zone de jeu : on laisse WPF en déduire celle de la fenêtre.
        Root.Width = w.W;
        Root.Height = w.H;
        SizeToContent = SizeToContent.WidthAndHeight;

        double left = SystemParameters.VirtualScreenLeft, top = SystemParameters.VirtualScreenTop;
        double right = left + SystemParameters.VirtualScreenWidth, bottom = top + SystemParameters.VirtualScreenHeight;
        if (w.X + w.W - 100 >= left && w.X + 100 <= right && w.Y >= top - 10 && w.Y + 60 <= bottom)
        {
            WindowStartupLocation = WindowStartupLocation.Manual;
            Left = w.X;
            Top = w.Y;
        }

        Loaded += (_, _) =>
        {
            SizeToContent = SizeToContent.Manual;
            Root.Width = double.NaN;
            Root.Height = double.NaN;
            if (w.Fullscreen) SetFullscreen(true, w.Maximized);
            else if (w.Maximized) WindowState = WindowState.Maximized;
        };
    }

    void TrackPlacement()
    {
        if (!IsLoaded || _fullscreen || WindowState != WindowState.Normal || Root.ActualWidth < 300) return;
        _normal = new WindowPlacement { X = Left, Y = Top, W = Root.ActualWidth, H = Root.ActualHeight };
    }

    void SavePlacement()
    {
        if (_normal == null) return;
        _normal.Maximized = _fullscreen ? _wasMaximized : WindowState == WindowState.Maximized;
        _normal.Fullscreen = _fullscreen;
        _s.Window = _normal;
    }

    void SetFullscreen(bool on, bool? maximizedBefore = null)
    {
        if (on == _fullscreen) return;
        if (on)
        {
            _wasMaximized = maximizedBefore ?? WindowState == WindowState.Maximized;
            _fullscreen = true;
            // Sans cadre, une fenêtre agrandie couvre tout l'écran, barre des tâches comprise.
            WindowState = WindowState.Normal;
            WindowStyle = WindowStyle.None;
            ResizeMode = ResizeMode.NoResize;
            WindowState = WindowState.Maximized;
        }
        else
        {
            WindowStyle = WindowStyle.SingleBorderWindow;
            ResizeMode = ResizeMode.CanResize;
            WindowState = _wasMaximized ? WindowState.Maximized : WindowState.Normal;
            _fullscreen = false;
            ApplyTitleBar();
        }
    }

    // ---------- Actions ----------

    void Hint_Click(object sender, RoutedEventArgs e)
    {
        if (!_finished) Board.ShowHint();
    }

    void Restart()
    {
        if (_tutorial > 0) StartTutorial();
        else LoadLevel(restore: false);
    }

    void Restart_Click(object sender, RoutedEventArgs e) => Restart();
    void Retry_Click(object sender, RoutedEventArgs e) => LoadLevel(restore: false);
    void Next_Click(object sender, RoutedEventArgs e) => LoadLevel(restore: false);
    void Undo_Click(object sender, RoutedEventArgs e) => Undo();
    void SkipTutorial_Click(object sender, RoutedEventArgs e) => FinishTutorial();

    void ReplayTutorial_Click(object sender, RoutedEventArgs e)
    {
        if (_tutorial == 0) SaveProgress(); // la partie en cours sera reprise après le tutoriel
        StartTutorial();
    }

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
        ResumeClock();
    }

    void CloseOptions_Click(object sender, RoutedEventArgs e) => CloseOptions();

    void Scrim_Click(object sender, MouseButtonEventArgs e)
    {
        if (e.OriginalSource != Scrim) return;
        if (OptionsCard.Visibility == Visibility.Visible) CloseOptions();
        else if (LevelsCard.Visibility == Visibility.Visible) CloseLevels();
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

    // ---------- Sélection d'un niveau ----------

    void Levels_Click(object sender, RoutedEventArgs e) => OpenLevels();

    void OpenLevels()
    {
        if (Scrim.Visibility == Visibility.Visible) return;
        _levelsDiff = _s.Difficulty;
        _levelsPage = _tutorial > 0 ? 0 : (_levelNumber - 1) / PageSize;
        BuildLevels();
        ShowCard(LevelsCard);
    }

    void CloseLevels()
    {
        HideCards();
        ResumeClock();
    }

    void CloseLevels_Click(object sender, RoutedEventArgs e) => CloseLevels();

    string LevelsSummary()
    {
        string prefix = _levelsDiff + "-";
        var records = _s.Records.Where(r => r.Key.StartsWith(prefix)).Select(r => r.Value).ToList();
        int stars = records.Sum(r => r.Stars);
        return (records.Count == 1 ? "1 niveau terminé" : $"{records.Count} niveaux terminés")
             + "  ·  " + (stars == 1 ? "1 étoile" : $"{stars} étoiles");
    }

    string DescribeLevel(int number)
    {
        if (number > _s.Unlocked[_levelsDiff]) return $"Niveau {number}  ·  verrouillé";
        var record = _s.Record(_levelsDiff, number);
        if (record == null) return $"Niveau {number}  ·  pas encore terminé";
        string stars = record.Stars == 1 ? "1 étoile" : $"{record.Stars} étoiles";
        return $"Niveau {number}  ·  {stars}  ·  meilleur temps {FormatTime(record.Time)}";
    }

    void BuildLevels()
    {
        _loadingOptions = true;
        new[] { LDiff0, LDiff1, LDiff2, LDiff3, LDiff4 }[_levelsDiff].IsChecked = true;
        _loadingOptions = false;

        int unlocked = _s.Unlocked[_levelsDiff];
        int first = _levelsPage * PageSize + 1;
        int current = _tutorial == 0 && _levelsDiff == _s.Difficulty ? _levelNumber : 0;
        var gold = (Brush)FindResource("StarBrush");
        var accent = (Brush)FindResource("AccentBrush");
        var dim = new SolidColorBrush(((SolidColorBrush)FindResource("SubTextBrush")).Color) { Opacity = 0.35 };
        var icons = (FontFamily)FindResource("IconFont");

        LevelsGrid.Children.Clear();
        for (int n = first; n < first + PageSize; n++)
        {
            int number = n;
            int stars = _s.Record(_levelsDiff, n)?.Stars ?? 0;
            var content = new StackPanel();
            content.Children.Add(new TextBlock
            {
                Text = n.ToString(), FontSize = 15, FontWeight = FontWeights.SemiBold,
                HorizontalAlignment = HorizontalAlignment.Center,
            });
            var row = new StackPanel { Orientation = Orientation.Horizontal, HorizontalAlignment = HorizontalAlignment.Center, Margin = new Thickness(0, 3, 0, 0) };
            for (int i = 1; i <= 3; i++)
                row.Children.Add(new TextBlock
                {
                    Text = "", FontFamily = icons, FontSize = 10, Margin = new Thickness(0.5, 0, 0.5, 0),
                    Foreground = stars >= i ? gold : dim,
                });
            content.Children.Add(row);

            var tile = new Button
            {
                Style = (Style)FindResource("Tile"),
                Content = content,
                IsEnabled = n <= unlocked,
                BorderBrush = n == current ? accent : Brushes.Transparent,
            };
            tile.Click += (_, _) => PickLevel(number);
            tile.MouseEnter += (_, _) => LevelsInfo.Text = DescribeLevel(number);
            tile.MouseLeave += (_, _) => LevelsInfo.Text = LevelsSummary();
            LevelsGrid.Children.Add(tile);
        }
        LevelsPageText.Text = $"{first} – {first + PageSize - 1}";
        PrevPage.IsEnabled = _levelsPage > 0;
        NextPage.IsEnabled = first + PageSize <= unlocked;
        LevelsInfo.Text = LevelsSummary();
    }

    void PickLevel(int number)
    {
        if (number > _s.Unlocked[_levelsDiff]) return;
        _s.Difficulty = _levelsDiff;
        _s.Levels[_levelsDiff] = number;
        LoadLevel(restore: false);
    }

    void LevelsDiff_Changed(object sender, RoutedEventArgs e)
    {
        if (_loadingOptions) return;
        int diff = Array.IndexOf(new[] { LDiff0, LDiff1, LDiff2, LDiff3, LDiff4 }, (RadioButton)sender);
        if (diff < 0 || diff == _levelsDiff) return;
        _levelsDiff = diff;
        _levelsPage = (_s.Levels[diff] - 1) / PageSize;
        BuildLevels();
    }

    void PrevPage_Click(object sender, RoutedEventArgs e)
    {
        if (_levelsPage == 0) return;
        _levelsPage--;
        BuildLevels();
    }

    void NextPage_Click(object sender, RoutedEventArgs e)
    {
        if ((_levelsPage + 1) * PageSize + 1 > _s.Unlocked[_levelsDiff]) return;
        _levelsPage++;
        BuildLevels();
    }

    // ---------- Clavier ----------

    void OnKey(object sender, KeyEventArgs e)
    {
        bool options = OptionsCard.Visibility == Visibility.Visible;
        bool levels = LevelsCard.Visibility == Visibility.Visible;
        bool win = WinCard.Visibility == Visibility.Visible;
        bool fail = FailCard.Visibility == Visibility.Visible;
        bool panel = options || levels;
        bool ctrl = (Keyboard.Modifiers & ModifierKeys.Control) != 0;
        switch (e.Key)
        {
            case Key.F11: SetFullscreen(!_fullscreen); break;
            case Key.Escape when options: CloseOptions(); break;
            case Key.Escape when levels: CloseLevels(); break;
            case Key.Escape when _fullscreen && !win && !fail: SetFullscreen(false); break;
            case Key.Z when ctrl && !panel: Undo(); break;
            case Key.Enter or Key.Space when win || fail: LoadLevel(restore: false); break;
            case Key.H when !panel && !_finished: Board.ShowHint(); break;
            case Key.R when !panel && !win: Restart(); break;
            case Key.O when !panel && !_finished: OpenOptions(); break;
            case Key.N when !panel && !win && !fail: OpenLevels(); break;
            case Key.D0 or Key.NumPad0 or Key.Home when !panel: Board.ResetView(); break;
            default: return;
        }
        e.Handled = true;
    }
}
