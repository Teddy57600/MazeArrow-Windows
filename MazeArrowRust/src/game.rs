//! Moteur du jeu : niveaux, générateur et fabrique de niveaux.
//!
//! Un couple (difficulté, numéro) donne toujours exactement le même niveau : les parties
//! sauvegardées et les records en dépendent. `selftest` en écrit des empreintes, à comparer à
//! `scripts\reference`. Le générateur vient d'une première version en .NET, d'où `DotNetRandom`.

use std::collections::HashSet;
use std::fmt::Write as _;

/// À incrémenter si la génération change : les parties sauvegardées deviennent alors invalides.
pub const GEN_VERSION: i32 = 3;

pub const DIFFICULTY_NAMES: [&str; 5] = ["Progressive", "Facile", "Moyen", "Difficile", "Expert"];

/// Rythmes de la difficulté progressive : à quelle allure les niveaux grossissent avec leur numéro.
/// Le rythme lent est la progression d'origine (jusqu'à la version 1.4.0), gardée telle quelle.
pub const SPEED_NAMES: [&str; 3] = ["Lente", "Normale", "Rapide"];
pub const SPEED_SLOW: usize = 0;
pub const SPEED_NORMAL: usize = 1;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Cell {
    pub x: i32,
    pub y: i32,
}

/// Une flèche : un chemin de cases adjacentes, de la queue (indice 0) à la tête.
pub struct Arrow {
    pub id: usize,
    pub cells: Vec<Cell>,
    pub dx: i32,
    pub dy: i32,
    pub color_index: i32,
    pub removed: bool,
}

impl Arrow {
    pub fn head(&self) -> Cell {
        self.cells[self.cells.len() - 1]
    }
}

pub struct Level {
    pub width: i32,
    pub height: i32,
    pub mask: Vec<bool>,
    pub owner: Vec<i32>,
    pub arrows: Vec<Arrow>,
    pub shape_name: &'static str,
    pub difficulty_name: &'static str,
}

