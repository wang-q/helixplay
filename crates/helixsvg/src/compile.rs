//! AST → IR: style resolution, group transforms, named points.

use std::collections::BTreeMap;

use crate::font::Face;
use crate::ir::{Anchor, Arrow, Bounds, Cap, Figure, Item, MathStyle, P, Rgba, Style};
use crate::{math, palette, parse, vars};
use parse::{Coord, Diag, Key, Stmt, Value, nearest};

/// Compiles a figure source into the IR. Reports every error it finds.
///
/// A figure with no variables is compiled as it stands; one that names values
/// the caller has to supply goes through [`compile_with`].
pub fn compile(src: &str) -> Result<Figure, Vec<Diag>> {
    compile_with(src, &vars::Vars::new())
}

/// Compiles a figure source with every `$name` filled in from `vars`.
///
/// The binding happens on the source, before the parser sees it — a variable
/// is a name for a literal, not an expression (see [`crate::vars`]). Line
/// numbers survive it, so a diagnostic still points where the author was
/// looking.
pub fn compile_with(src: &str, vars: &vars::Vars) -> Result<Figure, Vec<Diag>> {
    let (src, lets) = crate::vars::substitute_lets(src, vars)?;
    let stmts = parse::parse(&src)?;
    let mut compiler = Compiler::default();
    compiler.collect_names(&stmts, Xf::IDENTITY);
    compiler.emit_all(&stmts, Xf::IDENTITY);
    if !compiler.diags.is_empty() {
        return Err(compiler.diags);
    }
    Ok(Figure {
        items: compiler.items,
        names: compiler.names,
        bounds: compiler.bounds.unwrap_or(Bounds::point(P::new(0.0, 0.0))),
        splits: compiler.splits,
        lets,
    })
}

/// A figure from items a caller built itself, bounded the way the parser bounds
/// a file's.
///
/// The bounds are not decoration: the SVG writer makes its `viewBox` from them,
/// and a reader that fits the figure into a slot needs them too. Going through
/// the same pass means a drawn figure and a parsed one are the same kind of
/// object, which is the point of having the IR in the first place.
pub fn figure_of(items: Vec<Item>) -> Figure {
    let mut bounds: Option<Bounds> = None;
    for item in &items {
        if let Some(b) = item_bounds(item) {
            match &mut bounds {
                Some(acc) => {
                    acc.include(b.min);
                    acc.include(b.max);
                }
                None => bounds = Some(b),
            }
        }
    }
    Figure {
        items,
        names: BTreeMap::new(),
        bounds: bounds.unwrap_or(Bounds::point(P::new(0.0, 0.0))),
        splits: Vec::new(),
        // Items a caller built itself have no page behind them, so there is
        // nothing to read back.
        lets: BTreeMap::new(),
    }
}

/// Translate, rotate and uniformly scale. Groups compose these; nothing else
/// does, so a `circle` stays a circle.
#[derive(Clone, Copy)]
struct Xf {
    tx: f32,
    ty: f32,
    cos: f32,
    sin: f32,
    s: f32,
}

impl Xf {
    const IDENTITY: Xf = Xf {
        tx: 0.0,
        ty: 0.0,
        cos: 1.0,
        sin: 0.0,
        s: 1.0,
    };

    fn apply(self, p: P) -> P {
        let x = p.x * self.s;
        let y = p.y * self.s;
        P::new(
            self.tx + x * self.cos - y * self.sin,
            self.ty + x * self.sin + y * self.cos,
        )
    }

    /// `self` first, then `outer`.
    fn then(self, outer: Xf) -> Xf {
        let t = outer.apply(P::new(self.tx, self.ty));
        Xf {
            tx: t.x,
            ty: t.y,
            cos: outer.cos * self.cos - outer.sin * self.sin,
            sin: outer.sin * self.cos + outer.cos * self.sin,
            s: outer.s * self.s,
        }
    }

    fn degrees(self) -> f32 {
        self.sin.atan2(self.cos).to_degrees()
    }
}

#[derive(Default)]
struct Compiler {
    names: BTreeMap<String, P>,
    styles: Vec<BTreeMap<String, Vec<Key>>>,
    items: Vec<Item>,
    bounds: Option<Bounds>,
    diags: Vec<Diag>,
    /// The layer being filled, where it started, and where the ones before it
    /// ended.
    layer: u32,
    layer_start: usize,
    splits: Vec<usize>,
    /// How deep in `group { … }` the compiler is; `layer` is only legal at 1.
    depth: u32,
}

