using System.IO;
using System.Media;

namespace MazeArrow;

/// <summary>Petits sons synthétisés au démarrage (aucun fichier audio embarqué).</summary>
public static class Sounds
{
    const int Rate = 44100;
    static readonly int[] Scale = [0, 2, 4, 7, 9, 12, 14, 16];
    static SoundPlayer[] _pops = [];
    static SoundPlayer? _error, _win;

    public static bool Enabled { get; set; } = true;

    public static void Init()
    {
        try
        {
            _pops = Scale.Select(st => Make(0.13, t =>
            {
                double f0 = 392 * Math.Pow(2, st / 12.0);
                double phase = 2 * Math.PI * (f0 * t + f0 * 0.5 * t * t / 0.13 * 0.5);
                return Math.Sin(phase) * Math.Exp(-t * 26) * Math.Min(1, t / 0.004) * 0.45;
            })).ToArray();

            _error = Make(0.18, t =>
            {
                double phase = 2 * Math.PI * (150 * t - 180 * t * t);
                return (Math.Sin(phase) + 0.3 * Math.Sin(phase * 2)) * Math.Exp(-t * 16) * Math.Min(1, t / 0.004) * 0.45;
            });

            double[] notes = [523.25, 659.25, 783.99, 1046.5];
            _win = Make(0.9, t =>
            {
                double s = 0;
                for (int i = 0; i < notes.Length; i++)
                {
                    double lt = t - i * 0.11;
                    if (lt < 0) continue;
                    s += Math.Sin(2 * Math.PI * notes[i] * lt) * Math.Exp(-lt * 6) * Math.Min(1, lt / 0.004);
                }
                return s * 0.22;
            });
        }
        catch { /* pas de son disponible : le jeu reste jouable */ }
    }

    public static void Pop(int combo) => Play(_pops.Length == 0 ? null : _pops[Math.Clamp(combo, 0, _pops.Length - 1)]);
    public static void Error() => Play(_error);
    public static void Win() => Play(_win);

    static void Play(SoundPlayer? p)
    {
        if (!Enabled || p == null) return;
        try { p.Play(); } catch { }
    }

    static SoundPlayer Make(double seconds, Func<double, double> f)
    {
        int n = (int)(seconds * Rate);
        var ms = new MemoryStream();
        using (var w = new BinaryWriter(ms, System.Text.Encoding.ASCII, leaveOpen: true))
        {
            w.Write("RIFF"u8); w.Write(36 + n * 2); w.Write("WAVEfmt "u8);
            w.Write(16); w.Write((short)1); w.Write((short)1); w.Write(Rate); w.Write(Rate * 2);
            w.Write((short)2); w.Write((short)16);
            w.Write("data"u8); w.Write(n * 2);
            for (int i = 0; i < n; i++)
            {
                double fade = Math.Min(1, (n - i) / (Rate * 0.01));
                w.Write((short)(Math.Clamp(f(i / (double)Rate) * fade, -1, 1) * short.MaxValue));
            }
        }
        ms.Position = 0;
        var p = new SoundPlayer(ms);
        p.Load();
        return p;
    }
}