impl Level {
    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.width && y < self.height
    }

    fn idx(&self, x: i32, y: i32) -> usize {
        (y * self.width + x) as usize
    }

    pub fn mask_at(&self, x: i32, y: i32) -> bool {
        self.mask[self.idx(x, y)]
    }

    pub fn remaining(&self) -> usize {
        self.arrows.iter().filter(|a| !a.removed).count()
    }

    pub fn arrow_at(&self, x: i32, y: i32) -> Option<usize> {
        if !self.in_bounds(x, y) {
            return None;
        }
        let id = self.owner[self.idx(x, y)];
        (id >= 0).then_some(id as usize)
    }

    /// Première flèche sur la trajectoire de sortie (None si la voie est libre), et nombre de
    /// cases libres devant la tête avant l'obstacle ou le bord.
    pub fn first_blocker(&self, id: usize) -> (Option<usize>, i32) {
        let a = &self.arrows[id];
        let (mut x, mut y) = (a.head().x + a.dx, a.head().y + a.dy);
        let mut free = 0;
        while self.in_bounds(x, y) {
            let o = self.owner[self.idx(x, y)];
            if o >= 0 {
                return (Some(o as usize), free);
            }
            free += 1;
            x += a.dx;
            y += a.dy;
        }
        (None, free)
    }

    pub fn is_free(&self, id: usize) -> bool {
        !self.arrows[id].removed && self.first_blocker(id).0.is_none()
    }

    /// Flèche libre la plus utile à sortir : celle qui libère le plus de flèches d'un coup, puis
    /// celle que le plus de flèches attendent, puis la première. `None` si aucune ne peut sortir.
    /// Renvoie (flèche, flèches dont elle est le seul obstacle, flèches dont elle coupe la trajectoire).
    pub fn best_hint(&self) -> Option<(usize, i32, i32)> {
        let n = self.arrows.len();
        let mut freed = vec![0i32; n];
        let mut waiting = vec![0i32; n];
        let mut is_free = vec![false; n];
        let mut seen: Vec<usize> = Vec::new();
        for a in &self.arrows {
            if a.removed {
                continue;
            }
            seen.clear();
            let (mut x, mut y) = (a.head().x + a.dx, a.head().y + a.dy);
            while self.in_bounds(x, y) {
                let o = self.owner[self.idx(x, y)];
                if o >= 0 && !seen.contains(&(o as usize)) {
                    seen.push(o as usize);
                }
                x += a.dx;
                y += a.dy;
            }
            if seen.is_empty() {
                is_free[a.id] = true;
            }
            if seen.len() == 1 {
                freed[seen[0]] += 1;
            }
            for &id in &seen {
                waiting[id] += 1;
            }
        }

        let mut best: Option<usize> = None;
        for id in 0..n {
            if !is_free[id] {
                continue;
            }
            let better = match best {
                None => true,
                Some(b) => freed[id] > freed[b] || (freed[id] == freed[b] && waiting[id] > waiting[b]),
            };
            if better {
                best = Some(id);
            }
        }
        best.map(|b| (b, freed[b], waiting[b]))
    }

    pub fn remove(&mut self, id: usize) {
        self.arrows[id].removed = true;
        for i in 0..self.arrows[id].cells.len() {
            let c = self.arrows[id].cells[i];
            let k = self.idx(c.x, c.y);
            self.owner[k] = -1;
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Générateur pseudo-aléatoire identique à `new System.Random(seed)` de .NET
// ---------------------------------------------------------------------------------------------

pub struct DotNetRandom {
    seed: [i32; 56],
    inext: usize,
    inextp: usize,
}

impl DotNetRandom {
    pub fn new(seed: i32) -> Self {
        let mut sa = [0i32; 56];
        let subtraction = if seed == i32::MIN { i32::MAX } else { seed.abs() };
        let mut mj = 161_803_398i32.wrapping_sub(subtraction);
        sa[55] = mj;
        let mut mk = 1i32;
        let mut ii = 0usize;
        for _ in 1..55 {
            ii += 21;
            if ii >= 55 {
                ii -= 55;
            }
            sa[ii] = mk;
            mk = mj.wrapping_sub(mk);
            if mk < 0 {
                mk = mk.wrapping_add(i32::MAX);
            }
            mj = sa[ii];
        }
        for _ in 1..5 {
            for i in 1..56 {
                let mut n = i + 30;
                if n >= 55 {
                    n -= 55;
                }
                sa[i] = sa[i].wrapping_sub(sa[1 + n]);
                if sa[i] < 0 {
                    sa[i] = sa[i].wrapping_add(i32::MAX);
                }
            }
        }
        Self { seed: sa, inext: 0, inextp: 21 }
    }

    fn internal_sample(&mut self) -> i32 {
        let mut i = self.inext + 1;
        if i >= 56 {
            i = 1;
        }
        let mut p = self.inextp + 1;
        if p >= 56 {
            p = 1;
        }
        let mut ret = self.seed[i].wrapping_sub(self.seed[p]);
        if ret == i32::MAX {
            ret -= 1;
        }
        if ret < 0 {
            ret = ret.wrapping_add(i32::MAX);
        }
        self.seed[i] = ret;
        self.inext = i;
        self.inextp = p;
        ret
    }

    pub fn next_double(&mut self) -> f64 {
        self.internal_sample() as f64 * (1.0 / i32::MAX as f64)
    }

    /// Entier dans [0, max[.
    pub fn next(&mut self, max: i32) -> i32 {
        (self.next_double() * max as f64) as i32
    }

    /// Entier dans [min, max[.
    pub fn next_range(&mut self, min: i32, max: i32) -> i32 {
        (self.next_double() * (max as i64 - min as i64) as f64) as i32 + min
    }
}

// ---------------------------------------------------------------------------------------------
// Générateur de niveaux : une flèche n'est acceptée que si le graphe « A doit attendre B »
// reste sans cycle, ce qui garantit qu'un niveau est toujours résoluble.
// ---------------------------------------------------------------------------------------------

const DIRS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

struct Ctx {
    w: i32,
    h: i32,
    mask: Vec<bool>,
    owner: Vec<i32>,
    rays: Vec<Vec<usize>>,
    arrows: Vec<Arrow>,
    deps: Vec<HashSet<usize>>,
    rnd: DotNetRandom,
    tangle: f64,
}

impl Ctx {
    fn inside(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h
    }
    fn idx(&self, x: i32, y: i32) -> usize {
        (y * self.w + x) as usize
    }
}

struct Candidate {
    cells: Vec<Cell>,
    dx: i32,
    dy: i32,
    blockers: HashSet<usize>,
    dependents: HashSet<usize>,
}

pub fn generate(
    seed: i32,
    w: i32,
    h: i32,
    shape: Option<fn(f64, f64) -> bool>,
    min_len: i32,
    max_len: i32,
    tangle: f64,
) -> Level {
    let n = (w * h) as usize;
    let mut c = Ctx {
        w,
        h,
        mask: vec![false; n],
        owner: vec![-1; n],
        rays: vec![Vec::new(); n],
        arrows: Vec::new(),
        deps: Vec::new(),
        rnd: DotNetRandom::new(seed),
        tangle,
    };
    let mut cells = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let inside = match shape {
                None => true,
                Some(f) => f(
                    (x as f64 + 0.5) / w as f64 * 2.0 - 1.0,
                    (y as f64 + 0.5) / h as f64 * 2.0 - 1.0,
                ),
            };
            let k = c.idx(x, y);
            c.mask[k] = inside;
            if inside {
                cells.push(Cell { x, y });
            }
        }
    }

    for _pass in 0..6 {
        shuffle(&mut cells, &mut c.rnd);
        let mut placed = false;
        for &start in &cells {
            if c.owner[c.idx(start.x, start.y)] != -1 {
                continue;
            }
            let target = c.rnd.next_range(min_len, max_len + 1);
            let path = walk(&mut c, start, target);
            if path.len() >= 2 && try_place(&mut c, &path) {
                placed = true;
            }
        }
        if !placed {
            break;
        }
    }

    // Cases orphelines : on tente de les rattacher à la queue d'une flèche voisine.
    let mut changed = true;
    while changed {
        changed = false;
        for &cell in &cells {
            if c.owner[c.idx(cell.x, cell.y)] != -1 {
                continue;
            }
            for (dx, dy) in DIRS {
                let (nx, ny) = (cell.x + dx, cell.y + dy);
                if !c.inside(nx, ny) || c.owner[c.idx(nx, ny)] < 0 {
                    continue;
                }
                let id = c.owner[c.idx(nx, ny)] as usize;
                if c.arrows[id].cells[0] != (Cell { x: nx, y: ny }) {
                    continue;
                }
                if try_extend_tail(&mut c, id, cell) {
                    changed = true;
                    break;
                }
            }
        }
    }

    Level {
        width: w,
        height: h,
        mask: c.mask,
        owner: c.owner,
        arrows: c.arrows,
        shape_name: "",
        difficulty_name: "",
    }
}

