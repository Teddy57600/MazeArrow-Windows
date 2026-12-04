using System.Diagnostics;
using System.Text;

namespace MazeArrow.Game;

/// <summary>Génère de nombreux niveaux et vérifie qu'ils se vident tous entièrement.</summary>
public static class SelfTest
{
    public static string Run()
    {
        var sb = new StringBuilder();
        int failures = 0;
        for (int diff = 0; diff <= 4; diff++)
        {
            double fill = 0, arrows = 0, free = 0, ms = 0;
            int count = 150, unsolved = 0;
            ulong print = 14695981039346656037UL; // FNV-1a 64 bits, comparée à celle de la version Rust
            void Mix(int v)
            {
                for (int b = 0; b < 4; b++)
                {
                    print ^= (byte)(v >> (8 * b));
                    print *= 1099511628211UL;
                }
            }
            for (int n = 1; n <= count; n++)
            {
                var sw = Stopwatch.StartNew();
                var level = LevelFactory.Create(diff, n);
                ms = Math.Max(ms, sw.Elapsed.TotalMilliseconds);
                int cells = 0, used = 0;
                for (int y = 0; y < level.Height; y++)
                    for (int x = 0; x < level.Width; x++)
                    {
                        if (level.Mask[x, y]) cells++;
                        if (level.Owner[x, y] >= 0) used++;
                    }
                fill += (double)used / cells;
                Mix(level.Width); Mix(level.Height); Mix(level.Arrows.Count);
                foreach (var a in level.Arrows)
                {
                    Mix(a.Dx); Mix(a.Dy); Mix(a.ColorIndex); Mix(a.Cells.Length);
                    foreach (var c in a.Cells) { Mix(c.X); Mix(c.Y); }
                }
                arrows += level.Arrows.Count;
                free += level.Arrows.Count(a => level.FirstBlocker(a, out _) == null) / (double)level.Arrows.Count;

                bool progress = true;
                while (progress)
                {
                    progress = false;
                    foreach (var a in level.Arrows)
                        if (!a.Removed && level.FirstBlocker(a, out _) == null)
                        {
                            level.Remove(a);
                            progress = true;
                        }
                }
                if (level.Remaining > 0) unsolved++;
            }
            failures += unsolved;
            sb.AppendLine($"{LevelFactory.DifficultyNames[diff],-12} niveaux={count} non résolus={unsolved} " +
                          $"remplissage={fill / count:P1} flèches/niveau={arrows / count:F0} " +
                          $"libres au départ={free / count:P0} génération max={ms:F0} ms");
            sb.AppendLine($"  empreinte {LevelFactory.DifficultyNames[diff]} = {print:X16}");
        }
        var tutorial = LevelFactory.CreateTutorial();
        ulong tp = 14695981039346656037UL;
        void TMix(int v)
        {
            for (int b = 0; b < 4; b++)
            {
                tp ^= (byte)(v >> (8 * b));
                tp *= 1099511628211UL;
            }
        }
        TMix(tutorial.Width); TMix(tutorial.Height); TMix(tutorial.Arrows.Count);
        foreach (var a in tutorial.Arrows)
        {
            TMix(a.Dx); TMix(a.Dy); TMix(a.ColorIndex); TMix(a.Cells.Length);
            foreach (var c in a.Cells) { TMix(c.X); TMix(c.Y); }
        }
        int tfree = tutorial.Arrows.Count(a => tutorial.FirstBlocker(a, out _) == null);
        sb.AppendLine($"  empreinte Tutoriel = {tp:X16} ({tutorial.Arrows.Count} flèches, {tfree} libres)");

        // Indices : chaque niveau est vidé en ne suivant que l'indice proposé.
        ulong hp = 14695981039346656037UL;
        void HMix(int v)
        {
            for (int b = 0; b < 4; b++)
            {
                hp ^= (byte)(v >> (8 * b));
                hp *= 1099511628211UL;
            }
        }
        int hintLevels = 0, hintFailures = 0;
        for (int diff = 0; diff <= 4; diff++)
            for (int n = 1; n <= 30; n++)
            {
                var level = LevelFactory.Create(diff, n);
                while (level.BestHint(out int frees, out int awaited) is { } a)
                {
                    HMix(a.Id); HMix(frees); HMix(awaited);
                    level.Remove(a);
                }
                hintLevels++;
                if (level.Remaining > 0) hintFailures++;
            }
        failures += hintFailures;
        sb.AppendLine($"  empreinte Indices = {hp:X16} ({hintLevels} niveaux, {hintFailures} non vidés)");
        sb.AppendLine(failures == 0 ? "OK : tous les niveaux sont résolubles." : $"ÉCHEC : {failures} niveaux non résolubles.");
        return sb.ToString();
    }
}
