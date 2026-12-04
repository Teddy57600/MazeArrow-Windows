namespace MazeArrow.Game;

/// <summary>
/// Génère un niveau toujours résoluble : une flèche n'est acceptée que si le graphe
/// « A doit attendre B » reste sans cycle.
/// </summary>
public static class Generator
{
    static readonly (int dx, int dy)[] Dirs = [(1, 0), (-1, 0), (0, 1), (0, -1)];

    sealed class Ctx
    {
        public int W, H;
        public bool[,] Mask = null!;
        public int[,] Owner = null!;
        public List<int>?[,] Rays = null!;
        public List<Arrow> Arrows = [];
        public List<HashSet<int>> Deps = [];
        public Random Rnd = null!;
        public double Tangle;

        public bool In(int x, int y) => x >= 0 && y >= 0 && x < W && y < H;
    }

    sealed class Candidate
    {
        public Cell[] Cells = [];
        public int Dx, Dy;
        public HashSet<int> Blockers = [];
        public HashSet<int> Dependents = [];
    }

    public static Level Generate(int seed, int w, int h, Func<double, double, bool>? shape,
        int minLen, int maxLen, double tangle)
    {
        var c = new Ctx
        {
            W = w, H = h, Rnd = new Random(seed), Tangle = tangle,
            Mask = new bool[w, h], Owner = new int[w, h], Rays = new List<int>?[w, h],
        };
        var cells = new List<Cell>();
        for (int y = 0; y < h; y++)
            for (int x = 0; x < w; x++)
            {
                c.Owner[x, y] = -1;
                bool inside = shape == null || shape((x + 0.5) / w * 2 - 1, (y + 0.5) / h * 2 - 1);
                c.Mask[x, y] = inside;
                if (inside) cells.Add(new Cell(x, y));
            }

        for (int pass = 0; pass < 6; pass++)
        {
            Shuffle(cells, c.Rnd);
            bool placed = false;
            foreach (var start in cells)
            {
                if (c.Owner[start.X, start.Y] != -1) continue;
                var path = Walk(c, start, c.Rnd.Next(minLen, maxLen + 1));
                if (path.Count >= 2 && TryPlace(c, path)) placed = true;
            }
            if (!placed) break;
        }

        // Cases orphelines : on tente de les rattacher à la queue d'une flèche voisine.
        bool changed = true;
        while (changed)
        {
            changed = false;
            foreach (var cell in cells)
            {
                if (c.Owner[cell.X, cell.Y] != -1) continue;
                foreach (var (dx, dy) in Dirs)
                {
                    int nx = cell.X + dx, ny = cell.Y + dy;
                    if (!c.In(nx, ny) || c.Owner[nx, ny] < 0) continue;
                    var a = c.Arrows[c.Owner[nx, ny]];
                    if (a.Cells[0] != new Cell(nx, ny)) continue;
                    if (TryExtendTail(c, a, cell)) { changed = true; break; }
                }
            }
        }

        return new Level { Width = w, Height = h, Mask = c.Mask, Owner = c.Owner, Arrows = c.Arrows };
    }

    static List<Cell> Walk(Ctx c, Cell start, int target)
    {
        var path = new List<Cell> { start };
        var inPath = new HashSet<Cell> { start };
        (int dx, int dy) last = (0, 0);
        var options = new List<(int dx, int dy)>(4);
        while (path.Count < target)
        {
            var cur = path[^1];
            options.Clear();
            foreach (var d in Dirs)
            {
                int nx = cur.X + d.dx, ny = cur.Y + d.dy;
                if (c.In(nx, ny) && c.Mask[nx, ny] && c.Owner[nx, ny] == -1 && !inPath.Contains(new Cell(nx, ny)))
                    options.Add(d);
            }
            if (options.Count == 0) break;
            var pick = options.Contains(last) && c.Rnd.NextDouble() < 0.45
                ? last
                : options[c.Rnd.Next(options.Count)];
            var next = new Cell(cur.X + pick.dx, cur.Y + pick.dy);
            path.Add(next);
            inPath.Add(next);
            last = pick;
        }
        return path;
    }