fn walk(c: &mut Ctx, start: Cell, target: i32) -> Vec<Cell> {
    let mut path = vec![start];
    let mut in_path: HashSet<Cell> = HashSet::from([start]);
    let mut last = (0, 0);
    let mut options: Vec<(i32, i32)> = Vec::with_capacity(4);
    while (path.len() as i32) < target {
        let cur = path[path.len() - 1];
        options.clear();
        for d in DIRS {
            let (nx, ny) = (cur.x + d.0, cur.y + d.1);
            if c.inside(nx, ny)
                && c.mask[c.idx(nx, ny)]
                && c.owner[c.idx(nx, ny)] == -1
                && !in_path.contains(&Cell { x: nx, y: ny })
            {
                options.push(d);
            }
        }
        if options.is_empty() {
            break;
        }
        let pick = if options.contains(&last) && c.rnd.next_double() < 0.45 {
            last
        } else {
            options[c.rnd.next(options.len() as i32) as usize]
        };
        let next = Cell { x: cur.x + pick.0, y: cur.y + pick.1 };
        path.push(next);
        in_path.insert(next);
        last = pick;
    }
    path
}

fn try_place(c: &mut Ctx, path: &[Cell]) -> bool {
    for len in (2..=path.len()).rev() {
        let forward: Vec<Cell> = path[..len].to_vec();
        let backward: Vec<Cell> = forward.iter().rev().copied().collect();
        let flip = c.rnd.next(2) == 0;
        let (a, b) = if flip { (backward, forward) } else { (forward, backward) };
        let first = evaluate(c, a);
        let second = evaluate(c, b);
        let chosen = match (first, second) {
            (Some(f), Some(s)) => {
                if c.rnd.next_double() < c.tangle {
                    let s1 = f.blockers.len() + f.dependents.len();
                    let s2 = s.blockers.len() + s.dependents.len();
                    Some(if s2 > s1 { s } else { f })
                } else {
                    Some(f)
                }
            }
            (Some(f), None) => Some(f),
            (None, s) => s,
        };
        if let Some(cand) = chosen {
            commit(c, cand);
            return true;
        }
    }
    false
}

