using System.Diagnostics;
using System.Windows;
using System.Windows.Input;
using System.Windows.Media;
using MazeArrow.Game;

namespace MazeArrow;

/// <summary>Plateau de jeu : dessin des flèches, animations, zoom, déplacement et clics.</summary>
public sealed class BoardView : FrameworkElement
{
    sealed class Vis
    {
        public DrawingVisual V = new();
        public double Offset;
        public double Opacity = 1;
        public bool Animating;
        public double FlashUntil;
    }

    sealed class Anim
    {
        public Arrow A = null!;
        public bool Exit;
        public double Start, Dur, Dist;
    }

    const double Pad = 30;
    const double LineWidth = 0.24;   // en fraction de case
    const double CornerRadius = 0.34;

    readonly VisualCollection _children;
    readonly DrawingVisual _bg = new(), _overlay = new();
    readonly List<Anim> _anims = [];
    readonly Stopwatch _clock = Stopwatch.StartNew();
    Vis[] _vis = [];
    Level? _level;
    double _zoom = 1, _scale = 1;
    Vector _pan;
    Point _origin;
    Arrow? _hover, _hint, _guide, _coach;
    double _topInset;
    double _hintUntil;
    bool _ticking, _down, _dragging;
    Point _downPos;
    Vector _panAtDown;

    // Recentrage animé sur la flèche de l'indice
    const double PanDuration = 0.35;
    bool _panning;
    Vector _panFrom, _panTo;
    double _panStart;

    public bool InputEnabled { get; set; } = true;
    public bool Colored { get; set; } = true;

    public event Action<Arrow>? ArrowRemoved;
    public event Action<Arrow, Arrow>? ArrowBlocked;

    /// <summary>Le joueur a demandé la trajectoire d'une flèche (clic droit).</summary>
    public event Action<Arrow>? GuideShown;

    public BoardView()
    {
        _children = new VisualCollection(this);
        ClipToBounds = true;
        Focusable = false;
    }

    protected override int VisualChildrenCount => _children.Count;
    protected override Visual GetVisualChild(int index) => _children[index];

    double Now => _clock.Elapsed.TotalSeconds;

    public void SetLevel(Level level)
    {
        _level = level;
        _anims.Clear();
        _hover = _hint = _guide = _coach = null;
        _zoom = 1;
        _pan = default;
        _panning = false;
        _children.Clear();
        _children.Add(_bg);
        _vis = new Vis[level.Arrows.Count];
        for (int i = 0; i < _vis.Length; i++)
        {
            _vis[i] = new Vis();
            _children.Add(_vis[i].V);
        }
        _children.Add(_overlay);
        Relayout();
    }

    public void ResetView()
    {
        _zoom = 1;
        _pan = default;
        _panning = false;
        Relayout();
    }

    public void Refresh() => RedrawAll();

    /// <summary>Espace réservé en haut du plateau (bandeau du tutoriel).</summary>
    public void SetTopInset(double inset)
    {
        if (_topInset == inset) return;
        _topInset = inset;
        Relayout();
    }

    /// <summary>Flèche désignée par le tutoriel : elle pulse tant qu'elle est désignée.</summary>
    public void SetCoach(Arrow? arrow)
    {
        var old = _coach;
        _coach = arrow;
        if (_level == null) return;
        if (old != null) DrawArrow(old);
        if (arrow != null) StartTicking();
    }

    /// <summary>
    /// Met en évidence la flèche la plus utile à sortir (celle qui en libère le plus) et ramène la vue
    /// sur elle si elle n'est pas entièrement visible. Renvoie false si aucune flèche ne peut sortir.
    /// </summary>
    public bool ShowHint()
    {
        if (_level == null) return false;
        var best = _level.BestHint(out _, out _);
        if (best == null) return false;
        var old = _hint;
        _hint = best;
        _hintUntil = Now + 2.4;
        if (old != null && old != best) DrawArrow(old);
        BringIntoView(best);
        StartTicking();
        return true;
    }