impl Compiler {
    /// Pass one: every `point`, already in world space. Names are usable before
    /// they are written, which is what makes a figure read top-down.
    fn collect_names(&mut self, stmts: &[Stmt], xf: Xf) {
        for stmt in stmts {
            match stmt {
                Stmt::Point { at, name, .. } => {
                    let p = match at {
                        Coord::Abs(x, y) => xf.apply(P::new(*x, *y)),
                        Coord::Named(other) => match self.names.get(other).copied() {
                            Some(p) => p,
                            None => continue,
                        },
                    };
                    self.names.insert(name.clone(), p);
                }
                Stmt::Group { keys, body } => {
                    let mut sink = Vec::new();
                    let mut k = Keys::new(keys.clone());
                    let at = k.coord("at", &mut sink);
                    let rotate = k.num("rotate", &mut sink).unwrap_or(0.0);
                    let scale = k.num("scale", &mut sink).unwrap_or(1.0);
                    let origin = match at {
                        Some(Coord::Abs(x, y)) => xf.apply(P::new(x, y)),
                        Some(Coord::Named(n)) => {
                            self.names.get(&n).copied().unwrap_or(P::new(0.0, 0.0))
                        }
                        None => P::new(0.0, 0.0),
                    };
                    let inner = Xf {
                        tx: origin.x,
                        ty: origin.y,
                        cos: rotate.to_radians().cos(),
                        sin: rotate.to_radians().sin(),
                        s: scale,
                    };
                    self.collect_names(body, inner.then(xf));
                }
                _ => {}
            }
        }
    }

    fn emit_all(&mut self, stmts: &[Stmt], xf: Xf) {
        self.styles.push(BTreeMap::new());
        self.depth += 1;
        for stmt in stmts {
            self.emit(stmt, xf);
        }
        self.depth -= 1;
        self.styles.pop();
    }

    fn emit(&mut self, stmt: &Stmt, xf: Xf) {
        match stmt {
            Stmt::Style { name, keys } => {
                self.styles
                    .last_mut()
                    .expect("scope")
                    .insert(name.clone(), keys.clone());
            }
            Stmt::Layer { n } => self.switch_layer(*n),
            Stmt::Group { keys, body } => {
                let mut keys = self.keys(keys.clone());
                let at = keys.coord("at", &mut self.diags);
                let rotate = keys.num("rotate", &mut self.diags).unwrap_or(0.0);
                let scale = keys.num("scale", &mut self.diags).unwrap_or(1.0);
                self.report_leftovers(&keys);
                let origin = at.map_or(P::new(0.0, 0.0), |c| self.point(&c, xf));
                let inner = Xf {
                    tx: origin.x,
                    ty: origin.y,
                    cos: rotate.to_radians().cos(),
                    sin: rotate.to_radians().sin(),
                    s: scale,
                };
                self.emit_all(body, inner.then(xf));
            }
            Stmt::Point {
                at,
                name,
                dot,
                keys,
            } => {
                let p = self.point(at, xf);
                let mut keys = self.keys(keys.clone());
                let style = self.resolve_style(&mut keys);
                self.report_leftovers(&keys);
                self.names.insert(name.clone(), p);
                if *dot {
                    self.push(Item::Point {
                        pos: p,
                        name: name.clone(),
                        dot: true,
                        style,
                    });
                }
            }
            _ => self.emit_shape(stmt, xf),
        }
    }