fn evaluate(c: &Ctx, cells: Vec<Cell>) -> Option<Candidate> {
    let head = cells[cells.len() - 1];
    let prev = cells[cells.len() - 2];
    let (dx, dy) = (head.x - prev.x, head.y - prev.y);
    let own: HashSet<Cell> = cells.iter().copied().collect();
    let mut blockers = HashSet::new();
    let mut dependents = HashSet::new();

    let (mut x, mut y) = (head.x + dx, head.y + dy);
    while c.inside(x, y) {
        if own.contains(&Cell { x, y }) {
            return None; // se bloquerait elle-même
        }
        let id = c.owner[c.idx(x, y)];
        if id >= 0 {
            blockers.insert(id as usize);
        }
        x += dx;
        y += dy;
    }
    for cell in &cells {
        for &id in &c.rays[c.idx(cell.x, cell.y)] {
            dependents.insert(id);
        }
    }
    if !dependents.is_empty() && reaches(c, blockers.iter().copied(), &dependents) {
        return None;
    }
    Some(Candidate { cells, dx, dy, blockers, dependents })
}

/// Vrai si, en suivant les dépendances depuis `from`, on atteint une cible.
fn reaches(c: &Ctx, from: impl Iterator<Item = usize>, targets: &HashSet<usize>) -> bool {
    let mut seen = HashSet::new();
    let mut stack: Vec<usize> = from.collect();
    while let Some(n) = stack.pop() {
        if !seen.insert(n) {
            continue;
        }
        if targets.contains(&n) {
            return true;
        }
        stack.extend(c.deps[n].iter().copied());
    }
    false
}

fn commit(c: &mut Ctx, cand: Candidate) {
    let id = c.arrows.len();
    let color_index = c.rnd.next(1000);
    for cell in &cand.cells {
        let k = c.idx(cell.x, cell.y);
        c.owner[k] = id as i32;
    }
    let head = cand.cells[cand.cells.len() - 1];
    let (mut x, mut y) = (head.x + cand.dx, head.y + cand.dy);
    while c.inside(x, y) {
        let k = c.idx(x, y);
        c.rays[k].push(id);
        x += cand.dx;
        y += cand.dy;
    }
    for &d in &cand.dependents {
        c.deps[d].insert(id);
    }
    c.deps.push(cand.blockers);
    c.arrows.push(Arrow {
        id,
        cells: cand.cells,
        dx: cand.dx,
        dy: cand.dy,
        color_index,
        removed: false,
    });
}

fn try_extend_tail(c: &mut Ctx, id: usize, cell: Cell) -> bool {
    // La nouvelle case ne doit pas se trouver sur la trajectoire de sa propre flèche.
    let (head, dx, dy) = (c.arrows[id].head(), c.arrows[id].dx, c.arrows[id].dy);
    let (rx, ry) = (cell.x - head.x, cell.y - head.y);
    if (dx != 0 && ry == 0 && rx.signum() == dx) || (dy != 0 && rx == 0 && ry.signum() == dy) {
        return false;
    }
    let k = c.idx(cell.x, cell.y);
    let dependents: HashSet<usize> = c.rays[k].iter().copied().collect();
    if !dependents.is_empty() && reaches(c, std::iter::once(id), &dependents) {
        return false;
    }
    c.arrows[id].cells.insert(0, cell);
    c.owner[k] = id as i32;
    for d in dependents {
        c.deps[d].insert(id);
    }
    true
}

fn shuffle(list: &mut [Cell], rnd: &mut DotNetRandom) {
    for i in (1..list.len()).rev() {
        let j = rnd.next(i as i32 + 1) as usize;
        list.swap(i, j);
    }
}

// ---------------------------------------------------------------------------------------------
// Fabrique : le niveau n° N d'une difficulté donnée, toujours identique pour un même numéro.
// ---------------------------------------------------------------------------------------------

