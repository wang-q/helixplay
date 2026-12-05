//! Variables: `$name` in a figure source, filled from the caller.
//!
//! A figure that a scene draws is not a picture, it is a picture *of some
//! numbers*. The scene knows them — where the plot's axis stands, how tall the
//! window is, what this language calls the axis — and the drawing should not
//! have to be rewritten to take them. So the language has one binding form:
//!
//! ```text
//! text ($tick_x, $tick_line) "16" mono anchor=c;
//! ```
//!
//! `$name` is resolved **before parsing**, by substituting the literal the
//! caller gave. That is the whole mechanism, and it is deliberately the
//! smallest one that works: a variable is a *name for a literal*, not an
//! expression, so the language keeps its promise of being data rather than a
//! program (no arithmetic, no loops — see `docs/HELIXSVG.md` §2).
//!
//! A `$` inside a quoted string is text, not a variable: `"$10"` is a price.
//! A `$` in a comment is a comment. Both are the same rule — the substitution
//! works on the source the parser would read, so anything the parser treats
//! literally stays literal.
//!
//! # A column of numbers, not one number
//!
//! A bar chart is one mark per datum, and a scene should not have to write that
//! loop in Rust — a chart with twenty-eight bars would be twenty-eight variables
//! or twenty-eight statements, neither of which is a drawing. So a variable may
//! hold a **run**: a list of numbers, of points, or of strings. A statement that
//! mentions a run is repeated once per element, with the run's element *i* in
//! the *i*-th copy and every scalar left alone:
//!
//! ```text
//! rect $bar_a $bar_b fill=$bar_fill;      // 28 bars from three runs
//! ```
//!
//! Two runs in one statement must be the same length — that is the only rule,
//! and a mismatch is reported rather than padded or cycled. The mechanism is
//! scalar extension, the same one APL, numpy and Vega-Lite use: a mark plus a
//! column of data, not a loop in the middle of a picture.
//!
//! Line numbers survive substitution, which is what keeps a diagnostic
//! pointing at the line the author wrote. An expanded statement keeps its own
//! line too: the copies are separated by `;` on that line, not stacked onto new
//! ones.

use std::collections::BTreeMap;

use crate::parse::{Diag, nearest};

/// One value a figure may be given.
#[derive(Clone, Debug, PartialEq)]
pub enum Var {
    /// A number: a coordinate component, a radius, a size.
    Num(f32),
    /// A point, written into a coordinate slot as `(x, y)`.
    Point(f32, f32),
    /// A run of text, written into a string slot already quoted.
    Text(String),
    /// A bare word: a colour name, `mono`, `solid` — anything that goes where
    /// the language writes an identifier rather than a string.
    Word(String),
    /// A run of numbers, one per copy of the statement.
    Nums(Vec<f32>),
    /// A run of points, one per copy of the statement.
    Points(Vec<(f32, f32)>),
    /// A run of strings, one per copy of the statement.
    Texts(Vec<String>),
    /// A run of bare words, one per copy of the statement.
    Words(Vec<String>),
}

/// The values a figure is compiled against, by name.
pub type Vars = BTreeMap<String, Var>;

/// Expands every `$name` in `src`, leaving strings and comments alone.
///
/// Reports every problem it meets rather than stopping at the first: a scene
/// that forgot two variables should hear about both in one run, and a scene
/// whose two runs disagree about their length should hear about that too.
pub fn substitute(src: &str, vars: &Vars) -> Result<String, Vec<Diag>> {
    let mut out = String::with_capacity(src.len() + 64);
    let mut diags = Vec::new();
    for seg in split(src) {
        match expand(&seg, vars) {
            Ok(text) => out.push_str(&text),
            Err(mut found) => diags.append(&mut found),
        }
    }
    if diags.is_empty() {
        Ok(out)
    } else {
        Err(diags)
    }
}

/// One statement of the source, with where it starts.
///
/// The `;` stays in the text: a segment is the unit the parser will read, and
/// keeping the terminator is what lets an expansion put copies back together.
struct Seg {
    line: u32,
    col: u32,
    text: String,
}

