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
}

/// Value on the right-hand side of `key=`.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// A number.
    Num(f32),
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
    },
    /// `curve p0 c1 c2 p3 keys;`
    Curve {
        /// The four points.
        pts: [Coord; 4],
        /// Options.
        keys: Vec<Key>,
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
    },
    /// `circle c r=… keys;`
    Circle {
        /// Centre.
        center: Coord,
        /// Radius.
        r: f32,
        /// Options.
        keys: Vec<Key>,
    },
    /// `text at "…" keys;`
    Text {
        /// Baseline point.
        at: Coord,
        /// The string.
        text: String,
        /// Options.
        keys: Vec<Key>,
    },
    /// `math at "…" keys;`
    Math {
        /// Baseline point.
        at: Coord,
        /// LaTeX source.
        latex: String,
        /// Options.
        keys: Vec<Key>,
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
    },
    /// `tree at "newick" keys;`
    Tree {
        /// Where the root sits, vertically at the middle of the tips.
        at: Coord,
        /// The tree, in Newick.
        newick: String,
        /// Options.
        keys: Vec<Key>,
    },
    /// `group [at=… rotate=… scale=…] { … }`
    Group {
        /// Options.
        keys: Vec<Key>,
        /// Body.
        body: Vec<Stmt>,
    },
    /// `style name = keys;`
    Style {
        /// Style name.
        name: String,
        /// Options.
        keys: Vec<Key>,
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
    },
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Ident(String),
    Num(f32),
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
                Tok::LParen
            }
            ')' => {
                i += 1;
                Tok::RParen
            }
            '{' => {
                i += 1;
                Tok::LBrace
            }
            '}' => {
                i += 1;
                Tok::RBrace
            }
            ',' => {
                i += 1;
                Tok::Comma
            }
            ';' => {
                i += 1;
                Tok::Semi
            }
            '=' => {
                i += 1;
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
                match text.parse::<f32>() {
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
        col += 1;
        out.push(Token {
            tok,
            line: start.0,
            col: start.1,
        });
    }
    out
}

fn parse_hex(digits: &str) -> Option<Rgba> {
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
            return Ok(Stmt::Style { name, keys });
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
            return Ok(Stmt::Layer { n: n as u32 });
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
            return Ok(Stmt::Group { keys, body });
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
                if !self.eat(&Tok::RParen) {
                    let (line, col) = self.here();
                    return Err(Diag {
                        line,
                        col,
                        msg: "名字坐标写成 `(名字)`".to_string(),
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

    fn number(&mut self) -> Result<f32, Diag> {
        match self.peek().map(|t| t.tok.clone()) {
            Some(Tok::Num(n)) => {
                self.at += 1;
                Ok(n)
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
                    Ok(Value::Pair(n, m))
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
            Ok(Stmt::Curve { pts, keys })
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
            let Some(lift) = lift else {
                return Err(bad("`bend` 要一个 `lift=`，它决定弧抬起多少".to_string()));
            };
            Ok(Stmt::Bend {
                from,
                to,
                lift,
                keys,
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
                    r = Some(*n);
                    false
                }
                ("from", Some(Value::Num(n))) => {
                    from = Some(*n);
                    false
                }
                ("to", Some(Value::Num(n))) => {
                    to = Some(*n);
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
                    inner = Some(*n);
                    false
                }
                ("outer", Some(Value::Num(n))) => {
                    outer = Some(*n);
                    false
                }
                ("from", Some(Value::Num(n))) => {
                    from = Some(*n);
                    false
                }
                ("to", Some(Value::Num(n))) => {
                    to = Some(*n);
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
                        radius = n;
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
            let Some(r) = r else {
                return Err(bad("`circle` 要一个 `r=`".to_string()));
            };
            Ok(Stmt::Circle {
                center: coords.remove(0),
                r,
                keys,
            })
        }
        "text" | "math" => {
            if coords.len() != 1 || strings.len() != 1 {
                return Err(bad(format!("`{word}` 写成 `{word} (x, y) \"…\"` 键…;")));
            }
            let at = coords.remove(0);
            let body = strings.remove(0);
            if word == "text" {
                Ok(Stmt::Text {
                    at,
                    text: body,
                    keys,
                })
            } else {
                Ok(Stmt::Math {
                    at,
                    latex: body,
                    keys,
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
            })
        }
        "group" => Ok(Stmt::Group {
            keys,
            body: Vec::new(),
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