    fn emit_shape(&mut self, stmt: &Stmt, xf: Xf) {
        match stmt {
            Stmt::Line { pts, closed, keys } => {
                let pts: Vec<P> = pts.iter().map(|c| self.point(c, xf)).collect();
                let mut keys = self.keys(keys.clone());
                let style = self.resolve_style(&mut keys);
                self.report_leftovers(&keys);
                self.push(Item::Line {
                    pts,
                    closed: *closed,
                    style,
                });
            }
            Stmt::Curve { pts, keys } => {
                let p: Vec<P> = pts.iter().map(|c| self.point(c, xf)).collect();
                let mut keys = self.keys(keys.clone());
                let style = self.resolve_style(&mut keys);
                self.report_leftovers(&keys);
                self.push(Item::Curve {
                    p0: p[0],
                    c1: p[1],
                    c2: p[2],
                    p3: p[3],
                    style,
                });
            }
            Stmt::Bend {
                from,
                to,
                lift,
                keys,
            } => {
                let a = self.point(from, xf);
                let b = self.point(to, xf);
                let mut keys = self.keys(keys.clone());
                let style = self.resolve_style(&mut keys);
                self.report_leftovers(&keys);
                // Quadratic control point, turned into a cubic so the IR has
                // one curve type only. `lift` is the height of the arc above the
                // chord, and a quadratic reaches half its control height, hence
                // the factor of two.
                let dx = b.x - a.x;
                let dy = b.y - a.y;
                let len = (dx * dx + dy * dy).sqrt().max(1e-4);
                let ctrl = P::new(
                    (a.x + b.x) * 0.5 - dy / len * lift * 2.0,
                    (a.y + b.y) * 0.5 + dx / len * lift * 2.0,
                );
                let c1 = P::new(
                    a.x + (ctrl.x - a.x) * 2.0 / 3.0,
                    a.y + (ctrl.y - a.y) * 2.0 / 3.0,
                );
                let c2 = P::new(
                    b.x + (ctrl.x - b.x) * 2.0 / 3.0,
                    b.y + (ctrl.y - b.y) * 2.0 / 3.0,
                );
                self.push(Item::Curve {
                    p0: a,
                    c1,
                    c2,
                    p3: b,
                    style,
                });
            }
            Stmt::Arc {
                center,
                r,
                from,
                to,
                keys,
            } => {
                let c = self.point(center, xf);
                let mut keys = self.keys(keys.clone());
                let style = self.resolve_style(&mut keys);
                self.report_leftovers(&keys);
                self.push(Item::Arc {
                    center: c,
                    r: r * xf.s,
                    from: from + xf.degrees(),
                    to: to + xf.degrees(),
                    style,
                });
            }
            Stmt::Wedge {
                center,
                inner,
                outer,
                from,
                to,
                keys,
            } => {
                let c = self.point(center, xf);
                let mut keys = self.keys(keys.clone());
                let style = self.resolve_style(&mut keys);
                self.report_leftovers(&keys);
                // A wedge that closes on itself is a ring, and one arc cannot
                // draw it: two half-turns can. Say so instead of emitting a
                // degenerate path the browser silently drops.
                let span = (to - from).rem_euclid(360.0);
                if !(0.5..=359.5).contains(&span) {
                    self.diags.push(Diag {
                        line: keys.first_line(),
                        col: 1,
                        msg: "`wedge` 要跨开一点：0 < to − from < 360。整圈用两块拼"
                            .into(),
                    });
                    return;
                }
                self.push(Item::Wedge {
                    center: c,
                    inner: inner * xf.s,
                    outer: outer * xf.s,
                    from: from + xf.degrees(),
                    to: to + xf.degrees(),
                    style,
                });
            }
            Stmt::Rect { a, b, radius, keys } => {
                let pa = self.point(a, xf);
                let pb = self.point(b, xf);
                let mut keys = self.keys(keys.clone());
                let style = self.resolve_style(&mut keys);
                self.report_leftovers(&keys);
                if xf.sin.abs() > f32::EPSILON {
                    // A turned rectangle is no longer an axis-aligned box, and
                    // the two given corners are *opposite* ones: their min/max
                    // describes a different, smaller shape (28×28 at 30° came
                    // out 10×38). Four corners as a closed path keep it. The
                    // corners have to be read in local space, which a named
                    // point no longer has — it was resolved to world space when
                    // it was defined.
                    match (a, b) {
                        (Coord::Abs(ax, ay), Coord::Abs(bx, by)) => {
                            if *radius > 0.0 {
                                self.diags.push(Diag {
                                    line: keys.first_line(),
                                    col: 1,
                                    msg: "旋转的 group 里 rect 画不了圆角：要么去掉 rotate，\
                                          要么把它拆成四条 line"
                                        .into(),
                                });
                            }
                            let corners = [
                                (*ax, *ay),
                                (*bx, *ay),
                                (*bx, *by),
                                (*ax, *by),
                            ];
                            self.push(Item::Line {
                                pts: corners
                                    .iter()
                                    .map(|&(x, y)| xf.apply(P::new(x, y)))
                                    .collect(),
                                closed: true,
                                style,
                            });
                        }
                        _ => self.diags.push(Diag {
                            line: keys.first_line(),
                            col: 1,
                            msg: "旋转的 group 里 rect 的两个角都要写绝对坐标：命名点已经是\
                                  世界坐标，转不回去了"
                                .into(),
                        }),
                    }
                } else {
                    self.push(Item::Rect {
                        min: P::new(pa.x.min(pb.x), pa.y.min(pb.y)),
                        max: P::new(pa.x.max(pb.x), pa.y.max(pb.y)),
                        radius: radius * xf.s,
                        style,
                    });
                }
            }
            Stmt::Circle { center, r, keys } => {
                let c = self.point(center, xf);
                let mut keys = self.keys(keys.clone());
                let style = self.resolve_style(&mut keys);
                self.report_leftovers(&keys);
                self.push(Item::Circle {
                    center: c,
                    r: r * xf.s,
                    style,
                });
            }
            Stmt::Text { at, text, keys } => {
                let pos = self.point(at, xf);
                let mut keys = self.keys(keys.clone());
                let anchor = keys.anchor(&mut self.diags);
                let valign = keys.valign(&mut self.diags);
                let size = keys.num("size", &mut self.diags).unwrap_or(12.0) * xf.s;
                let mono = keys.flag("mono", &mut self.diags);
                let color = keys
                    .color("color", &mut self.diags)
                    .flatten()
                    .unwrap_or(Rgba::rgb(0.95, 0.97, 1.0));
                // A turned run turns with its group, and in place: the pivot is
                // the middle of the box, so a run placed on its middle stays
                // where it was put (`docs/HELIXSVG.md` §2.12).
                let rotate = keys.num("rotate", &mut self.diags).unwrap_or(0.0);
                let _style = self.resolve_style(&mut keys);
                self.report_leftovers(&keys);
                let face = if mono { Face::Mono } else { Face::Ui };
                // The point a run is placed on is its baseline; a figure that
                // is laid out in rows thinks in the middle of a line, and the
                // distance between the two is the face's own numbers.
                let pos = P::new(pos.x, pos.y + valign.shift(face, size));
                self.push(Item::Text {
                    pos,
                    anchor,
                    text: text.clone(),
                    size,
                    color,
                    face,
                    rotate: rotate + xf.degrees(),
                });
            }
            Stmt::Math { at, latex, keys } => {
                let pos = self.point(at, xf);
                let mut keys = self.keys(keys.clone());
                let anchor = keys.anchor(&mut self.diags);
                let size = keys.num("size", &mut self.diags).unwrap_or(12.0) * xf.s;
                let color = keys
                    .color("color", &mut self.diags)
                    .flatten()
                    .unwrap_or(Rgba::rgb(0.95, 0.97, 1.0));
                let inline = keys.flag("inline", &mut self.diags);
                let display = keys.flag("display", &mut self.diags);
                let line = keys.first_line();
                let style = if inline && display {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "`inline` 与 `display` 只能写一个".into(),
                    });
                    MathStyle::Inline
                } else if inline {
                    MathStyle::Inline
                } else {
                    MathStyle::Display
                };
                let _style = self.resolve_style(&mut keys);
                self.report_leftovers(&keys);
                match math::typeset(latex, size, color, style) {
                    Ok(set) => self.push(Item::Math {
                        pos,
                        anchor,
                        latex: latex.clone(),
                        size,
                        color,
                        style,
                        metrics: set.metrics,
                        parts: set.parts,
                    }),
                    Err(err) => self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: format!("公式排版失败：{err}"),
                    }),
                }
            }
            Stmt::Tree { at, newick, keys } => {
                let mut keys = self.keys(keys.clone());
                let style = self.resolve_style(&mut keys);
                let size = keys.num("size", &mut self.diags).unwrap_or(12.0);
                let color = keys
                    .color("color", &mut self.diags)
                    .flatten()
                    .unwrap_or(Rgba::rgb(0.95, 0.97, 1.0));
                let support = keys.num("support", &mut self.diags).unwrap_or(0.0);
                let gap = keys.num("gap", &mut self.diags).unwrap_or(40.0);
                let depth = keys.num("depth", &mut self.diags);
                let mode = keys.mode(&mut self.diags);
                let line = keys.first_line();
                self.report_leftovers(&keys);
                let Some(depth) = depth else {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "`tree` 要一个 `depth=`：根到最深那片叶的横向距离"
                            .to_string(),
                    });
                    return;
                };
                let root = match crate::newick::parse(newick) {
                    Ok(root) => root,
                    Err(msg) => {
                        self.diags.push(Diag {
                            line,
                            col: 1,
                            msg: format!("这棵树没能读进来：{msg}"),
                        });
                        return;
                    }
                };
                let options = crate::tree::Options {
                    gap,
                    depth,
                    mode,
                    label: size,
                    label_color: color,
                    support,
                    branch: style,
                };
                // The layout works around the root at the origin; `place` puts
                // that origin where the statement said, and carries the group's
                // rotation and scale along with it.
                let origin = self.point(at, xf);
                let place = Xf {
                    tx: origin.x,
                    ty: origin.y,
                    cos: xf.cos,
                    sin: xf.sin,
                    s: xf.s,
                };
                for item in crate::tree::draw(&root, &options) {
                    self.push(mapped(item, place));
                }
            }
            Stmt::Group { .. }
            | Stmt::Point { .. }
            | Stmt::Style { .. }
            | Stmt::Layer { .. } => {}
        }
    }

    /// Moves to the next layer, cutting the drawing where the last one ended.
    ///
    /// Numbers go up by one and start at nought: the file reads back to front,
    /// because that is the order the marks are stacked in, and a layer that
    /// skipped a number would leave a slice of the stack nobody named.
    fn switch_layer(&mut self, n: u32) {
        if self.depth > 1 {
            self.diags.push(Diag {
                line: 0,
                col: 0,
                msg: "`layer` 只能在顶层用：group 里的图元跟着外面那一层走".to_string(),
            });
            return;
        }
        if n == self.layer {
            return;
        }
        if n == self.layer + 1 {
            // A layer with nothing in it is a depth the caller passes and
            // nothing is drawn at: the depth list and the file's layers would
            // stop lining up.
            if self.items.len() == self.layer_start {
                self.diags.push(Diag {
                    line: 0,
                    col: 0,
                    msg: format!(
                        "第 {} 层没有任何图元，`layer` 要从 0 起一层一层写",
                        self.layer
                    ),
                });
                return;
            }
            self.splits.push(self.items.len());
            self.layer = n;
            self.layer_start = self.items.len();
            return;
        }
        self.diags.push(Diag {
            line: 0,
            col: 0,
            msg: format!(
                "层号要一个一个加：当前是第 {} 层，不能跳到第 {n} 层",
                self.layer
            ),
        });
    }

    fn point(&mut self, c: &Coord, xf: Xf) -> P {
        match c {
            Coord::Abs(x, y) => xf.apply(P::new(*x, *y)),
            Coord::Named(name) => match self.names.get(name) {
                Some(p) => *p,
                None => {
                    self.diags.push(Diag {
                        line: 0,
                        col: 0,
                        msg: format!("没有叫 `{name}` 的点"),
                    });
                    P::new(0.0, 0.0)
                }
            },
        }
    }

    fn resolve_style(&mut self, keys: &mut Keys) -> Style {
        let mut style = Style::default();
        apply_style_keys(&mut style, keys, &mut self.diags);
        style
    }

    /// Builds a key list, splicing the referenced styles in at the end so this
    /// statement's own keys win: `take` always finds the first match.
    fn keys(&mut self, items: Vec<Key>) -> Keys {
        let mut keys = Keys::new(items);
        self.expand_style(&mut keys, 0);
        keys
    }

    fn expand_style(&mut self, keys: &mut Keys, depth: usize) {
        let Some(k) = keys.take("style") else {
            return;
        };
        let Some(Value::Ident(name)) = k.value else {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`style=` 后面要一个样式的名字".to_string(),
            });
            return;
        };
        if depth > 8 {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!("样式 `{name}` 引用了自己"),
            });
            return;
        }
        match self.lookup_style(&name).cloned() {
            Some(def) => {
                let mut inner = Keys::new(def);
                self.expand_style(&mut inner, depth + 1);
                keys.items.extend(inner.items);
            }
            None => self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!("没有叫 `{name}` 的样式"),
            }),
        }
    }

    fn lookup_style(&self, name: &str) -> Option<&Vec<Key>> {
        self.styles.iter().rev().find_map(|scope| scope.get(name))
    }

    fn report_leftovers(&mut self, keys: &Keys) {
        for k in &keys.items {
            // Two different mistakes, two different sentences: a misspelling
            // wants the nearest name, while a real key that this statement does
            // not take wants to be told it is real. Without the split,
            // `line … color=border` answered "未知的键 `color`，是不是 `color`？"
            // -- the hint pointing at the word itself.
            let msg = if KEY_NAMES.contains(&k.name.as_str()) {
                format!("键 `{}` 不能用在这条语句上", k.name)
            } else {
                let hint = nearest(&k.name, &KEY_NAMES)
                    .map(|n| format!("，是不是 `{n}`？"))
                    .unwrap_or_default();
                format!("未知的键 `{}`{}", k.name, hint)
            };
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg,
            });
        }
    }

    fn push(&mut self, item: Item) {
        if let Some(b) = item_bounds(&item) {
            match &mut self.bounds {
                Some(acc) => {
                    acc.include(b.min);
                    acc.include(b.max);
                }
                None => self.bounds = Some(b),
            }
        }
        self.items.push(item);
    }
}