/// Cuts the source into statements, ignoring `;` inside strings and comments.
fn split(src: &str) -> Vec<Seg> {
    let chars: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut text = String::new();
    let mut line = 1u32;
    let mut col = 1u32;
    let mut start = (1u32, 1u32);
    let mut i = 0;
    let mut began = false;
    while i < chars.len() {
        let c = chars[i];
        if !began {
            start = (line, col);
            began = true;
        }
        if c == '\n' {
            text.push(c);
            line += 1;
            col = 1;
            i += 1;
            continue;
        }
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                text.push(chars[i]);
                i += 1;
                col += 1;
            }
            continue;
        }
        if c == '"' {
            text.push(c);
            i += 1;
            col += 1;
            while i < chars.len() {
                let ch = chars[i];
                text.push(ch);
                i += 1;
                if ch == '\n' {
                    line += 1;
                    col = 1;
                } else {
                    col += 1;
                }
                if ch == '"' {
                    break;
                }
            }
            continue;
        }
        text.push(c);
        i += 1;
        col += 1;
        if c == ';' {
            out.push(Seg {
                line: start.0,
                col: start.1,
                text: std::mem::take(&mut text),
            });
            began = false;
        }
    }
    // Whatever is left after the last `;` is still text the parser reads:
    // trailing blank lines included, which is why this is not trimmed.
    if began {
        out.push(Seg {
            line: start.0,
            col: start.1,
            text,
        });
    }
    out
}

/// Expands one statement: once when it only mentions scalars, once per element
/// when it mentions a run.
fn expand(seg: &Seg, vars: &Vars) -> Result<String, Vec<Diag>> {
    let refs = scan(&seg.text, seg.line, seg.col);
    if refs.is_empty() {
        // No name to bind, but there may still be a `$` with no name after it,
        // which the reporting pass has to see.
        return if seg.text.contains('$') {
            render(&seg.text, seg.line, seg.col, vars, None)
        } else {
            Ok(seg.text.clone())
        };
    }

    let mut diags = Vec::new();
    let mut count: Option<usize> = None;
    for (line, col, name) in &refs {
        match vars.get(name.as_str()) {
            None => {
                let hint = nearest(name, &names(vars))
                    .map(|n| format!("，是不是 `${n}`？"))
                    .unwrap_or_default();
                diags.push(Diag {
                    line: *line,
                    col: *col,
                    msg: format!("没有给 `$` 变量 `{name}` 定值{hint}"),
                });
            }
            Some(value) => {
                let len = value.run_len();
                match (len, count) {
                    (None, _) => {}
                    (Some(n), None) => count = Some(n),
                    (Some(n), Some(seen)) if n != seen => diags.push(Diag {
                        line: *line,
                        col: *col,
                        msg: format!(
                            "`${name}` 有 {n} 项，上一条序列有 {seen} 项；一条语句里的序列必须一样长"
                        ),
                    }),
                    (Some(_), Some(_)) => {}
                }
            }
        }
    }

    if !diags.is_empty() {
        return Err(diags);
    }

    match count {
        // Every name is a scalar: one copy, spelled as the author wrote it.
        None => render(&seg.text, seg.line, seg.col, vars, None),
        Some(n) => {
            let head_len = head(&seg.text);
            let (head, body) = seg.text.split_at(head_len);
            // A body with newlines would put the copies on different lines and
            // break the line a diagnostic points at. One statement, one line.
            let body = body.replace('\n', " ");
            let body = body.trim_end();
            let terminated = body.ends_with(';');
            let mut out = String::from(head);
            let mut diags = Vec::new();
            for i in 0..n {
                if i > 0 {
                    // Statements that were terminated keep their terminator; the
                    // last one in a file may have none, and then the copies need
                    // one between them to stay separate statements.
                    out.push(if terminated { ' ' } else { ';' });
                }
                match render(body, seg.line, seg.col, vars, Some(i)) {
                    Ok(text) => out.push_str(text.trim_end()),
                    Err(mut found) => diags.append(&mut found),
                }
            }
            if diags.is_empty() {
                Ok(out)
            } else {
                Err(diags)
            }
        }
    }
}