    static bool TryPlace(Ctx c, List<Cell> path)
    {
        for (int len = path.Count; len >= 2; len--)
        {
            var forward = path.GetRange(0, len).ToArray();
            var backward = forward.Reverse().ToArray();
            bool flip = c.Rnd.Next(2) == 0;
            var first = Evaluate(c, flip ? backward : forward);
            var second = Evaluate(c, flip ? forward : backward);
            Candidate? chosen = first ?? second;
            if (first != null && second != null && c.Rnd.NextDouble() < c.Tangle)
            {
                int s1 = first.Blockers.Count + first.Dependents.Count;
                int s2 = second.Blockers.Count + second.Dependents.Count;
                chosen = s2 > s1 ? second : first;
            }
            if (chosen == null) continue;
            Commit(c, chosen);
            return true;
        }
        return false;
    }

    static Candidate? Evaluate(Ctx c, Cell[] cells)
    {
        var head = cells[^1];
        var prev = cells[^2];
        int dx = head.X - prev.X, dy = head.Y - prev.Y;
        var own = new HashSet<Cell>(cells);
        var cand = new Candidate { Cells = cells, Dx = dx, Dy = dy };

        for (int x = head.X + dx, y = head.Y + dy; c.In(x, y); x += dx, y += dy)
        {
            if (own.Contains(new Cell(x, y))) return null; // se bloquerait elle-même
            int id = c.Owner[x, y];
            if (id >= 0) cand.Blockers.Add(id);
        }
        foreach (var cell in cells)
        {
            var list = c.Rays[cell.X, cell.Y];
            if (list != null) foreach (int id in list) cand.Dependents.Add(id);
        }
        if (cand.Dependents.Count > 0 && Reaches(c, cand.Blockers, cand.Dependents)) return null;
        return cand;
    }

    /// <summary>Vrai si, en suivant les dépendances depuis <paramref name="from"/>, on atteint une cible.</summary>
    static bool Reaches(Ctx c, IEnumerable<int> from, HashSet<int> targets)
    {
        var seen = new HashSet<int>();
        var stack = new Stack<int>(from);
        while (stack.Count > 0)
        {
            int n = stack.Pop();
            if (!seen.Add(n)) continue;
            if (targets.Contains(n)) return true;
            foreach (int d in c.Deps[n]) stack.Push(d);
        }
        return false;
    }

    static void Commit(Ctx c, Candidate cand)
    {
        int id = c.Arrows.Count;
        var a = new Arrow { Id = id, Cells = cand.Cells, Dx = cand.Dx, Dy = cand.Dy, ColorIndex = c.Rnd.Next(1000) };
        c.Arrows.Add(a);
        foreach (var cell in a.Cells) c.Owner[cell.X, cell.Y] = id;
        for (int x = a.Head.X + a.Dx, y = a.Head.Y + a.Dy; c.In(x, y); x += a.Dx, y += a.Dy)
            (c.Rays[x, y] ??= []).Add(id);
        c.Deps.Add(cand.Blockers);
        foreach (int d in cand.Dependents) c.Deps[d].Add(id);
    }

    static bool TryExtendTail(Ctx c, Arrow a, Cell cell)
    {
        // La nouvelle case ne doit pas se trouver sur la trajectoire de sa propre flèche.
        int rx = cell.X - a.Head.X, ry = cell.Y - a.Head.Y;
        if ((a.Dx != 0 && ry == 0 && Math.Sign(rx) == a.Dx) || (a.Dy != 0 && rx == 0 && Math.Sign(ry) == a.Dy))
            return false;

        var dependents = new HashSet<int>(c.Rays[cell.X, cell.Y] ?? []);
        if (dependents.Count > 0 && Reaches(c, [a.Id], dependents)) return false;

        a.Cells = [cell, .. a.Cells];
        c.Owner[cell.X, cell.Y] = a.Id;
        foreach (int d in dependents) c.Deps[d].Add(a.Id);
        return true;
    }

    static void Shuffle<T>(List<T> list, Random rnd)
    {
        for (int i = list.Count - 1; i > 0; i--)
        {
            int j = rnd.Next(i + 1);
            (list[i], list[j]) = (list[j], list[i]);
        }
    }
}
