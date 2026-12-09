//! Tokenizer and recursive-descent parser for the figure DSL.
//!
//! The language is data, not a program: there are no variables, no loops and no
//! expressions. Every statement ends with `;`, every option is `key=value`, and
//! a coordinate is either `(x, y)` or `(name)`. See `docs/HELIXSVG.md` §2.

use crate::ir::Rgba;

/// One diagnostic, pointing at a line and column of the source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diag {
    /// 1-based line.
    pub line: u32,
    /// 1-based column, in characters.
    pub col: u32,
    /// What went wrong, and what to write instead when that is knowable.
    pub msg: String,
}

impl std::fmt::Display for Diag {
    /// `line:col  message`, with no file name — the caller knows which source it
    /// compiled and prefixes it, which keeps this usable for a string that never
    /// came from a file.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}  {}", self.line, self.col, self.msg)
    }
}

/// A coordinate as written in the source.
#[derive(Clone, Debug, PartialEq)]
pub enum Coord {
    /// Literal `(x, y)`.
    Abs(f32, f32),
    /// `(name)`, resolved once every `point` is known.
    Named(String),
    /// `(name, t)`, a point on a named path: `t` is the arc-length parameter,
    /// `0` at the start and `1` at the end (`docs/HELIXSVG.md` §3.1).
    OnPath { name: String, t: f32 },
}

/// Value on the right-hand side of `key=`.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// A number, as it was written.
    ///
    /// `f64`, because a number is not only a length: `text` prints one, and a
    /// value narrowed on the way in would round a second time on the way out —
    /// `0.045` at two places prints `0.04`, and the same reading as an `f32`
    /// prints `0.05`. Geometry narrows to `f32` where the IR needs it, once, per
    /// number, which is the only place the narrowing is visible.
    Num(f64),
    /// A bare word: colour name, key mode, style reference.
    Ident(String),
    /// A quoted string.
    Str(String),
    /// Two numbers separated by a comma.
    Pair(f32, f32),
    /// A coordinate.
    Coord(Coord),
    /// `#rrggbb` or `#rrggbbaa`.
    Color(Rgba),
}

/// A `key=value` pair, or a bare flag such as `close`.
#[derive(Clone, Debug, PartialEq)]
pub struct Key {
    /// Key name.
    pub name: String,
    /// Key value; `None` for a bare flag.
    pub value: Option<Value>,
    /// 1-based line of the key.
    pub line: u32,
    /// 1-based column of the key.
    pub col: u32,
}

/// One atom inside a statement: things are collected first, then interpreted by
/// the statement, which is what lets `line` take a variable number of points.
#[derive(Clone, Debug, PartialEq)]
pub enum Atom {
    /// A coordinate.
    Coord(Coord),
    /// A quoted string.
    Str(String),
    /// A `key=value` pair or a bare flag.
    Key(Key),
    /// A bare identifier that is not a key, such as the name in `style leaf = …`.
    Ident(String),
}