/// Les 13 premières silhouettes sont celles des niveaux d'origine : ne pas changer leur ordre.
const LEGACY_SHAPES: usize = 13;

const SHAPES: [(&str, fn(f64, f64) -> bool); 19] = [
    ("Cœur", heart),
    ("Disque", |u, v| u * u + v * v <= 1.0),
    ("Maison", house),
    ("Étoile", star),
    ("Chat", cat),
    ("Losange", |u, v| u.abs() + v.abs() <= 1.0),
    ("Sapin", tree),
    ("Poisson", fish),
    ("Lune", |u, v| u * u + v * v <= 1.0 && (u - 0.5) * (u - 0.5) + (v + 0.1) * (v + 0.1) > 0.62),
    ("Champignon", mushroom),
    ("Anneau", |u, v| {
        let r = u * u + v * v;
        r <= 1.0 && r >= 0.2
    }),
    ("Croix", |u, v| u.abs() <= 0.42 || v.abs() <= 0.42),
    ("Hexagone", |u, v| v.abs() <= 0.88 && v.abs() <= 1.76 * (1.0 - u.abs())),
    ("Papillon", butterfly),
    ("Goutte", drop_shape),
    ("Couronne", crown),
    ("Trèfle", clover),
    ("Éclair", lightning),
    ("Flèche", big_arrow),
];

/// Arrondi au plus proche, les demis vers le pair, comme `Math.Round` de .NET.
fn round(v: f64) -> i32 {
    v.round_ties_even() as i32
}

/// Nombre de cases d'une silhouette dessinée dans un carré de `side` cases de côté.
fn shape_cells(shape: fn(f64, f64) -> bool, side: i32) -> i32 {
    let at = |i: i32| (i as f64 + 0.5) / side as f64 * 2.0 - 1.0;
    let mut count = 0;
    for y in 0..side {
        for x in 0..side {
            if shape(at(x), at(y)) {
                count += 1;
            }
        }
    }
    count
}

/// Côté maximal d'une silhouette : au-delà, les cases deviennent trop petites à l'écran.
const MAX_SHAPE_SIDE: i32 = 44;

/// `speed` (indice de `SPEED_NAMES`) ne joue que pour la difficulté progressive.
pub fn create_level(difficulty: usize, number: i32, speed: usize) -> Level {
    // Niveaux d'origine : les quatre difficultés fixes et le rythme lent, à ne pas modifier.
    let legacy = difficulty != 0 || speed == SPEED_SLOW;
    let (mut h, min_len, max_len, tangle, label) = match difficulty {
        1 => (8, 2, 5, 0.2, "Facile"),
        2 => (13, 3, 8, 0.5, "Moyen"),
        3 => (19, 3, 12, 0.7, "Difficile"),
        4 => (27, 4, 16, 0.9, "Expert"),
        _ => {
            // Avancement de 0 (premier niveau) à 1 (taille maximale). Aux rythmes normal et
            // rapide, la montée est forte au début puis plus douce : plafond aux niveaux 51 et 26.
            let t = match speed {
                SPEED_SLOW => ((number - 1) as f64 / 80.0).min(1.0),
                SPEED_NORMAL => ((number - 1) as f64 / 50.0).min(1.0).powf(0.7),
                _ => ((number - 1) as f64 / 25.0).min(1.0).powf(0.7),
            };
            let label = if t < 0.2 {
                "Facile"
            } else if t < 0.5 {
                "Moyen"
            } else if t < 0.8 {
                "Difficile"
            } else {
                "Expert"
            };
            (
                if legacy { 7 + round(20.0 * t) + number % 2 } else { 8 + round(20.0 * t) },
                2 + (2.0 * t) as i32,
                4 + (12.0 * t) as i32,
                0.2 + 0.7 * t,
                label,
            )
        }
    };

    let mut w = round(h as f64 * 1.3);
    let mut shape = None;
    let mut shape_name = "Rectangle";
    // Niveaux d'origine : une silhouette sur trois, parmi les 13 premières. Aux rythmes normal
    // et rapide : une sur deux, parmi toutes.
    let pick = if legacy {
        (number % 3 == 0).then(|| ((number / 3 - 1) as usize) % LEGACY_SHAPES)
    } else {
        (number % 2 == 0).then(|| ((number / 2 - 1) as usize) % SHAPES.len())
    };
    if let Some(i) = pick {
        let s = SHAPES[i];
        shape = Some(s.1);
        shape_name = s.0;
        // Une silhouette n'est lisible qu'avec assez de cases.
        if legacy {
            h = 15.max(round(h as f64 * 1.3) + 2);
        } else {
            // Autant de cases que le rectangle de même rang : la difficulté ne recule pas sur
            // les silhouettes creuses (étoile, lune).
            let target = w * h;
            h = 15;
            while h < MAX_SHAPE_SIDE && shape_cells(s.1, h) < target {
                h += 1;
            }
        }
        w = h;
    }

    let seed = number
        .wrapping_mul(7919)
        .wrapping_add((difficulty as i32).wrapping_mul(104_729))
        .wrapping_add(12_345);
    let mut level = generate(seed, w, h, shape, min_len, max_len, tangle);
    level.shape_name = shape_name;
    level.difficulty_name = label;
    level
}