fn item_bounds(item: &Item) -> Option<Bounds> {
    match item {
        Item::Line { pts, style, .. } => {
            let pad = style.width * 0.5;
            let mut b = Bounds::point(pts.first().copied().unwrap_or(P::new(0.0, 0.0)));
            for p in pts {
                b.include(*p);
            }
            b.min = P::new(b.min.x - pad, b.min.y - pad);
            b.max = P::new(b.max.x + pad, b.max.y + pad);
            Some(b)
        }
        Item::Curve {
            p0,
            c1,
            c2,
            p3,
            style,
        } => {
            let mut b = Bounds::point(*p0);
            for i in 0..=16 {
                let t = i as f32 / 16.0;
                let q = bezier(*p0, *c1, *c2, *p3, t);
                b.include(q);
            }
            let pad = style.width * 0.5;
            b.min = P::new(b.min.x - pad, b.min.y - pad);
            b.max = P::new(b.max.x + pad, b.max.y + pad);
            Some(b)
        }
        Item::Arc {
            center,
            r,
            from,
            to,
            ..
        } => {
            let mut b = Bounds::point(*center);
            for i in 0..=24 {
                let a = (from + (to - from) * i as f32 / 24.0).to_radians();
                b.include(P::new(center.x + r * a.cos(), center.y + r * a.sin()));
            }
            Some(b)
        }
        Item::Wedge {
            center,
            inner,
            outer,
            from,
            to,
            ..
        } => {
            // The centre is *not* part of the shape, so it must not widen the
            // box: a wedge on the right of the origin has its left edge at
            // `inner`, not at 0.
            let at = |degrees: f32, r: f32| {
                let a = degrees.to_radians();
                P::new(center.x + r * a.cos(), center.y + r * a.sin())
            };
            let mut b = Bounds::point(at(*from, *inner));
            for i in 0..=24 {
                let degrees = from + (to - from) * i as f32 / 24.0;
                for r in [inner, outer] {
                    b.include(at(degrees, *r));
                }
            }
            Some(b)
        }
        Item::Rect { min, max, .. } => Some(Bounds {
            min: *min,
            max: *max,
        }),
        Item::Circle { center, r, .. } => Some(Bounds {
            min: P::new(center.x - r, center.y - r),
            max: P::new(center.x + r, center.y + r),
        }),
        Item::Text {
            pos,
            anchor,
            text,
            size,
            face,
            rotate,
            ..
        } => {
            let w = face.width(text, *size);
            let (x0, x1) = anchor_span(pos.x, w, *anchor);
            // The em box, not the ink: a figure reserves room for the font,
            // which leaves a little air above a Latin capital and none above
            // an ideograph.
            let b = Bounds {
                min: P::new(x0, pos.y - face.descent() * size),
                max: P::new(x1, pos.y + face.ascent() * size),
            };
            Some(turned(b, *rotate))
        }
        Item::Math {
            pos,
            anchor,
            metrics,
            ..
        } => {
            let (x0, x1) = anchor_span(pos.x, metrics.width, *anchor);
            Some(Bounds {
                min: P::new(x0, pos.y - metrics.descent),
                max: P::new(x1, pos.y + metrics.ascent),
            })
        }
        Item::Point { pos, dot: true, .. } => Some(Bounds {
            min: P::new(pos.x - 2.0, pos.y - 2.0),
            max: P::new(pos.x + 2.0, pos.y + 2.0),
        }),
        Item::Point { .. } => None,
    }
}