    /// <summary>Déplace la vue, en douceur, pour que la flèche soit entièrement visible.</summary>
    const double ViewMargin = 24; // un peu moins que Pad : un plateau non déplacé est toujours « visible »

    /// <summary>La flèche tient-elle entièrement dans la vue ? p0 et p1 = coins de son rectangle à l'écran.</summary>
    bool IsInView(Arrow a, out Point p0, out Point p1)
    {
        int x0 = a.Cells.Min(c => c.X), x1 = a.Cells.Max(c => c.X) + 1;
        int y0 = a.Cells.Min(c => c.Y), y1 = a.Cells.Max(c => c.Y) + 1;
        p0 = ToScreen(x0, y0);
        p1 = ToScreen(x1, y1);
        return p0.X >= ViewMargin && p1.X <= ActualWidth - ViewMargin
            && p0.Y >= _topInset + ViewMargin && p1.Y <= ActualHeight - ViewMargin;
    }

    /// <summary>Pour le parcours automatique : la flèche de l'indice est-elle entièrement visible ?</summary>
    public bool HintInView => _hint != null && IsInView(_hint, out _, out _);

    /// <summary>Pour le parcours automatique : impose un zoom et un décalage de la vue.</summary>
    public void SetView(double zoom, double panX, double panY)
    {
        _zoom = Math.Clamp(zoom, 1, 6);
        _pan = new Vector(panX, panY);
        _panning = false;
        Relayout();
    }

    void BringIntoView(Arrow a)
    {
        const double margin = ViewMargin;
        if (IsInView(a, out Point p0, out Point p1)) return;

        Vector target = default; // sans zoom, le plateau entier tient dans la vue : on le remet en place
        if (_zoom > 1)
        {
            // Une flèche plus grande que la vue est centrée sur sa tête plutôt que sur son milieu.
            bool fits = p1.X - p0.X <= ActualWidth - 2 * margin && p1.Y - p0.Y <= ActualHeight - _topInset - 2 * margin;
            Point focus = fits
                ? new Point((p0.X + p1.X) / 2, (p0.Y + p1.Y) / 2)
                : ToScreen(a.Head.X + 0.5, a.Head.Y + 0.5);
            var center = new Point(ActualWidth / 2, _topInset + (ActualHeight - _topInset) / 2);
            target = _pan + (center - focus);
        }
        _panFrom = _pan;
        _panTo = target;
        _panStart = Now;
        _panning = true;
    }

    // ---------- Mise en page ----------

    protected override void OnRenderSizeChanged(SizeChangedInfo sizeInfo)
    {
        base.OnRenderSizeChanged(sizeInfo);
        Relayout();
    }

    protected override void OnRender(DrawingContext dc) =>
        dc.DrawRectangle(Brushes.Transparent, null, new Rect(RenderSize)); // pour recevoir la souris partout

    void ComputeLayout()
    {
        if (_level == null) return;
        double aw = Math.Max(50, ActualWidth - 2 * Pad), ah = Math.Max(50, ActualHeight - 2 * Pad - _topInset);
        _scale = Math.Min(aw / _level.Width, ah / _level.Height) * _zoom;
        _origin = new Point(
            ActualWidth / 2 - _level.Width * _scale / 2 + _pan.X,
            _topInset + (ActualHeight - _topInset) / 2 - _level.Height * _scale / 2 + _pan.Y);
    }

    void Relayout()
    {
        ComputeLayout();
        RedrawAll();
    }

    Point ToScreen(double cx, double cy) => new(_origin.X + cx * _scale, _origin.Y + cy * _scale);

    Arrow? ArrowAtScreen(Point p)
    {
        if (_level == null) return null;
        int x = (int)Math.Floor((p.X - _origin.X) / _scale), y = (int)Math.Floor((p.Y - _origin.Y) / _scale);
        return _level.ArrowAt(x, y);
    }

    // ---------- Dessin ----------