/// Numéro du jour (jours écoulés depuis le 1er janvier 1970) d'une date du calendrier.
pub fn day_number(year: i32, month: u32, day: u32) -> i32 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let m = month as i32;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + day as i32 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Défi du jour : une silhouette d'environ 300 cases, la même pour tous les joueurs un jour
/// donné. Les silhouettes se suivent de jour en jour.
pub fn create_daily(day: i32) -> Level {
    let (name, shape) = SHAPES[day.rem_euclid(SHAPES.len() as i32) as usize];
    let mut side = 15;
    while side < MAX_SHAPE_SIDE && shape_cells(shape, side) < 300 {
        side += 1;
    }
    let seed = day.wrapping_mul(7919).wrapping_add(987_654_321);
    let mut level = generate(seed, side, side, Some(shape), 3, 9, 0.6);
    level.shape_name = name;
    level.difficulty_name = "Défi du jour";
    level
}

/// Petit niveau fixe du tutoriel (6 × 4 cases, 8 flèches dont 4 libres), identique dans les deux versions.
pub fn create_tutorial() -> Level {
    let mut level = generate(62, 6, 4, None, 2, 4, 0.5);
    level.shape_name = "Tutoriel";
    level.difficulty_name = "Tutoriel";
    level
}

// --- Silhouettes : u, v dans [-1, 1], v vers le bas ---

fn butterfly(u: f64, v: f64) -> bool {
    let a = u.abs();
    a <= 0.16 && v.abs() <= 0.8
        || ell(a, v, 0.55, -0.42, 0.42, 0.5)
        || ell(a, v, 0.42, 0.52, 0.32, 0.4)
}

fn drop_shape(u: f64, v: f64) -> bool {
    ell(u, v, 0.0, 0.32, 0.68, 0.68) || tri(u, v, 0.0, -1.0, -0.6, 0.0, 0.6, 0.0)
}

fn crown(u: f64, v: f64) -> bool {
    let a = u.abs();
    a <= 0.92 && (0.25..=0.85).contains(&v)
        || tri(a, v, 0.92, -0.72, 0.92, 0.3, 0.3, 0.3)
        || tri(u, v, 0.0, -0.88, -0.48, 0.3, 0.48, 0.3)
}

fn clover(u: f64, v: f64) -> bool {
    ell(u, v, 0.0, -0.56, 0.4, 0.4)
        || ell(u.abs(), v, 0.56, 0.06, 0.4, 0.4)
        || ell(u, v, 0.0, -0.08, 0.22, 0.22)
        || u.abs() <= 0.12 && (0.0..=1.0).contains(&v)
}

fn lightning(u: f64, v: f64) -> bool {
    tri(u, v, 0.7, -1.0, -0.85, 0.25, 0.4, 0.25) || tri(u, v, 0.85, -0.25, -0.4, -0.25, -0.7, 1.0)
}

fn big_arrow(u: f64, v: f64) -> bool {
    tri(u, v, 0.0, -1.0, -0.92, 0.02, 0.92, 0.02) || u.abs() <= 0.38 && (0.0..=1.0).contains(&v)
}