/// Where the first token of a statement starts, after any leading blanks and
/// whole-line comments. An expansion repeats the body, not the comment.
fn head(text: &str) -> usize {
    let bytes = text.as_bytes();
    let mut i = 0;
    loop {
        while i < bytes.len() && (bytes[i] as char).is_whitespace() {
            i += 1;
        }
        if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        return i;
    }
}

/// Every `$name` a statement mentions, with where it appears.
fn scan(text: &str, line: u32, col: u32) -> Vec<(u32, u32, String)> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut line = line;
    let mut col = col;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\n' {
            line += 1;
            col = 1;
            i += 1;
            continue;
        }
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
                col += 1;
            }
            continue;
        }
        if c == '"' {
            i += 1;
            col += 1;
            while i < chars.len() {
                let ch = chars[i];
                i += 1;
                if ch == '\n' {
                    line += 1;
                    col = 1;
                } else {
                    col += 1;
                }
                if ch == '"' {
                    break;
                }
            }
            continue;
        }
        if c != '$' {
            i += 1;
            col += 1;
            continue;
        }
        let at = (line, col);
        i += 1;
        let mut name = String::new();
        while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
            name.push(chars[i]);
            i += 1;
        }
        col += (name.chars().count() + 1) as u32;
        if !name.is_empty() {
            out.push((at.0, at.1, name));
        }
    }
    out
}

/// Substitutes into one statement. `row` is the element to take from every run,
/// or `None` when the statement mentions only scalars.
fn render(
    text: &str,
    line: u32,
    col: u32,
    vars: &Vars,
    row: Option<usize>,
) -> Result<String, Vec<Diag>> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() + 32);
    let mut diags = Vec::new();
    let mut line = line;
    let mut col = col;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\n' {
            out.push(c);
            i += 1;
            line += 1;
            col = 1;
            continue;
        }
        // A comment runs to the end of the line, `$` included.
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                out.push(chars[i]);
                i += 1;
                col += 1;
            }
            continue;
        }
        // A string is copied whole, so `"$10"` stays what the author typed.
        if c == '"' {
            out.push(c);
            i += 1;
            col += 1;
            while i < chars.len() {
                let ch = chars[i];
                out.push(ch);
                i += 1;
                if ch == '\n' {
                    line += 1;
                    col = 1;
                } else {
                    col += 1;
                }
                if ch == '"' {
                    break;
                }
            }
            continue;
        }
        if c != '$' {
            out.push(c);
            i += 1;
            col += 1;
            continue;
        }
        let start = (line, col);
        let bang = i;
        i += 1;
        let mut name = String::new();
        while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
            name.push(chars[i]);
            i += 1;
        }
        col += (i - bang) as u32;
        if name.is_empty() {
            diags.push(Diag {
                line: start.0,
                col: start.1,
                msg: "`$` 后面要一个名字：`$left`、`$tick_line`".to_string(),
            });
            continue;
        }
        match vars.get(&name) {
            Some(value) => {
                let picked = match row {
                    Some(i) => value.item(i),
                    None => Some(value.clone()),
                };
                match picked {
                    Some(value) => match value.literal() {
                        Ok(text) => out.push_str(&text),
                        Err(why) => diags.push(Diag {
                            line: start.0,
                            col: start.1,
                            msg: format!("变量 `${name}` {why}"),
                        }),
                    },
                    None => diags.push(Diag {
                        line: start.0,
                        col: start.1,
                        msg: format!(
                            "变量 `${name}` 没有第 {} 项",
                            row.unwrap_or(0) + 1
                        ),
                    }),
                }
            }
            None => {
                let hint = nearest(&name, &names(vars))
                    .map(|n| format!("，是不是 `${n}`？"))
                    .unwrap_or_default();
                diags.push(Diag {
                    line: start.0,
                    col: start.1,
                    msg: format!("没有给 `$` 变量 `{name}` 定值{hint}"),
                });
            }
        }
    }
    if diags.is_empty() {
        Ok(out)
    } else {
        Err(diags)
    }
}