    void RedrawAll()
    {
        if (_level == null) return;
        using (var dc = _bg.RenderOpen())
        {
            double r = Math.Max(1, _scale * 0.045);
            for (int y = 0; y < _level.Height; y++)
                for (int x = 0; x < _level.Width; x++)
                    if (_level.Mask[x, y])
                        dc.DrawEllipse(Theme.Dot, null, ToScreen(x + 0.5, y + 0.5), r, r);
        }
        foreach (var a in _level.Arrows) DrawArrow(a);
        DrawOverlay();
    }

    /// <summary>Point du trajet de la flèche à l'abscisse curviligne s (en cases), prolongé au-delà de la tête.</summary>
    static Point At(Arrow a, double s)
    {
        int n = a.Cells.Length;
        if (s >= n - 1)
        {
            double extra = s - (n - 1);
            return new Point(a.Head.X + 0.5 + a.Dx * extra, a.Head.Y + 0.5 + a.Dy * extra);
        }
        int i = (int)Math.Floor(s);
        double f = s - i;
        var p = a.Cells[i];
        var q = a.Cells[i + 1];
        return new Point(p.X + 0.5 + (q.X - p.X) * f, p.Y + 0.5 + (q.Y - p.Y) * f);
    }

    void DrawArrow(Arrow a)
    {
        var vs = _vis[a.Id];
        using var dc = vs.V.RenderOpen();
        if (a.Removed && !vs.Animating) return;

        int n = a.Cells.Length;
        double s0 = vs.Offset, s1 = vs.Offset + n - 1;
        var pts = new List<Point>(n + 1) { At(a, s0) };
        for (int k = (int)Math.Floor(s0) + 1; k < s1 && k <= n - 1; k++) pts.Add(At(a, k));
        pts.Add(At(a, s1));
        for (int i = 0; i < pts.Count; i++) pts[i] = ToScreen(pts[i].X, pts[i].Y);

        var geo = new StreamGeometry();
        using (var g = geo.Open())
        {
            g.BeginFigure(pts[0], false, false);
            double radius = CornerRadius * _scale;
            for (int i = 1; i < pts.Count - 1; i++)
            {
                Vector din = pts[i] - pts[i - 1], dout = pts[i + 1] - pts[i];
                double li = din.Length, lo = dout.Length;
                if (li < 0.01 || lo < 0.01 || Math.Abs(din.X * dout.Y - din.Y * dout.X) < 0.001 * li * lo)
                {
                    g.LineTo(pts[i], true, true);
                    continue;
                }
                double r = Math.Min(radius, Math.Min(li / 2, lo / 2));
                g.LineTo(pts[i] - din / li * r, true, true);
                g.QuadraticBezierTo(pts[i], pts[i] + dout / lo * r, true, true);
            }
            g.LineTo(pts[^1], true, true);
        }
        geo.Freeze();

        double now = Now;
        bool flash = vs.FlashUntil > now;
        bool hint = a == _hint;
        bool hover = a == _hover && !a.Removed;
        bool coach = a == _coach && !a.Removed;
        Brush brush = flash ? Theme.Error
            : hint ? Theme.Hint
            : Theme.Palette[Colored ? a.ColorIndex % Theme.Palette.Length : 0];

        double width = _scale * LineWidth * (hover ? 1.3 : 1);
        var dir = new Vector(a.Dx, a.Dy);
        var perp = new Vector(-a.Dy, a.Dx);
        Point end = pts[^1];
        var head = new StreamGeometry();
        using (var g = head.Open())
        {
            double k = hover ? 1.12 : 1;
            g.BeginFigure(end + dir * (0.42 * _scale * k), true, true);
            g.LineTo(end - dir * (0.10 * _scale) + perp * (0.30 * _scale * k), true, true);
            g.LineTo(end - dir * (0.10 * _scale) - perp * (0.30 * _scale * k), true, true);
        }
        head.Freeze();

        if (vs.Opacity < 1) dc.PushOpacity(Math.Max(0, vs.Opacity));
        if (hover || hint || coach)
        {
            bool pulsing = hint || coach;
            double pulse = pulsing ? 0.5 + 0.5 * Math.Sin(now * 9) : 1;
            var glow = new Pen(hint ? Theme.Hint : coach ? Theme.Accent : brush, width * (2.2 + (pulsing ? pulse : 0)))
            {
                StartLineCap = PenLineCap.Round, EndLineCap = PenLineCap.Round, LineJoin = PenLineJoin.Round,
            };
            dc.PushOpacity(coach && !hint ? 0.45 : 0.28);
            dc.DrawGeometry(null, glow, geo);
            dc.Pop();
        }
        var pen = new Pen(brush, width)
        {
            StartLineCap = PenLineCap.Round, EndLineCap = PenLineCap.Round, LineJoin = PenLineJoin.Round,
        };
        dc.DrawGeometry(null, pen, geo);
        dc.DrawGeometry(brush, new Pen(brush, width * 0.45) { LineJoin = PenLineJoin.Round }, head);
        if (vs.Opacity < 1) dc.Pop();
    }