fn heart(u: f64, v: f64) -> bool {
    let (x, y) = (u * 1.25, -v * 1.25 + 0.25);
    let a = x * x + y * y - 1.0;
    a * a * a - x * x * y * y * y <= 0.0
}

fn house(u: f64, v: f64) -> bool {
    tri(u, v, 0.0, -1.0, 1.0, -0.1, -1.0, -0.1) || (u.abs() <= 0.74 && v >= -0.1)
}

fn tree(u: f64, v: f64) -> bool {
    tri(u, v, 0.0, -1.0, 0.55, -0.3, -0.55, -0.3)
        || tri(u, v, 0.0, -0.65, 0.78, 0.2, -0.78, 0.2)
        || tri(u, v, 0.0, -0.2, 1.0, 0.7, -1.0, 0.7)
        || (u.abs() <= 0.2 && v >= 0.7)
}

fn cat(u: f64, v: f64) -> bool {
    ell(u, v, 0.0, 0.22, 0.95, 0.78)
        || tri(u, v, -0.95, -1.0, -0.2, -0.45, -0.92, 0.1)
        || tri(u, v, 0.95, -1.0, 0.2, -0.45, 0.92, 0.1)
}

fn fish(u: f64, v: f64) -> bool {
    ell(u, v, -0.2, 0.0, 0.8, 0.6) || tri(u, v, 0.4, 0.0, 1.0, -0.7, 1.0, 0.7)
}

fn mushroom(u: f64, v: f64) -> bool {
    (v <= 0.05 && ell(u, v, 0.0, 0.05, 1.0, 1.05)) || (u.abs() <= 0.36 && v >= 0.05)
}

