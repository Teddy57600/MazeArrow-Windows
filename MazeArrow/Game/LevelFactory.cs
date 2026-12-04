namespace MazeArrow.Game;

/// <summary>Construit le niveau n° N d'une difficulté donnée, toujours identique pour un même numéro.</summary>
public static class LevelFactory
{
    /// <summary>À incrémenter si la génération change : les parties sauvegardées deviennent alors invalides.</summary>
    public const int GenVersion = 1;

    public static readonly string[] DifficultyNames = ["Progressive", "Facile", "Moyen", "Difficile", "Expert"];

    static readonly (string name, Func<double, double, bool> f)[] Shapes =
    [
        ("Cœur", Heart),
        ("Disque", (u, v) => u * u + v * v <= 1),
        ("Maison", House),
        ("Étoile", Star),
        ("Chat", Cat),
        ("Losange", (u, v) => Math.Abs(u) + Math.Abs(v) <= 1),
        ("Sapin", Tree),
        ("Poisson", Fish),
        ("Lune", (u, v) => u * u + v * v <= 1 && (u - 0.5) * (u - 0.5) + (v + 0.1) * (v + 0.1) > 0.62),
        ("Champignon", Mushroom),
        ("Anneau", (u, v) => { double r = u * u + v * v; return r <= 1 && r >= 0.2; }),
        ("Croix", (u, v) => Math.Abs(u) <= 0.42 || Math.Abs(v) <= 0.42),
        ("Hexagone", (u, v) => Math.Abs(v) <= 0.88 && Math.Abs(v) <= 1.76 * (1 - Math.Abs(u))),
    ];

    public static Level Create(int difficulty, int number)
    {
        int h, minLen, maxLen;
        double tangle;
        string label;
        switch (difficulty)
        {
            case 1: h = 8; minLen = 2; maxLen = 5; tangle = 0.2; label = "Facile"; break;
            case 2: h = 13; minLen = 3; maxLen = 8; tangle = 0.5; label = "Moyen"; break;
            case 3: h = 19; minLen = 3; maxLen = 12; tangle = 0.7; label = "Difficile"; break;
            case 4: h = 27; minLen = 4; maxLen = 16; tangle = 0.9; label = "Expert"; break;
            default:
                double t = Math.Min(1.0, (number - 1) / 80.0);
                h = 7 + (int)Math.Round(20 * t) + number % 2;
                minLen = 2 + (int)(2 * t);
                maxLen = 4 + (int)(12 * t);
                tangle = 0.2 + 0.7 * t;
                label = t < 0.2 ? "Facile" : t < 0.5 ? "Moyen" : t < 0.8 ? "Difficile" : "Expert";
                break;
        }

        int w = (int)Math.Round(h * 1.3);
        Func<double, double, bool>? shape = null;
        string shapeName = "Rectangle";
        if (number % 3 == 0)
        {
            var s = Shapes[(number / 3 - 1) % Shapes.Length];
            shape = s.f;
            shapeName = s.name;
            w = h = Math.Max(15, (int)Math.Round(h * 1.3) + 2); // une silhouette n'est lisible qu'avec assez de cases
        }

        int seed = unchecked(number * 7919 + difficulty * 104729 + 12345);
        var level = Generator.Generate(seed, w, h, shape, minLen, maxLen, tangle);
        level.ShapeName = shapeName;
        level.DifficultyName = label;
        return level;
    }

    /// <summary>Petit niveau fixe du tutoriel (6 × 4 cases, 8 flèches dont 4 libres), identique dans les deux versions.</summary>
    public static Level CreateTutorial()
    {
        var level = Generator.Generate(62, 6, 4, null, 2, 4, 0.5);
        level.ShapeName = "Tutoriel";
        level.DifficultyName = "Tutoriel";
        return level;
    }

    // --- Silhouettes : u, v dans [-1, 1], v vers le bas ---

    static bool Heart(double u, double v)
    {
        double x = u * 1.25, y = -v * 1.25 + 0.25;
        double a = x * x + y * y - 1;
        return a * a * a - x * x * y * y * y <= 0;
    }

    static bool House(double u, double v) =>
        Tri(u, v, 0, -1, 1, -0.1, -1, -0.1) || (Math.Abs(u) <= 0.74 && v >= -0.1);

    static bool Tree(double u, double v) =>
        Tri(u, v, 0, -1, 0.55, -0.3, -0.55, -0.3) ||
        Tri(u, v, 0, -0.65, 0.78, 0.2, -0.78, 0.2) ||
        Tri(u, v, 0, -0.2, 1, 0.7, -1, 0.7) ||
        (Math.Abs(u) <= 0.2 && v >= 0.7);

    static bool Cat(double u, double v) =>
        Ell(u, v, 0, 0.22, 0.95, 0.78) ||
        Tri(u, v, -0.95, -1, -0.2, -0.45, -0.92, 0.1) ||
        Tri(u, v, 0.95, -1, 0.2, -0.45, 0.92, 0.1);

    static bool Fish(double u, double v) =>
        Ell(u, v, -0.2, 0, 0.8, 0.6) || Tri(u, v, 0.4, 0, 1, -0.7, 1, 0.7);

    static bool Mushroom(double u, double v) =>
        (v <= 0.05 && Ell(u, v, 0, 0.05, 1, 1.05)) || (Math.Abs(u) <= 0.36 && v >= 0.05);

    static bool Star(double u, double v)
    {
        var px = new double[10];
        var py = new double[10];
        for (int i = 0; i < 10; i++)
        {
            double r = i % 2 == 0 ? 1.05 : 0.48;
            double ang = -Math.PI / 2 + i * Math.PI / 5;
            px[i] = r * Math.Cos(ang);
            py[i] = r * Math.Sin(ang) + 0.08;
        }
        bool inside = false;
        for (int i = 0, j = 9; i < 10; j = i++)
            if ((py[i] > v) != (py[j] > v) && u < (px[j] - px[i]) * (v - py[i]) / (py[j] - py[i]) + px[i])
                inside = !inside;
        return inside;
    }

    static bool Ell(double u, double v, double cx, double cy, double rx, double ry)
    {
        double a = (u - cx) / rx, b = (v - cy) / ry;
        return a * a + b * b <= 1;
    }

    static bool Tri(double u, double v, double x1, double y1, double x2, double y2, double x3, double y3)
    {
        double d1 = (u - x2) * (y1 - y2) - (x1 - x2) * (v - y2);
        double d2 = (u - x3) * (y2 - y3) - (x2 - x3) * (v - y3);
        double d3 = (u - x1) * (y3 - y1) - (x3 - x1) * (v - y1);
        bool neg = d1 < 0 || d2 < 0 || d3 < 0;
        bool pos = d1 > 0 || d2 > 0 || d3 > 0;
        return !(neg && pos);
    }
}