/// Variable names, for the "did you mean" hint. Borrowed so it costs nothing.
fn names(vars: &Vars) -> Vec<&str> {
    vars.keys().map(String::as_str).collect()
}

impl Var {
    /// How many copies a statement mentioning this value becomes, or `None` for
    /// a scalar.
    fn run_len(&self) -> Option<usize> {
        match self {
            Var::Nums(items) => Some(items.len()),
            Var::Points(items) => Some(items.len()),
            Var::Texts(items) => Some(items.len()),
            Var::Words(items) => Some(items.len()),
            _ => None,
        }
    }

    /// Element `i` of a run; a scalar is the same value everywhere.
    fn item(&self, i: usize) -> Option<Var> {
        match self {
            Var::Nums(items) => items.get(i).map(|n| Var::Num(*n)),
            Var::Points(items) => items.get(i).map(|(x, y)| Var::Point(*x, *y)),
            Var::Texts(items) => items.get(i).cloned().map(Var::Text),
            Var::Words(items) => items.get(i).cloned().map(Var::Word),
            scalar => Some(scalar.clone()),
        }
    }

    /// The figure source's spelling of this value.
    ///
    /// A number is written as a plain decimal the DSL's own lexer accepts —
    /// six places, trailing zeroes dropped, because a coordinate printed as
    /// `12.000000` reads like a measurement and is not one. A text value is
    /// quoted for the same reason: `text` takes a string, and the caller
    /// should not have to remember to bring the quotes.
    fn literal(&self) -> Result<String, &'static str> {
        match self {
            Var::Num(n) => Ok(number(*n)),
            Var::Point(x, y) => Ok(format!("({}, {})", number(*x), number(*y))),
            Var::Text(text) => quoted(text),
            Var::Word(word) => bare(word),
            Var::Nums(_) | Var::Points(_) | Var::Texts(_) | Var::Words(_) => {
                Err("是一串值，只能出现在一条会被重复的语句里")
            }
        }
    }
}

/// A word as the DSL takes it: bare, and only what a key value may be.
///
/// A colour name and a hexadecimal colour both travel this way — `accent`,
/// `#6675942e` — which is why the check is about not breaking the statement
/// rather than about being an identifier.
fn bare(word: &str) -> Result<String, &'static str> {
    if word.is_empty() {
        return Err("是一个空词");
    }
    if word.chars().any(|c| " \t\n;=\"()".contains(c)) {
        return Err("不是一个能裸写的词（颜色名、`mono` 这类）");
    }
    Ok(word.to_string())
}

/// A string as the DSL takes it: quoted, with no escapes.
fn quoted(text: &str) -> Result<String, &'static str> {
    // The lexer has no escapes: a quote or a newline inside the value would
    // end the string somewhere the author did not.
    if text.contains('"') {
        return Err("里有一个引号，DSL 的字符串不能带引号");
    }
    if text.contains('\n') {
        return Err("里有换行，一行文案只能是一行");
    }
    Ok(format!("\"{text}\""))
}