fn star(u: f64, v: f64) -> bool {
    let mut px = [0.0f64; 10];
    let mut py = [0.0f64; 10];
    for i in 0..10 {
        let r = if i % 2 == 0 { 1.05 } else { 0.48 };
        let ang = -std::f64::consts::PI / 2.0 + i as f64 * std::f64::consts::PI / 5.0;
        px[i] = r * ang.cos();
        py[i] = r * ang.sin() + 0.08;
    }
    let mut inside = false;
    let mut j = 9;
    for i in 0..10 {
        if (py[i] > v) != (py[j] > v) && u < (px[j] - px[i]) * (v - py[i]) / (py[j] - py[i]) + px[i] {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn ell(u: f64, v: f64, cx: f64, cy: f64, rx: f64, ry: f64) -> bool {
    let (a, b) = ((u - cx) / rx, (v - cy) / ry);
    a * a + b * b <= 1.0
}

#[allow(clippy::too_many_arguments)]
fn tri(u: f64, v: f64, x1: f64, y1: f64, x2: f64, y2: f64, x3: f64, y3: f64) -> bool {
    let d1 = (u - x2) * (y1 - y2) - (x1 - x2) * (v - y2);
    let d2 = (u - x3) * (y2 - y3) - (x2 - x3) * (v - y3);
    let d3 = (u - x1) * (y3 - y1) - (x3 - x1) * (v - y1);
    let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(neg && pos)
}

// ---------------------------------------------------------------------------------------------
// Autotest : génère de nombreux niveaux, vérifie qu'ils se vident tous, et calcule une
// empreinte, à comparer à celles de `scripts\reference` (`scripts\controles.ps1` le fait).
// ---------------------------------------------------------------------------------------------

fn fingerprint(print: &mut u64, level: &Level) {
    let mut mix = |v: i32| {
        for b in v.to_le_bytes() {
            *print ^= b as u64;
            *print = print.wrapping_mul(1_099_511_628_211);
        }
    };
    mix(level.width);
    mix(level.height);
    mix(level.arrows.len() as i32);
    for a in &level.arrows {
        mix(a.dx);
        mix(a.dy);
        mix(a.color_index);
        mix(a.cells.len() as i32);
        for c in &a.cells {
            mix(c.x);
            mix(c.y);
        }
    }
}

/// Jeux de niveaux contrôlés : (nom, difficulté, rythme). Les cinq premiers sont les niveaux
/// d'origine, dont les empreintes ne doivent pas changer.
const SELFTEST_SETS: [(&str, usize, usize); 7] = [
    ("Progressive lente", 0, 0),
    ("Facile", 1, 0),
    ("Moyen", 2, 0),
    ("Difficile", 3, 0),
    ("Expert", 4, 0),
    ("Progressive normale", 0, 1),
    ("Progressive rapide", 0, 2),
];

pub fn selftest() -> String {
    let mut out = String::new();
    let mut failures = 0;
    for (name, diff, speed) in SELFTEST_SETS {
        let count = 150;
        let mut unsolved = 0;
        let (mut fill, mut arrows, mut free, mut ms) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
        let mut print: u64 = 14_695_981_039_346_656_037;
        for n in 1..=count {
            let start = std::time::Instant::now();
            let mut level = create_level(diff, n, speed);
            ms = ms.max(start.elapsed().as_secs_f64() * 1000.0);
            let cells = level.mask.iter().filter(|m| **m).count();
            let used = level.owner.iter().filter(|o| **o >= 0).count();
            fill += used as f64 / cells as f64;
            fingerprint(&mut print, &level);
            arrows += level.arrows.len() as f64;
            let free_now = (0..level.arrows.len()).filter(|&i| level.is_free(i)).count();
            free += free_now as f64 / level.arrows.len() as f64;

            let mut progress = true;
            while progress {
                progress = false;
                for i in 0..level.arrows.len() {
                    if level.is_free(i) {
                        level.remove(i);
                        progress = true;
                    }
                }
            }
            if level.remaining() > 0 {
                unsolved += 1;
            }
        }
        failures += unsolved;
        let c = count as f64;
        let _ = writeln!(
            out,
            "{:<19} niveaux={} non résolus={} remplissage={:.1} % flèches/niveau={:.0} libres au départ={:.0} % génération max={:.0} ms",
            name, count, unsolved, fill / c * 100.0, arrows / c, free / c * 100.0, ms
        );
        let _ = writeln!(out, "  empreinte {} = {:016X}", name, print);
    }
    // Défis du jour : 60 jours de suite, tous résolubles.
    let mut print: u64 = 14_695_981_039_346_656_037;
    let mut unsolved = 0;
    for day in 20_000..20_060 {
        let mut level = create_daily(day);
        fingerprint(&mut print, &level);
        while let Some((id, _, _)) = level.best_hint() {
            level.remove(id);
        }
        if level.remaining() > 0 {
            unsolved += 1;
        }
    }
    failures += unsolved;
    let _ = writeln!(out, "  empreinte Défis du jour = {:016X} (60 jours, {} non résolus)", print, unsolved);

    let tutorial = create_tutorial();
    let mut print: u64 = 14_695_981_039_346_656_037;
    fingerprint(&mut print, &tutorial);
    let free = (0..tutorial.arrows.len()).filter(|&i| tutorial.is_free(i)).count();
    let _ = writeln!(out, "  empreinte Tutoriel = {:016X} ({} flèches, {} libres)", print, tutorial.arrows.len(), free);

    // Indices : chaque niveau est vidé en ne suivant que l'indice proposé.
    // Deux empreintes : les niveaux d'origine, puis les rythmes ajoutés en 1.5.0.
    for (title, sets) in [("Indices", &SELFTEST_SETS[..5]), ("Indices des rythmes", &SELFTEST_SETS[5..])] {
        let mut print: u64 = 14_695_981_039_346_656_037;
        let mut mix = |v: i32| {
            for b in v.to_le_bytes() {
                print ^= b as u64;
                print = print.wrapping_mul(1_099_511_628_211);
            }
        };
        let (mut hint_levels, mut hint_failures) = (0, 0);
        for &(_, diff, speed) in sets {
            for n in 1..=30 {
                let mut level = create_level(diff, n, speed);
                while let Some((id, frees, awaited)) = level.best_hint() {
                    mix(id as i32);
                    mix(frees);
                    mix(awaited);
                    level.remove(id);
                }
                hint_levels += 1;
                if level.remaining() > 0 {
                    hint_failures += 1;
                }
            }
        }
        failures += hint_failures;
        let _ = writeln!(out, "  empreinte {} = {:016X} ({} niveaux, {} non vidés)", title, print, hint_levels, hint_failures);
    }
    if failures == 0 {
        out.push_str("OK : tous les niveaux sont résolubles.\n");
    } else {
        let _ = writeln!(out, "ÉCHEC : {failures} niveaux non résolubles.");
    }
    out
}