fn anchor_span(x: f32, w: f32, anchor: Anchor) -> (f32, f32) {
    match anchor {
        Anchor::West => (x, x + w),
        Anchor::Center => (x - w * 0.5, x + w * 0.5),
        Anchor::East => (x - w, x),
    }
}

/// The box a turned run covers: its four corners swung about its own middle.
///
/// A run turns in place (`rotate=` pivots on the middle of the box), so the box
/// is the same box, seen at an angle. The box a reader can draw a frame around
/// is the axis-aligned one that holds it.
fn turned(b: Bounds, degrees: f32) -> Bounds {
    if degrees == 0.0 {
        return b;
    }
    let middle = P::new((b.min.x + b.max.x) * 0.5, (b.min.y + b.max.y) * 0.5);
    let (sin, cos) = degrees.to_radians().sin_cos();
    let at = |p: P| {
        let (dx, dy) = (p.x - middle.x, p.y - middle.y);
        P::new(
            middle.x + dx * cos - dy * sin,
            middle.y + dx * sin + dy * cos,
        )
    };
    let mut out = Bounds::point(at(b.min));
    for corner in [
        P::new(b.min.x, b.max.y),
        P::new(b.max.x, b.min.y),
        P::new(b.max.x, b.max.y),
    ] {
        out.include(at(corner));
    }
    out
}