    void DrawOverlay()
    {
        using var dc = _overlay.RenderOpen();
        if (_level == null || _guide == null || _guide.Removed) return;
        var a = _guide;
        var blocker = _level.FirstBlocker(a, out int free);
        var brush = blocker == null ? Theme.Hint : Theme.Error;
        var pen = new Pen(brush, Math.Max(1.5, _scale * 0.09))
        {
            DashStyle = new DashStyle([2, 2.5], 0), DashCap = PenLineCap.Round,
        };
        double hx = a.Head.X + 0.5, hy = a.Head.Y + 0.5;
        double len = free + 0.5;
        dc.DrawLine(pen, ToScreen(hx + a.Dx * 0.5, hy + a.Dy * 0.5), ToScreen(hx + a.Dx * len, hy + a.Dy * len));
        if (blocker != null)
        {
            double r = _scale * 0.32;
            dc.DrawEllipse(null, new Pen(brush, Math.Max(1.5, _scale * 0.09)),
                ToScreen(hx + a.Dx * (free + 1), hy + a.Dy * (free + 1)), r, r);
        }
    }

    // ---------- Animations ----------

    void StartTicking()
    {
        if (_ticking) return;
        _ticking = true;
        CompositionTarget.Rendering += Tick;
    }

    void StopTicking()
    {
        if (!_ticking) return;
        _ticking = false;
        CompositionTarget.Rendering -= Tick;
    }

    void Tick(object? sender, EventArgs e)
    {
        if (_level == null) { StopTicking(); return; }
        double now = Now;
        if (_panning)
        {
            double t = (now - _panStart) / PanDuration;
            if (t >= 1)
            {
                _pan = _panTo;
                _panning = false;
            }
            else
            {
                _pan = _panFrom + (_panTo - _panFrom) * (1 - Math.Pow(1 - t, 3));
            }
            Relayout();
        }
        for (int i = _anims.Count - 1; i >= 0; i--)
        {
            var an = _anims[i];
            var vs = _vis[an.A.Id];
            double t = (now - an.Start) / an.Dur;
            if (t >= 1)
            {
                _anims.RemoveAt(i);
                vs.Animating = false;
                vs.Offset = 0;
                vs.Opacity = 1;
            }
            else if (an.Exit)
            {
                vs.Offset = an.Dist * (0.3 * t + 0.7 * t * t);
                vs.Opacity = t < 0.6 ? 1 : 1 - (t - 0.6) / 0.4;
            }
            else
            {
                vs.Offset = an.Dist * Math.Sin(Math.PI * t);
            }
            DrawArrow(an.A);
        }

        bool flashing = false;
        foreach (var a in _level.Arrows)
        {
            var vs = _vis[a.Id];
            if (vs.FlashUntil <= 0) continue;
            if (now >= vs.FlashUntil)
            {
                vs.FlashUntil = 0;
                DrawArrow(a);
            }
            else flashing = true;
        }

        if (_hint != null)
        {
            var h = _hint;
            if (now >= _hintUntil || h.Removed) _hint = null;
            DrawArrow(h);
        }

        if (_coach != null)
        {
            var c = _coach;
            if (c.Removed) _coach = null;
            DrawArrow(c);
        }

        if (_anims.Count == 0 && !flashing && _hint == null && _coach == null && !_panning) StopTicking();
    }