/// A number as the DSL writes it: plain decimal, no exponent, no padding.
///
/// The lexer takes digits and one dot, so `1e-3` is not a number it can read.
/// Six places is finer than a logical pixel matters and coarse enough that a
/// value computed from a division does not walk out to seventeen digits.
fn number(n: f32) -> String {
    if !n.is_finite() {
        return "0".to_string();
    }
    let text = format!("{n:.6}");
    let trimmed = text.trim_end_matches('0').trim_end_matches('.');
    // `-0.000000` trims to `-0`, which is the same point and worse to read;
    // a value that rounded away entirely leaves nothing behind.
    if trimmed.is_empty() || trimmed == "-0" {
        "0".to_string()
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars(pairs: &[(&str, Var)]) -> Vars {
        pairs
            .iter()
            .map(|(name, value)| ((*name).to_string(), value.clone()))
            .collect()
    }

    fn number_of(src: &str) -> String {
        substitute(src, &vars(&[("n", Var::Num(12.0))])).expect("bound")
    }

    #[test]
    fn a_number_loses_its_trailing_zeroes() {
        assert_eq!(number_of("size=$n;"), "size=12;");
        assert_eq!(number(0.5), "0.5");
        assert_eq!(number(-0.25), "-0.25");
        // `-0.000000` would trim to `-0`, which is the same point and reads
        // like a mistake.
        assert_eq!(number(-1e-9), "0");
        // No exponent: the lexer takes digits and one dot only.
        assert!(!number(0.000001).contains('e'));
    }

    #[test]
    fn numbers_fill_the_two_halves_of_a_coordinate() {
        let out = substitute(
            "line ($x, $y) ($x, $y);",
            &vars(&[("x", Var::Num(-4.0)), ("y", Var::Num(2.5))]),
        )
        .expect("bound");
        assert_eq!(out, "line (-4, 2.5) (-4, 2.5);");
    }

    /// A point goes where a whole coordinate goes — `circle $at r=3` — which
    /// is the shape a scene's layout hands over: one Vec2 per landmark.
    #[test]
    fn a_point_fills_a_whole_coordinate() {
        let out = substitute("circle $at r=3;", &vars(&[("at", Var::Point(1.5, 2.0))]))
            .expect("bound");
        assert_eq!(out, "circle (1.5, 2) r=3;");
    }

    #[test]
    fn a_text_variable_arrives_already_quoted() {
        let out = substitute(
            "text (0, 0) $name anchor=w;",
            &vars(&[("name", Var::Text("偶然命中".to_string()))]),
        )
        .expect("bound");
        assert_eq!(out, "text (0, 0) \"偶然命中\" anchor=w;");
    }

    /// The point of a run: one statement, one mark per datum. Written as a
    /// loop it would be a picture assembled by a program.
    #[test]
    fn a_run_repeats_the_statement_once_per_element() {
        let out = substitute(
            "rect $a $b fill=accent;",
            &vars(&[
                ("a", Var::Points(vec![(0.0, 0.0), (1.0, 0.0)])),
                ("b", Var::Points(vec![(0.0, 2.0), (1.0, 3.0)])),
            ]),
        )
        .expect("bound");
        assert_eq!(
            out,
            "rect (0, 0) (0, 2) fill=accent; rect (1, 0) (1, 3) fill=accent;"
        );
    }

    /// A scalar in a repeated statement is the same in every copy — the bar's
    /// width and the plot's floor are not per-bar facts.
    #[test]
    fn a_scalar_is_repeated_unchanged_inside_a_run() {
        let out = substitute(
            "line ($x, $base) ($x, $top) width=$w;",
            &vars(&[
                ("x", Var::Nums(vec![1.0, 2.0])),
                ("base", Var::Num(0.0)),
                ("top", Var::Num(5.0)),
                ("w", Var::Num(1.4)),
            ]),
        )
        .expect("bound");
        assert_eq!(
            out,
            "line (1, 0) (1, 5) width=1.4; line (2, 0) (2, 5) width=1.4;"
        );
    }

    /// A run of words is how a chart colours its own bars: the classification
    /// is the scene's, the colour is the file's.
    #[test]
    fn a_run_of_words_fills_the_same_slot_each_time() {
        let out = substitute(
            "text $at \"x\" color=$tint;",
            &vars(&[
                ("at", Var::Points(vec![(0.0, 0.0), (1.0, 1.0)])),
                (
                    "tint",
                    Var::Words(vec!["accent".to_string(), "warm".to_string()]),
                ),
            ]),
        )
        .expect("bound");
        assert_eq!(
            out,
            "text (0, 0) \"x\" color=accent; text (1, 1) \"x\" color=warm;"
        );
    }

    #[test]
    fn two_runs_of_different_lengths_are_refused() {
        let diags = substitute(
            "rect $a $b;",
            &vars(&[
                ("a", Var::Points(vec![(0.0, 0.0), (1.0, 0.0)])),
                ("b", Var::Points(vec![(0.0, 2.0)])),
            ]),
        )
        .expect_err("lengths disagree");
        assert_eq!(diags.len(), 1);
        assert!(diags[0].msg.contains("一样长"), "{}", diags[0].msg);
    }

    /// The comment above a repeated statement stays where the author put it,
    /// and the copies stay on the line the statement starts on — that line is
    /// what a diagnostic names.
    #[test]
    fn a_comment_is_printed_once_and_the_copies_stay_on_their_line() {
        let src = "// three columns\nline ($x, 0) ($x, 1);\n";
        let out = substitute(src, &vars(&[("x", Var::Nums(vec![1.0, 2.0, 3.0]))]))
            .expect("bound");
        assert_eq!(
            out,
            "// three columns\nline (1, 0) (1, 1); line (2, 0) (2, 1); line (3, 0) (3, 1);\n"
        );
        assert_eq!(out.lines().count(), src.lines().count());
    }

    /// A run is not a slot type: it copies the whole statement, so a run of
    /// radii is a run of concentric circles. That is a scatter plot's shape as
    /// much as a bar chart's, and it is the caller's job to give a run of the
    /// right length, not the language's to guess.
    #[test]
    fn a_run_of_radii_is_a_run_of_concentric_circles() {
        let out = substitute(
            "circle (0, 0) r=$n;",
            &vars(&[("n", Var::Nums(vec![1.0, 2.0]))]),
        )
        .expect("bound");
        assert_eq!(out, "circle (0, 0) r=1; circle (0, 0) r=2;");
    }

    #[test]
    fn a_word_arrives_without_quotes() {
        let out = substitute(
            "rect (0, 0) (1, 1) fill=$c;",
            &vars(&[("c", Var::Word("accent".to_string()))]),
        )
        .expect("bound");
        assert_eq!(out, "rect (0, 0) (1, 1) fill=accent;");
    }

    #[test]
    fn a_dollar_inside_a_string_is_a_price() {
        let src = "text (0, 0) \"$10\";";
        assert_eq!(substitute(src, &Vars::new()).expect("nothing to bind"), src);
    }

    #[test]
    fn a_dollar_inside_a_comment_is_a_comment() {
        let src = "line (0, 0) (1, 1); // $n is left for later\n";
        assert_eq!(substitute(src, &Vars::new()).expect("nothing to bind"), src);
    }

    /// A misspelt name is the mistake an author actually makes, and the
    /// message should say which name is close instead of only that this one is
    /// unknown.
    #[test]
    fn an_unbound_variable_points_at_its_line_and_suggests_a_name() {
        let diags = substitute(
            "line (0, 0) (1, 1);\ntext ($tick_x, 0) \"16\";\n",
            &vars(&[("tick_xy", Var::Num(1.0))]),
        )
        .expect_err("unbound");
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].line, 2);
        assert_eq!(diags[0].col, 7);
        assert!(diags[0].msg.contains("tick_x"), "{}", diags[0].msg);
        assert!(diags[0].msg.contains("tick_xy"), "{}", diags[0].msg);
    }

    #[test]
    fn a_bare_dollar_says_what_it_needs() {
        let diags = substitute("line ($, 0) (1, 1);", &Vars::new()).expect_err("bare");
        assert!(diags[0].msg.contains("要一个名字"), "{}", diags[0].msg);
    }

    #[test]
    fn a_quote_in_a_text_variable_is_refused_rather_than_escaped() {
        let diags = substitute(
            "text (0, 0) $t;",
            &vars(&[("t", Var::Text("a \"quote\"".to_string()))]),
        )
        .expect_err("no escapes in the language");
        assert!(diags[0].msg.contains("引号"), "{}", diags[0].msg);
    }

    #[test]
    fn every_missing_name_is_reported_in_one_pass() {
        let diags = substitute("line ($a, 0) ($b, 0);", &Vars::new()).expect_err("two");
        assert_eq!(diags.len(), 2);
    }
}