fn bezier(p0: P, c1: P, c2: P, p3: P, t: f32) -> P {
    let u = 1.0 - t;
    let a = u * u * u;
    let b = 3.0 * u * u * t;
    let c = 3.0 * u * t * t;
    let d = t * t * t;
    P::new(
        a * p0.x + b * c1.x + c * c2.x + d * p3.x,
        a * p0.y + b * c1.y + c * c2.y + d * p3.y,
    )
}

/// Moves one of the items a sub-layout produced into the statement's frame.
///
/// `tree` only emits lines and text; anything else would mean a sub-layout grew
/// a new kind of output without this function being told, so it is passed
/// through untouched rather than silently mangled.
fn mapped(item: Item, xf: Xf) -> Item {
    match item {
        Item::Line { pts, closed, style } => Item::Line {
            pts: pts.into_iter().map(|p| xf.apply(p)).collect(),
            closed,
            style,
        },
        Item::Text {
            pos,
            anchor,
            text,
            size,
            color,
            face,
            rotate,
        } => Item::Text {
            pos: xf.apply(pos),
            anchor,
            text,
            size: size * xf.s,
            color,
            face,
            rotate: rotate + xf.degrees(),
        },
        other => other,
    }
}

/// Every key the language accepts, for the "did you mean" hint.
pub const KEY_NAMES: [&str; 24] = [
    "stroke", "fill", "width", "dash", "arrow", "cap", "opacity", "anchor", "valign",
    "size", "color", "mono", "name", "style", "at", "rotate", "scale", "radius", "gap",
    "depth", "mode", "support", "inline", "display",
];