    /// <summary>Même effet qu'un clic de souris sur la flèche.</summary>
    public void ClickArrow(Arrow a) => Click(a);

    void Click(Arrow a)
    {
        if (_level == null || a.Removed) return;
        _anims.RemoveAll(x => x.A == a);
        var vs = _vis[a.Id];
        vs.Offset = 0;
        var blocker = _level.FirstBlocker(a, out int free);
        if (blocker == null)
        {
            _level.Remove(a);
            if (_hover == a) _hover = null;
            if (_guide == a) { _guide = null; DrawOverlay(); }
            double dist = free + a.Cells.Length + 1.5;
            vs.Animating = true;
            _anims.Add(new Anim { A = a, Exit = true, Start = Now, Dist = dist, Dur = Math.Min(0.95, 0.22 + 0.03 * dist) });
            StartTicking();
            ArrowRemoved?.Invoke(a);
        }
        else
        {
            vs.Animating = true;
            _anims.Add(new Anim { A = a, Exit = false, Start = Now, Dist = free + 0.4, Dur = 0.28 + 0.02 * free });
            _vis[blocker.Id].FlashUntil = Now + 0.55;
            DrawArrow(blocker);
            StartTicking();
            ArrowBlocked?.Invoke(a, blocker);
        }
    }

    // ---------- Souris ----------

    void SetHover(Arrow? a)
    {
        if (a == _hover) return;
        var old = _hover;
        _hover = a;
        if (old != null) DrawArrow(old);
        if (a != null) DrawArrow(a);
        Cursor = a != null ? Cursors.Hand : Cursors.Arrow;
    }

    protected override void OnMouseMove(MouseEventArgs e)
    {
        var p = e.GetPosition(this);
        if (_down)
        {
            if (!_dragging && (p - _downPos).Length > 6) _dragging = true;
            if (_dragging)
            {
                _pan = _panAtDown + (p - _downPos);
                Relayout();
                return;
            }
        }
        SetHover(InputEnabled ? ArrowAtScreen(p) : null);
    }

    protected override void OnMouseLeave(MouseEventArgs e) => SetHover(null);

    protected override void OnMouseLeftButtonDown(MouseButtonEventArgs e)
    {
        _down = true;
        _dragging = false;
        _panning = false; // le joueur reprend la main sur la vue
        _downPos = e.GetPosition(this);
        _panAtDown = _pan;
        CaptureMouse();
    }

    protected override void OnMouseLeftButtonUp(MouseButtonEventArgs e)
    {
        if (!_down) return;
        _down = false;
        ReleaseMouseCapture();
        if (_dragging) { _dragging = false; return; }
        if (!InputEnabled) return;
        var a = ArrowAtScreen(e.GetPosition(this));
        if (a != null) Click(a);
    }

    protected override void OnMouseRightButtonDown(MouseButtonEventArgs e)
    {
        if (!InputEnabled) return;
        _guide = ArrowAtScreen(e.GetPosition(this));
        DrawOverlay();
        if (_guide != null) GuideShown?.Invoke(_guide);
    }

    protected override void OnMouseRightButtonUp(MouseButtonEventArgs e)
    {
        _guide = null;
        DrawOverlay();
    }

    protected override void OnMouseWheel(MouseWheelEventArgs e)
    {
        if (_level == null) return;
        _panning = false;
        var p = e.GetPosition(this);
        double wx = (p.X - _origin.X) / _scale, wy = (p.Y - _origin.Y) / _scale;
        _zoom = Math.Clamp(_zoom * (e.Delta > 0 ? 1.18 : 1 / 1.18), 1, 6);
        if (_zoom <= 1.001)
        {
            _zoom = 1;
            _pan = default;
        }
        else
        {
            ComputeLayout();
            _pan += p - ToScreen(wx, wy);
        }
        Relayout();
    }
}