/// Statement kinds the parser produces.
#[derive(Clone, Debug, PartialEq)]
pub enum Stmt {
    /// `line p… [close] keys;`
    Line {
        /// Vertices.
        pts: Vec<Coord>,
        /// `close` flag.
        closed: bool,
        /// Remaining options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `curve p0 c1 c2 p3 keys;`
    Curve {
        /// The four points.
        pts: [Coord; 4],
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `bend a b lift=n keys;`
    Bend {
        /// Endpoints.
        from: Coord,
        /// Endpoints.
        to: Coord,
        /// Perpendicular lift of the control point.
        lift: f32,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `arc center=… r=… from=… to=… keys;`
    Arc {
        /// Centre.
        center: Coord,
        /// Radius.
        r: f32,
        /// Start angle in degrees, counter-clockwise.
        from: f32,
        /// End angle in degrees, counter-clockwise.
        to: f32,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `wedge center=… inner=… outer=… from=… to=… keys;`
    Wedge {
        /// Centre of both arcs.
        center: Coord,
        /// Inner radius.
        inner: f32,
        /// Outer radius.
        outer: f32,
        /// Start angle in degrees, counter-clockwise.
        from: f32,
        /// End angle in degrees, counter-clockwise.
        to: f32,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `rect a b keys;`
    Rect {
        /// Opposite corners.
        a: Coord,
        /// Opposite corners.
        b: Coord,
        /// Corner radius.
        radius: f32,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `circle c r=… keys;`
    Circle {
        /// Centre.
        center: Coord,
        /// Radius.
        r: f32,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `text at "…" keys;`
    Text {
        /// Baseline point.
        at: Coord,
        /// The string.
        text: String,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `math at "…" keys;`
    Math {
        /// Baseline point.
        at: Coord,
        /// LaTeX source.
        latex: String,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `point at name=… [dot] keys;`
    Point {
        /// Location.
        at: Coord,
        /// Name.
        name: String,
        /// Draw a disc there.
        dot: bool,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `tree at "newick" keys;`
    Tree {
        /// Where the root sits, vertically at the middle of the tips.
        at: Coord,
        /// The tree, in Newick.
        newick: String,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `group [at=… rotate=… scale=…] { … }`
    Group {
        /// Options.
        keys: Vec<Key>,
        /// Body.
        body: Vec<Stmt>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `style name = keys;`
    Style {
        /// Style name.
        name: String,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `layer n;`
    ///
    /// Switches the layer every following statement is drawn in. Naming a stack
    /// of marks is not the same as naming a depth: the file says *what belongs
    /// together* (the grid, the bars, the rules), the scene says *what sits in
    /// front of what* (0.2, 0.4, 0.6), because the scene is what knows the rest
    /// of the screen.
    Layer {
        /// Layer number, starting at 0 and going up by one.
        n: u32,
        /// Line the `layer` word is on, for diagnostics about it.
        line: u32,
    },
}

impl Stmt {
    /// The line the statement starts on. Carried by the statement itself, not
    /// read off its keys: a statement may have no keys at all (`text (p) "x";`)
    /// and a coordinate can still be wrong on it.
    pub fn line(&self) -> u32 {
        match self {
            Stmt::Line { line, .. }
            | Stmt::Curve { line, .. }
            | Stmt::Bend { line, .. }
            | Stmt::Arc { line, .. }
            | Stmt::Wedge { line, .. }
            | Stmt::Rect { line, .. }
            | Stmt::Circle { line, .. }
            | Stmt::Text { line, .. }
            | Stmt::Math { line, .. }
            | Stmt::Point { line, .. }
            | Stmt::Tree { line, .. }
            | Stmt::Group { line, .. }
            | Stmt::Style { line, .. }
            | Stmt::Layer { line, .. } => *line,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Ident(String),
    Num(f64),
    Str(String),
    Color(Rgba),
    LParen,
    RParen,
    LBrace,
    RBrace,
    Comma,
    Semi,
    Eq,
}

#[derive(Clone, Debug)]
struct Token {
    tok: Tok,
    line: u32,
    col: u32,
}

/// Parses a whole figure. Reports every error it can, not just the first.
pub fn parse(src: &str) -> Result<Vec<Stmt>, Vec<Diag>> {
    let mut diags = Vec::new();
    let tokens = tokenize(src, &mut diags);
    let mut parser = Parser {
        tokens,
        at: 0,
        diags,
        last_line: 1,
    };
    let mut out = Vec::new();
    loop {
        parser.skip_semi();
        match parser.peek() {
            None => break,
            Some(Token {
                tok: Tok::RBrace, ..
            }) => {
                let t = parser.bump().expect("peeked");
                parser.error(t.line, t.col, "多出来的 `}`");
                break;
            }
            Some(_) => match parser.statement() {
                Ok(stmt) => out.push(stmt),
                Err(diag) => {
                    parser.diags.push(diag);
                    parser.recover();
                }
            },
        }
    }
    if parser.diags.is_empty() {
        Ok(out)
    } else {
        Err(parser.diags)
    }
}

fn tokenize(src: &str, diags: &mut Vec<Diag>) -> Vec<Token> {
    let chars: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    let mut line = 1u32;
    let mut col = 1u32;
    while i < chars.len() {
        let c = chars[i];
        if c == '\n' {
            i += 1;
            line += 1;
            col = 1;
            continue;
        }
        if c.is_whitespace() {
            i += 1;
            col += 1;
            continue;
        }
        // `//` starts a comment. `#` is reserved for `#rrggbb` colours, so the
        // two can never be confused.
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
                col += 1;
            }
            continue;
        }
        let start = (line, col);
        let tok = match c {
            '(' => {
                i += 1;
                col += 1;
                Tok::LParen
            }
            ')' => {
                i += 1;
                col += 1;
                Tok::RParen
            }
            '{' => {
                i += 1;
                col += 1;
                Tok::LBrace
            }
            '}' => {
                i += 1;
                col += 1;
                Tok::RBrace
            }
            ',' => {
                i += 1;
                col += 1;
                Tok::Comma
            }
            ';' => {
                i += 1;
                col += 1;
                Tok::Semi
            }
            '=' => {
                i += 1;
                col += 1;
                Tok::Eq
            }
            '"' => {
                i += 1;
                col += 1;
                let mut s = String::new();
                let mut closed = false;
                while i < chars.len() {
                    let ch = chars[i];
                    if ch == '"' {
                        i += 1;
                        col += 1;
                        closed = true;
                        break;
                    }
                    if ch == '\n' {
                        line += 1;
                        col = 1;
                    } else {
                        col += 1;
                    }
                    s.push(ch);
                    i += 1;
                }
                if !closed {
                    diags.push(Diag {
                        line: start.0,
                        col: start.1,
                        msg: "字符串没有收尾的 `\"`".to_string(),
                    });
                }
                out.push(Token {
                    tok: Tok::Str(s),
                    line: start.0,
                    col: start.1,
                });
                continue;
            }
            '#' => {
                i += 1;
                col += 1;
                let mut digits = String::new();
                while i < chars.len() && chars[i].is_ascii_hexdigit() && digits.len() < 8
                {
                    digits.push(chars[i]);
                    i += 1;
                    col += 1;
                }
                match parse_hex(&digits) {
                    Some(color) => Tok::Color(color),
                    None => {
                        diags.push(Diag {
                            line: start.0,
                            col: start.1,
                            msg: "颜色要写成 `#rrggbb` 或 `#rrggbbaa`".to_string(),
                        });
                        continue;
                    }
                }
            }
            '-' | '0'..='9' => {
                let mut text = String::new();
                if c == '-' {
                    text.push('-');
                    i += 1;
                    col += 1;
                }
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    text.push(chars[i]);
                    i += 1;
                    col += 1;
                }
                match text.parse::<f64>() {
                    Ok(n) => Tok::Num(n),
                    Err(_) => {
                        diags.push(Diag {
                            line: start.0,
                            col: start.1,
                            msg: format!("`{text}` 不是一个数"),
                        });
                        continue;
                    }
                }
            }
            c if c.is_alphabetic() || c == '_' => {
                let mut text = String::new();
                while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_')
                {
                    text.push(chars[i]);
                    i += 1;
                    col += 1;
                }
                // `gap@0.55`: a palette name and an opacity, one word. A colour
                // that is only named cannot say "the same ink, fainter", and the
                // figure language does no arithmetic on colours, so the opacity
                // rides along as part of the literal. The `@` joins the word
                // only when a digit follows, so a stray `@` still reports as an
                // unknown character.
                if chars.get(i) == Some(&'@')
                    && chars.get(i + 1).is_some_and(|c| c.is_ascii_digit())
                {
                    text.push('@');
                    i += 1;
                    col += 1;
                    while i < chars.len()
                        && (chars[i].is_ascii_digit() || chars[i] == '.')
                    {
                        text.push(chars[i]);
                        i += 1;
                        col += 1;
                    }
                }
                Tok::Ident(text)
            }
            other => {
                diags.push(Diag {
                    line: start.0,
                    col: start.1,
                    msg: format!("不认识字符 `{other}`"),
                });
                i += 1;
                col += 1;
                continue;
            }
        };
        out.push(Token {
            tok,
            line: start.0,
            col: start.1,
        });
    }
    out
}

pub(crate) fn parse_hex(digits: &str) -> Option<Rgba> {
    let q = |s: &str| u8::from_str_radix(s, 16).ok();
    match digits.len() {
        6 => Some(Rgba::rgb(
            f32::from(q(&digits[0..2])?) / 255.0,
            f32::from(q(&digits[2..4])?) / 255.0,
            f32::from(q(&digits[4..6])?) / 255.0,
        )),
        8 => Some(Rgba::with_alpha(
            f32::from(q(&digits[0..2])?) / 255.0,
            f32::from(q(&digits[2..4])?) / 255.0,
            f32::from(q(&digits[4..6])?) / 255.0,
            f32::from(q(&digits[6..8])?) / 255.0,
        )),
        _ => None,
    }
}

struct Parser {
    tokens: Vec<Token>,
    at: usize,
    diags: Vec<Diag>,
    last_line: u32,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.at)
    }

    fn bump(&mut self) -> Option<Token> {
        let t = self.tokens.get(self.at).cloned();
        if t.is_some() {
            self.at += 1;
        }
        t
    }

    fn eat(&mut self, want: &Tok) -> bool {
        if self.peek().map(|t| &t.tok) == Some(want) {
            self.at += 1;
            true
        } else {
            false
        }
    }

    fn skip_semi(&mut self) {
        while self.eat(&Tok::Semi) {}
    }

    fn error(&mut self, line: u32, col: u32, msg: impl Into<String>) {
        self.diags.push(Diag {
            line,
            col,
            msg: msg.into(),
        });
    }

    /// Skips to the end of the broken statement so the rest of the file still
    /// gets parsed.
    fn recover(&mut self) {
        let mut depth = 0i32;
        while let Some(t) = self.bump() {
            match t.tok {
                Tok::Semi if depth == 0 => return,
                Tok::LBrace => depth += 1,
                Tok::RBrace => {
                    depth -= 1;
                    if depth <= 0 {
                        return;
                    }
                }
                _ => {}
            }
        }
    }

    fn here(&self) -> (u32, u32) {
        self.peek()
            .map(|t| (t.line, t.col))
            .unwrap_or((self.last_line, 1))
    }

    fn statement(&mut self) -> Result<Stmt, Diag> {
        let (line, col) = self.here();
        let Some(tok) = self.bump() else {
            return Err(Diag {
                line,
                col,
                msg: "语句没有写完".to_string(),
            });
        };
        self.last_line = tok.line;
        let Tok::Ident(word) = tok.tok else {
            return Err(Diag {
                line: tok.line,
                col: tok.col,
                msg: "一条语句要以语句名开头，比如 `line` 或 `text`".to_string(),
            });
        };
        if word == "style" {
            let Some(t) = self.bump() else {
                return Err(Diag {
                    line: tok.line,
                    col: tok.col,
                    msg: "`style` 后面要一个名字".to_string(),
                });
            };
            let Tok::Ident(name) = t.tok else {
                return Err(Diag {
                    line: t.line,
                    col: t.col,
                    msg: "`style` 后面要一个名字".to_string(),
                });
            };
            if !self.eat(&Tok::Eq) {
                let (line, col) = self.here();
                return Err(Diag {
                    line,
                    col,
                    msg: "`style` 写成 `style 名字 = 键…;`".to_string(),
                });
            }
            let mut keys = Vec::new();
            for atom in self.atoms()? {
                match atom {
                    Atom::Key(k) => keys.push(k),
                    _ => {
                        return Err(Diag {
                            line: tok.line,
                            col: tok.col,
                            msg: "`style` 写成 `style 名字 = 键…;`".to_string(),
                        });
                    }
                }
            }
            return Ok(Stmt::Style { name, keys, line });
        }
        if word == "layer" {
            let Some(t) = self.bump() else {
                let (line, col) = self.here();
                return Err(Diag {
                    line,
                    col,
                    msg: "`layer` 后面要一个层号，从 0 起一个一个加".to_string(),
                });
            };
            let Tok::Num(n) = t.tok else {
                return Err(Diag {
                    line: t.line,
                    col: t.col,
                    msg: "`layer` 后面要一个整数层号，比如 `layer 1;`".to_string(),
                });
            };
            if n < 0.0 || n.fract() != 0.0 {
                return Err(Diag {
                    line: t.line,
                    col: t.col,
                    msg: "层号是非负整数：`layer 0;`、`layer 1;`".to_string(),
                });
            }
            return Ok(Stmt::Layer {
                n: n as u32,
                line: tok.line,
            });
        }
        let atoms = self.atoms()?;
        if word == "group" {
            let mut keys = Vec::new();
            for atom in atoms {
                match atom {
                    Atom::Key(k) => keys.push(k),
                    _ => {
                        return Err(Diag {
                            line: tok.line,
                            col: tok.col,
                            msg: "`group` 后面只接 `at=` `rotate=` `scale=` 和 `{`"
                                .to_string(),
                        });
                    }
                }
            }
            if !self.eat(&Tok::LBrace) {
                let (line, col) = self.here();
                return Err(Diag {
                    line,
                    col,
                    msg: "`group` 后面要有 `{ … }`".to_string(),
                });
            }
            let body = self.block()?;
            return Ok(Stmt::Group { keys, body, line });
        }
        build_stmt(&word, atoms, tok.line, tok.col)
    }

    /// Parses statements until the matching `}`, consuming it.
    fn block(&mut self) -> Result<Vec<Stmt>, Diag> {
        let mut out = Vec::new();
        loop {
            self.skip_semi();
            match self.peek().map(|t| t.tok.clone()) {
                None => {
                    return Err(Diag {
                        line: self.last_line,
                        col: 1,
                        msg: "`{` 没有收尾的 `}`".to_string(),
                    });
                }
                Some(Tok::RBrace) => {
                    self.at += 1;
                    return Ok(out);
                }
                Some(_) => match self.statement() {
                    Ok(stmt) => out.push(stmt),
                    Err(diag) => {
                        self.diags.push(diag);
                        self.recover();
                    }
                },
            }
        }
    }

    /// Collects atoms until `;` (consumed) or `{` (not consumed).
    fn atoms(&mut self) -> Result<Vec<Atom>, Diag> {
        let mut out = Vec::new();
        loop {
            let Some(here) = self.peek().map(|t| (t.tok.clone(), t.line, t.col)) else {
                return Err(Diag {
                    line: self.last_line,
                    col: 1,
                    msg: "语句少一个 `;`".to_string(),
                });
            };
            let (tok, line, col) = here;
            match tok {
                Tok::Semi => {
                    self.at += 1;
                    return Ok(out);
                }
                Tok::LBrace | Tok::RBrace => return Ok(out),
                Tok::LParen => out.push(Atom::Coord(self.coord()?)),
                Tok::Str(s) => {
                    self.at += 1;
                    out.push(Atom::Str(s));
                }
                Tok::Color(c) => {
                    self.at += 1;
                    out.push(Atom::Key(Key {
                        name: "__color".to_string(),
                        value: Some(Value::Color(c)),
                        line,
                        col,
                    }));
                }
                Tok::Num(n) => {
                    self.at += 1;
                    out.push(Atom::Key(Key {
                        name: "__num".to_string(),
                        value: Some(Value::Num(n)),
                        line,
                        col,
                    }));
                }
                Tok::Eq => {
                    return Err(Diag {
                        line,
                        col,
                        msg: "这里不该有 `=`".to_string(),
                    });
                }
                Tok::Ident(name) => {
                    self.at += 1;
                    if self.eat(&Tok::Eq) {
                        let value = self.value()?;
                        out.push(Atom::Key(Key {
                            name,
                            value: Some(value),
                            line,
                            col,
                        }));
                    } else if matches!(self.peek().map(|t| &t.tok), Some(Tok::LBrace)) {
                        // `group … {` — the body follows, the word is the key.
                        out.push(Atom::Ident(name));
                    } else {
                        out.push(Atom::Key(Key {
                            name,
                            value: None,
                            line,
                            col,
                        }));
                    }
                }
                Tok::Comma => {
                    return Err(Diag {
                        line,
                        col,
                        msg: "语句里的键不用逗号分隔，用空格".to_string(),
                    });
                }
                Tok::RParen => {
                    return Err(Diag {
                        line,
                        col,
                        msg: "多出来的 `)`".to_string(),
                    });
                }
            }
        }
    }

    fn coord(&mut self) -> Result<Coord, Diag> {
        let Some(open) = self.bump() else {
            return Err(Diag {
                line: self.last_line,
                col: 1,
                msg: "缺一个坐标".to_string(),
            });
        };
        if open.tok != Tok::LParen {
            return Err(Diag {
                line: open.line,
                col: open.col,
                msg: "这里要一个坐标 `(x, y)`".to_string(),
            });
        }
        match self.peek().map(|t| t.tok.clone()) {
            Some(Tok::Ident(name)) => {
                self.at += 1;
                if self.eat(&Tok::Comma) {
                    // A point on the path that name belongs to.
                    let t = self.number()?;
                    if !self.eat(&Tok::RParen) {
                        let (line, col) = self.here();
                        return Err(Diag {
                            line,
                            col,
                            msg: "路径上的点写成 `(名字, t)`，`t` 在 0 与 1 之间"
                                .to_string(),
                        });
                    }
                    return Ok(Coord::OnPath { name, t });
                }
                if !self.eat(&Tok::RParen) {
                    let (line, col) = self.here();
                    return Err(Diag {
                        line,
                        col,
                        msg: "名字坐标写成 `(名字)`，路径上的点写成 `(名字, t)`"
                            .to_string(),
                    });
                }
                Ok(Coord::Named(name))
            }
            _ => {
                let x = self.number()?;
                if !self.eat(&Tok::Comma) {
                    let (line, col) = self.here();
                    return Err(Diag {
                        line,
                        col,
                        msg: "坐标写成 `(x, y)`，两个数之间要有逗号".to_string(),
                    });
                }
                let y = self.number()?;
                if !self.eat(&Tok::RParen) {
                    let (line, col) = self.here();
                    return Err(Diag {
                        line,
                        col,
                        msg: "坐标少了收尾的 `)`".to_string(),
                    });
                }
                Ok(Coord::Abs(x, y))
            }
        }
    }

    /// A number where the drawing wants one: a length or a coordinate, which the
    /// IR holds as `f32`.
    fn number(&mut self) -> Result<f32, Diag> {
        match self.peek().map(|t| t.tok.clone()) {
            Some(Tok::Num(n)) => {
                self.at += 1;
                Ok(n as f32)
            }
            _ => {
                let (line, col) = self.here();
                Err(Diag {
                    line,
                    col,
                    msg: "这里要一个数".to_string(),
                })
            }
        }
    }

    fn value(&mut self) -> Result<Value, Diag> {
        match self.peek().map(|t| t.tok.clone()) {
            Some(Tok::LParen) => Ok(Value::Coord(self.coord()?)),
            Some(Tok::Color(c)) => {
                self.at += 1;
                Ok(Value::Color(c))
            }
            Some(Tok::Str(s)) => {
                self.at += 1;
                Ok(Value::Str(s))
            }
            Some(Tok::Num(n)) => {
                self.at += 1;
                if self.eat(&Tok::Comma) {
                    let m = self.number()?;
                    Ok(Value::Pair(n as f32, m))
                } else {
                    Ok(Value::Num(n))
                }
            }
            Some(Tok::Ident(name)) => {
                self.at += 1;
                Ok(Value::Ident(name))
            }
            _ => {
                let (line, col) = self.here();
                Err(Diag {
                    line,
                    col,
                    msg: "`=` 后面要有一个值".to_string(),
                })
            }
        }
    }
}

/// The number a `text` statement prints, already written the way it says.
///
/// A label is often a measurement or an index — a locus's frequency, a signed
/// contribution, a row named `L01` — and spelling it into a string first would
/// make the *scene* the one that knows how many places the drawing shows. So the
/// text slot takes a bare number and the statement states its form, all four
/// keys consumed here:
///
/// - `decimals=` places after the point, two by default — the same default a
///   sentence's `{name}` has, so a label and the prose beside it agree; trailing
///   zeros go, because a width is what the number meant (`0.40` is `0.4`);
/// - `fixed=` the same, except the places stay. A dial reads `0.00` and not `0.0`
///   — a column of readings that drop a zero per row is a column of different
///   widths — so the statement says so instead of the scene printing it. It is
///   also a sentence's `{name:.2}`;
/// - `pad=` digits in front, so `pad=2` writes `01`;
/// - `prefix=` what goes before the number, such as `"+"` or a row's letter;
/// - `format=` one of `p` / `sci` / `si` / `bases` / `plain` / `num` / `signed` /
///   `bits` / `score` / `tally` (`vars::FORMATS`), for a number that belongs to a
///   quantity rather than to a width. It decides the places itself, so
///   `decimals=` beside it is an error rather than a tie.
///
/// The four keys are consumed even when the value turns out to be a string: one
/// row can be blank until its number is known, and the statement that prints it
/// is the same statement every row.
fn printed_number(keys: &mut Vec<Key>) -> Result<Option<String>, String> {
    let mut digits = 2;
    let mut written = false;
    let mut fixed: Option<usize> = None;
    let mut pad = 0;
    let mut prefix = String::new();
    let mut form: Option<String> = None;
    keys.retain(|k| match (&k.name[..], &k.value) {
        ("decimals", Some(Value::Num(n))) => {
            digits = n.max(0.0) as usize;
            written = true;
            false
        }
        ("fixed", Some(Value::Num(n))) => {
            fixed = Some(n.max(0.0) as usize);
            false
        }
        ("pad", Some(Value::Num(n))) => {
            pad = n.max(0.0) as usize;
            false
        }
        ("prefix", Some(Value::Str(s))) => {
            prefix.clone_from(s);
            false
        }
        ("format", Some(Value::Ident(name))) => {
            form = Some(name.clone());
            false
        }
        _ => true,
    });
    if let Some(name) = &form {
        if !crate::vars::FORMATS.split('/').any(|known| known == name) {
            return Err(format!(
                "没有叫 `{name}` 的印法，只有 {}（写在 `format=` 后面）",
                crate::vars::FORMATS
            ));
        }
        if written || fixed.is_some() {
            return Err(
                "`format=` 自己定小数位，不能再写 `decimals=` / `fixed=`".to_owned()
            );
        }
    }
    if written && fixed.is_some() {
        return Err("`decimals=` 与 `fixed=` 说的是同一件事，写一个".to_owned());
    }
    let Some(at) = keys.iter().position(|k| k.name == "__num") else {
        return Ok(None);
    };
    let Some(Value::Num(value)) = keys.remove(at).value else {
        return Ok(None);
    };
    let mut text = match (&form, fixed) {
        (Some(name), _) => crate::vars::printed(value, name),
        (None, Some(digits)) => crate::vars::placed(value, digits),
        (None, None) => crate::vars::spell(value, digits),
    };
    if pad > 0 {
        let (whole, tail) = match text.split_once('.') {
            Some((whole, tail)) => (whole.to_owned(), format!(".{tail}")),
            None => (text.clone(), String::new()),
        };
        // The zeros go inside the sign: `-1` at `pad=3` is `-001`, not `00-1`.
        let (sign, body) = match whole.strip_prefix('-') {
            Some(body) => ("-", body),
            None => ("", whole.as_str()),
        };
        let zeros = pad.saturating_sub(body.chars().count());
        text = format!("{sign}{}{body}{tail}", "0".repeat(zeros));
    }
    Ok(Some(format!("{prefix}{text}")))
}

fn build_stmt(word: &str, atoms: Vec<Atom>, line: u32, col: u32) -> Result<Stmt, Diag> {
    let mut coords = Vec::new();
    let mut strings = Vec::new();
    let mut keys = Vec::new();
    for atom in atoms {
        match atom {
            Atom::Coord(c) => coords.push(c),
            Atom::Str(s) => strings.push(s),
            Atom::Key(k) => keys.push(k),
            Atom::Ident(_) => {}
        }
    }
    let bad = |msg: String| Diag { line, col, msg };
    match word {
        "line" => {
            if coords.len() < 2 {
                return Err(bad(format!(
                    "`line` 至少需要两个坐标，这里只有 {} 个",
                    coords.len()
                )));
            }
            let closed = keys.iter().any(|k| k.name == "close" && k.value.is_none());
            keys.retain(|k| !(k.name == "close" && k.value.is_none()));
            Ok(Stmt::Line {
                pts: coords,
                closed,
                keys,
                line,
            })
        }
        "curve" => {
            if coords.len() != 4 {
                return Err(bad(format!(
                    "`curve` 要四个坐标（起点、两个控制点、终点），这里给了 {} 个",
                    coords.len()
                )));
            }
            let mut it = coords.into_iter();
            let pts = [
                it.next().expect("four"),
                it.next().expect("four"),
                it.next().expect("four"),
                it.next().expect("four"),
            ];
            Ok(Stmt::Curve { pts, keys, line })
        }
        "bend" => {
            if coords.len() != 2 {
                return Err(bad(format!(
                    "`bend` 要两个坐标（起点、终点），这里给了 {} 个",
                    coords.len()
                )));
            }
            let mut it = coords.into_iter();
            let from = it.next().expect("two");
            let to = it.next().expect("two");
            let mut lift = None;
            keys.retain(|k| {
                if k.name == "lift" {
                    if let Some(Value::Num(n)) = k.value {
                        lift = Some(n);
                    }
                    false
                } else {
                    true
                }
            });
            let Some(lift) = lift.map(|n| n as f32) else {
                return Err(bad("`bend` 要一个 `lift=`，它决定弧抬起多少".to_string()));
            };
            Ok(Stmt::Bend {
                from,
                to,
                lift,
                keys,
                line,
            })
        }
        "arc" => {
            let mut center = None;
            let mut r = None;
            let mut from = None;
            let mut to = None;
            keys.retain(|k| match (k.name.as_str(), &k.value) {
                ("center", Some(Value::Coord(c))) => {
                    center = Some(c.clone());
                    false
                }
                ("r", Some(Value::Num(n))) => {
                    r = Some(*n as f32);
                    false
                }
                ("from", Some(Value::Num(n))) => {
                    from = Some(*n as f32);
                    false
                }
                ("to", Some(Value::Num(n))) => {
                    to = Some(*n as f32);
                    false
                }
                _ => true,
            });
            let (Some(center), Some(r), Some(from), Some(to)) = (center, r, from, to)
            else {
                return Err(bad(
                    "`arc` 要 `center=` `r=` `from=` `to=` 四个都写".to_string()
                ));
            };
            Ok(Stmt::Arc {
                center,
                r,
                from,
                to,
                keys,
                line,
            })
        }
        "wedge" => {
            let mut center = None;
            let mut inner = None;
            let mut outer = None;
            let mut from = None;
            let mut to = None;
            keys.retain(|k| match (k.name.as_str(), &k.value) {
                ("center", Some(Value::Coord(c))) => {
                    center = Some(c.clone());
                    false
                }
                ("inner", Some(Value::Num(n))) => {
                    inner = Some(*n as f32);
                    false
                }
                ("outer", Some(Value::Num(n))) => {
                    outer = Some(*n as f32);
                    false
                }
                ("from", Some(Value::Num(n))) => {
                    from = Some(*n as f32);
                    false
                }
                ("to", Some(Value::Num(n))) => {
                    to = Some(*n as f32);
                    false
                }
                _ => true,
            });
            let (Some(center), Some(inner), Some(outer), Some(from), Some(to)) =
                (center, inner, outer, from, to)
            else {
                return Err(bad(
                    "`wedge` 要 `center=` `inner=` `outer=` `from=` `to=` 五个都写"
                        .to_string(),
                ));
            };
            if inner >= outer {
                return Err(bad(format!(
                    "`wedge` 的 `inner=` 要小于 `outer=`，这里 {inner} ≥ {outer}"
                )));
            }
            Ok(Stmt::Wedge {
                center,
                inner,
                outer,
                from,
                to,
                keys,
                line,
            })
        }
        "rect" => {
            if coords.len() != 2 {
                return Err(bad(format!(
                    "`rect` 要两个角坐标，这里给了 {} 个",
                    coords.len()
                )));
            }
            let mut radius = 0.0;
            keys.retain(|k| {
                if k.name == "radius" {
                    if let Some(Value::Num(n)) = k.value {
                        radius = n as f32;
                    }
                    false
                } else {
                    true
                }
            });
            let mut it = coords.into_iter();
            Ok(Stmt::Rect {
                a: it.next().expect("two"),
                b: it.next().expect("two"),
                radius,
                keys,
                line,
            })
        }
        "circle" => {
            if coords.len() != 1 {
                return Err(bad("`circle` 要一个圆心坐标".to_string()));
            }
            let mut r = None;
            keys.retain(|k| {
                if k.name == "r" {
                    if let Some(Value::Num(n)) = k.value {
                        r = Some(n);
                    }
                    false
                } else {
                    true
                }
            });
            let Some(r) = r.map(|n| n as f32) else {
                return Err(bad("`circle` 要一个 `r=`".to_string()));
            };
            Ok(Stmt::Circle {
                center: coords.remove(0),
                r,
                keys,
                line,
            })
        }
        "text" | "math" => {
            // A label is often a measurement rather than a sentence, and a row
            // can be one on this tick and the other on the next: `text` takes a
            // number as well as a string, and this statement says how the number
            // is written. A string prints as it stands.
            let body = match (strings.len(), printed_number(&mut keys)) {
                (_, Err(msg)) => return Err(bad(msg)),
                (1, Ok(None)) => strings.remove(0),
                (0, Ok(Some(number))) => number,
                _ => {
                    return Err(bad(format!(
                        "`{word}` 写成 `{word} (x, y) \"…\"` 键…;"
                    )));
                }
            };
            if coords.len() != 1 {
                return Err(bad(format!("`{word}` 写成 `{word} (x, y) \"…\"` 键…;")));
            }
            let at = coords.remove(0);
            // A run has no `opacity`. It would be accepted as a style key and
            // then dropped — the sentence compiles, the picture does not change,
            // and the author is left looking at a line that should be gone. Two
            // things already say what this was meant to say: a faint line puts
            // the alpha on its colour (`text_dim@0.4`), and a line that should
            // not be there at all is an empty string (zero wide).
            if keys.iter().any(|key| key.name == "opacity") {
                return Err(bad(
                    "文字没有 `opacity=`：淡写在颜色上（`color=text_dim@0.4`），不出现就交空串"
                        .to_string(),
                ));
            }
            if word == "text" {
                Ok(Stmt::Text {
                    at,
                    text: body,
                    keys,
                    line,
                })
            } else {
                Ok(Stmt::Math {
                    at,
                    latex: body,
                    keys,
                    line,
                })
            }
        }
        "tree" => {
            if coords.len() != 1 || strings.len() != 1 {
                return Err(bad(
                    "`tree` 写成 `tree (x, y) \"((A,B),C);\"` 键…;".to_string()
                ));
            }
            Ok(Stmt::Tree {
                at: coords.remove(0),
                newick: strings.remove(0),
                keys,
                line,
            })
        }
        "point" => {
            if coords.len() != 1 {
                return Err(bad("`point` 要一个坐标".to_string()));
            }
            let mut name = None;
            let mut dot = false;
            keys.retain(|k| match (k.name.as_str(), &k.value) {
                ("name", Some(Value::Ident(n))) => {
                    name = Some(n.clone());
                    false
                }
                ("dot", None) => {
                    dot = true;
                    false
                }
                _ => true,
            });
            let Some(name) = name else {
                return Err(bad("`point` 要一个 `name=`".to_string()));
            };
            Ok(Stmt::Point {
                at: coords.remove(0),
                name,
                dot,
                keys,
                line,
            })
        }
        "group" => Ok(Stmt::Group {
            keys,
            body: Vec::new(),
            line,
        }),
        other => Err(bad(format!(
            "不认识的语句 `{other}`{}",
            nearest_suffix(other, &STATEMENTS)
        ))),
    }
}

/// Statement names, for the "did you mean" hint.
pub const STATEMENTS: [&str; 14] = [
    "line", "curve", "bend", "arc", "wedge", "rect", "circle", "text", "math", "point",
    "tree", "group", "style", "layer",
];

fn nearest_suffix(word: &str, candidates: &[&str]) -> String {
    nearest(word, candidates)
        .map(|c| format!("，是不是 `{c}`？"))
        .unwrap_or_default()
}

/// Closest candidate within edit distance 2.
pub fn nearest<'a>(word: &str, candidates: &[&'a str]) -> Option<&'a str> {
    let mut best: Option<(usize, &str)> = None;
    for c in candidates {
        let d = edit_distance(word, c);
        if d <= 2 && best.is_none_or(|(bd, _)| d < bd) {
            best = Some((d, c));
        }
    }
    best.map(|(_, c)| c)
}

fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut cur = vec![0; b.len() + 1];
    for i in 1..=a.len() {
        cur[0] = i;
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[b.len()]
}