struct Keys {
    items: Vec<Key>,
}

/// Which part of a line of text its point names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum VAlign {
    /// The baseline. Default, and what a point on a page usually means.
    Base,
    /// The middle of the line box: what a row of a table means.
    Middle,
    /// The top of the ascent.
    Top,
    /// The bottom of the descent.
    Bottom,
}

impl VAlign {
    /// How far the baseline sits from the named edge, in pixels, upwards.
    fn shift(self, face: Face, size: f32) -> f32 {
        match self {
            VAlign::Base => 0.0,
            VAlign::Middle => -face.half() * size,
            VAlign::Top => -face.ascent() * size,
            VAlign::Bottom => face.descent() * size,
        }
    }
}

impl Keys {
    fn new(items: Vec<Key>) -> Self {
        Self { items }
    }

    fn first_line(&self) -> u32 {
        self.items.first().map(|k| k.line).unwrap_or(1)
    }

    /// Removes every entry with this name and returns the first, so a key can be
    /// repeated by a style without the copy showing up as "unknown key". First
    /// wins, which is what makes statement keys override a referenced style.
    /// A bare flag, e.g. `inline` in `math … inline;`.
    ///
    /// A flag written with a value (`inline=true`) is worth naming: every other
    /// key here takes `name=value`, so the habit is easy to fall into.
    fn flag(&mut self, name: &str, diags: &mut Vec<Diag>) -> bool {
        let Some(k) = self.take(name) else {
            return false;
        };
        if k.value.is_some() {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!("`{name}` 是裸标志，不写值"),
            });
        }
        true
    }

    fn take(&mut self, name: &str) -> Option<Key> {
        let mut found = None;
        self.items.retain(|k| {
            if k.name != name {
                return true;
            }
            if found.is_none() {
                found = Some(k.clone());
            }
            false
        });
        found
    }

    fn num(&mut self, name: &str, diags: &mut Vec<Diag>) -> Option<f32> {
        let k = self.take(name)?;
        match k.value {
            Some(Value::Num(n)) => Some(n as f32),
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!("键 `{name}` 要一个数"),
                });
                None
            }
        }
    }

    fn coord(&mut self, name: &str, diags: &mut Vec<Diag>) -> Option<Coord> {
        let k = self.take(name)?;
        match k.value {
            Some(Value::Coord(c)) => Some(c),
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!("键 `{name}` 要一个坐标"),
                });
                None
            }
        }
    }

    fn anchor(&mut self, diags: &mut Vec<Diag>) -> Anchor {
        let Some(k) = self.take("anchor") else {
            return Anchor::West;
        };
        match k.value {
            Some(Value::Ident(name)) => match name.as_str() {
                "w" => Anchor::West,
                "c" => Anchor::Center,
                "e" => Anchor::East,
                _ => {
                    diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: format!("`anchor={name}` 不认识，只有 `w` `c` `e`"),
                    });
                    Anchor::West
                }
            },
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`anchor=` 要 `w` `c` 或 `e`".to_string(),
                });
                Anchor::West
            }
        }
    }

    /// `valign=` for `text`: which part of the line the point names.
    ///
    /// The default is the baseline, because that is what a point on a page
    /// means; `middle` is what a row means, and a row is how a figure that
    /// lays itself out thinks.
    fn valign(&mut self, diags: &mut Vec<Diag>) -> VAlign {
        let Some(k) = self.take("valign") else {
            return VAlign::Base;
        };
        match k.value {
            Some(Value::Ident(name)) => {
                match name.as_str() {
                    "base" => VAlign::Base,
                    "middle" => VAlign::Middle,
                    "top" => VAlign::Top,
                    "bottom" => VAlign::Bottom,
                    _ => {
                        diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: format!("`valign={name}` 不认识，只有 `base` `middle` `top` `bottom`"),
                    });
                        VAlign::Base
                    }
                }
            }
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`valign=` 要 `base` `middle` `top` 或 `bottom`".to_string(),
                });
                VAlign::Base
            }
        }
    }

    fn color(&mut self, name: &str, diags: &mut Vec<Diag>) -> Option<Option<Rgba>> {
        let k = self.take(name)?;
        color_of(&k, diags)
    }

    /// `mode=` for `tree`: which axis carries the information.
    fn mode(&mut self, diags: &mut Vec<Diag>) -> crate::tree::Mode {
        use crate::tree::Mode;
        let Some(k) = self.take("mode") else {
            return Mode::Phylogram;
        };
        match k.value {
            Some(Value::Ident(name)) => match name.as_str() {
                "phylogram" => Mode::Phylogram,
                "cladogram" => Mode::Cladogram,
                _ => {
                    diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: format!(
                            "`mode={name}` 不认识，只有 `phylogram` `cladogram`"
                        ),
                    });
                    Mode::Phylogram
                }
            },
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`mode=` 要 `phylogram` 或 `cladogram`".to_string(),
                });
                Mode::Phylogram
            }
        }
    }
}

/// Splits `name@opacity` in two; a bare name carries no opacity.
fn split_alpha(name: &str) -> (&str, Option<&str>) {
    match name.split_once('@') {
        Some((base, spec)) => (base, Some(spec)),
        None => (name, None),
    }
}

fn color_of(k: &Key, diags: &mut Vec<Diag>) -> Option<Option<Rgba>> {
    match &k.value {
        Some(Value::Color(c)) => Some(Some(*c)),
        Some(Value::Ident(name)) => {
            if name == "none" {
                return Some(None);
            }
            // `gap@0.55`: the named ink at a stated opacity. The language does
            // no arithmetic on colours, so "the same ink, fainter" has to be
            // written as one literal; a figure that names its inks this way can
            // keep a state's whole palette in a `let` instead of asking the
            // scene to mix it.
            let (base, opacity) = split_alpha(name);
            let Some(c) = palette::get(base) else {
                let hint = nearest(base, &palette::NAMES)
                    .map(|n| format!("，是不是 `{n}`？"))
                    .unwrap_or_default();
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!("没有叫 `{base}` 的颜色{hint}"),
                });
                return None;
            };
            let Some(spec) = opacity else {
                return Some(Some(c));
            };
            match spec.parse::<f32>() {
                Ok(a) if (0.0..=1.0).contains(&a) => {
                    Some(Some(Rgba::with_alpha(c.r, c.g, c.b, a)))
                }
                _ => {
                    diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: format!("`@{spec}` 要是 0 到 1 之间的不透明度"),
                    });
                    None
                }
            }
        }
        _ => {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!("键 `{}` 要一个颜色", k.name),
            });
            None
        }
    }
}

fn apply_style_keys(style: &mut Style, keys: &mut Keys, diags: &mut Vec<Diag>) {
    if let Some(k) = keys.take("stroke")
        && let Some(c) = color_of(&k, diags)
    {
        style.stroke = c;
    }
    if let Some(k) = keys.take("fill")
        && let Some(c) = color_of(&k, diags)
    {
        style.fill = c;
    }
    if let Some(n) = keys.num("width", diags) {
        style.width = n;
    }
    if let Some(k) = keys.take("dash") {
        match k.value {
            Some(Value::Pair(a, b)) => style.dash = Some((a, b)),
            Some(Value::Ident(ref s)) if s == "solid" => style.dash = None,
            _ => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`dash=` 要 `段长,间隔` 或 `solid`".to_string(),
            }),
        }
    }
    if let Some(k) = keys.take("arrow") {
        style.arrow = match k.value {
            Some(Value::Ident(ref s)) => match s.as_str() {
                "start" => Arrow::Start,
                "end" => Arrow::End,
                "both" => Arrow::Both,
                "none" => Arrow::No,
                _ => {
                    diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: format!(
                            "`arrow={s}` 不认识，只有 `start` `end` `both` `none`"
                        ),
                    });
                    Arrow::No
                }
            },
            _ => Arrow::No,
        };
    }
    if let Some(k) = keys.take("cap") {
        style.cap = match k.value {
            Some(Value::Ident(ref s)) if s == "round" => Cap::Round,
            Some(Value::Ident(ref s)) if s == "butt" => Cap::Butt,
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`cap=` 要 `round` 或 `butt`".to_string(),
                });
                Cap::Butt
            }
        };
    }
    if let Some(k) = keys.take("opacity") {
        if let Some(Value::Num(n)) = k.value {
            let a = n.clamp(0.0, 1.0) as f32;
            if let Some(c) = style.stroke {
                style.stroke = Some(Rgba::with_alpha(c.r, c.g, c.b, c.a * a));
            }
            if let Some(c) = style.fill {
                style.fill = Some(Rgba::with_alpha(c.r, c.g, c.b, c.a * a));
            }
        } else {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`opacity=` 要一个 0 到 1 的数".to_string(),
            });
        }
    }
}
