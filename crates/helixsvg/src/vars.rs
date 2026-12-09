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
//! smallest one that works: a variable is a *name for a literal*.
//!
//! A `$` inside a quoted string is text, not a variable: `"$10"` is a price.
//! A `$` in a comment is a comment. Both are the same rule — the substitution
//! works on the source the parser would read, so anything the parser treats
//! literally stays literal.
//!
//! # 算术：折在解析前
//!
//! A picture laid out by hand has to be able to say `(1600 - 62 - 74 - 92) / 2`
//! somewhere, or the person editing it gets a pencil. So the source may compute:
//!
//! ```text
//! let bar_w = max( ( $gap_x - $bar1_x - 26 ) / 2, 80 );
//! rect ( $bar1_x, $row_y ) ( $( $bar1_x + $bar_w ), $row_y ) fill=track;
//! ```
//!
//! `let` names a number for the rest of the file; `$( … )` puts one inside a
//! statement. Both fold **before parsing** ([`crate::calc`]): the parser, the
//! IR and the SVG only ever see the number. No control flow, no names invented
//! at run time — nothing here can decide *whether* to draw a thing, only how
//! far along it is.
//!
//! # 一份一份：`$i`
//!
//! Inside a statement that mentions a run, `$i` is which copy this is, from
//! one. A `let` may ask for a run of its own the same way:
//!
//! ```text
//! let row_y = $top_y - ( $i - 1 ) * $row_gap for $rows;
//! ```
//!
//! That is the whole loop the language has: a statement copied once per datum,
//! and the copy's number available to the arithmetic. A chart with twelve rows
//! is one `let` and four statements, not twelve of anything.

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
//! # 一条记录，一行里几个值
//!
//! A table row is several values that belong together: one locus has two
//! frequencies, a name, a gap, three inks. Handing those over as twelve parallel
//! runs means twelve lists that must be built in step and twelve places to
//! forget one — and the file cannot say that they are the same row. So a run may
//! be a run of **records**, and a statement names the field it wants:
//!
//! ```text
//! rect ($bar1_x, $row_y) ($( $bar1_x + $bar_w * $loci:p1 ), $row_y + 10) fill=$loci:bar1;
//! text ($page_left, $row_y) $loci:name size=15 mono;
//! ```
//!
//! `$loci:p1` is the `p1` field of the *i*-th record in the *i*-th copy, exactly
//! where `$p1` would have been the *i*-th element of a run of numbers. All fields
//! of one record travel together, so a field added to a row is one entry in one
//! place, and a misspelt field is reported where the `$` is rather than printing
//! the wrong column's value.
//!
//! A record is not a value a slot can take: `$loci` alone, or a scalar with a
//! `:field` after it, is a mistake and says so.
//!
//! # 一句话里的洞
//!
//! A line of prose is data too, and it is not always the same sentence: "第 3
//! 个位点：两群 0.8 和 0.4" changes every tick. The sentence lives in the
//! scene's copy file, the numbers live in the bag the scene hands over — so a
//! string value may carry `{name}` holes, and they are filled from the same bag
//! the drawing reads ([`interpolate`]):
//!
//! ```text
//! text ($page_left, $foot) $strip size=20;
//! ```
//!
//! with `strip.walk: 第 {index:0} 位点：两群 {p1:2} 和 {p2:2}` in the copy file.
//! `{name}` is two places after the point, `{name:0}` a whole number, and a
//! text value inside a hole is inserted as it stands (a sentence may name
//! another sentence). The pass runs at substitution time, so the parser still
//! sees one string and the SVG still sees one string: nothing about a finished
//! sentence costs anything at run time.
//!
//! This is why there is no `+` for strings: the join of "one sentence and the
//! values it mentions" is a hole, filled where the sentence is written, and
//! not a string concatenation the author has to keep in the right order.
//!
//! Line numbers survive substitution, which is what keeps a diagnostic
//! pointing at the line the author wrote. An expanded statement keeps its own
//! line too: the copies are separated by `;` on that line, not stacked onto new
//! ones.

use std::collections::BTreeMap;

use crate::font::Font;
use crate::ir::Rgba;
use crate::palette;
use crate::parse::{Diag, nearest, parse_hex};

/// One row of a table: a value per field name.
///
/// The fields are read as `$name:field`; a record itself is never written into
/// a slot, because a slot holds one value and a row is several.
pub type Record = BTreeMap<String, Var>;

/// One value a figure may be given.
#[derive(Clone, Debug, PartialEq)]
pub enum Var {
    /// A number: a coordinate component, a radius, a size — and the reading a
    /// sentence prints. Kept as `f64` so a value a scene computed is the value
    /// the language writes out: narrowing it to `f32` on the way in would move
    /// `0.495` to the far side of its own rounding and print one digit off.
    Num(f64),
    /// A point, written into a coordinate slot as `(x, y)`.
    Point(f32, f32),
    /// A run of text, written into a string slot already quoted.
    Text(String),
    /// A bare word: a colour name, `mono`, `solid` — anything that goes where
    /// the language writes an identifier rather than a string.
    Word(String),
    /// One row of a table, as the element of a [`Var::Records`] run.
    Record(Record),
    /// A run of numbers, one per copy of the statement.
    Nums(Vec<f32>),
    /// A run of points, one per copy of the statement.
    Points(Vec<(f32, f32)>),
    /// A run of strings, one per copy of the statement.
    Texts(Vec<String>),
    /// A run of bare words, one per copy of the statement.
    Words(Vec<String>),
    /// A run of rows, one per copy of the statement; a statement reads one
    /// field of the copy's row, as `$name:field`.
    Records(Vec<Record>),
}

/// The values a figure is compiled against, by name.
pub type Vars = BTreeMap<String, Var>;

/// A record built from `(field, value)` pairs.
///
/// The pairs are written at the call site, so a row reads as the list of fields
/// a statement will ask for (`("p1", …), ("p2", …)`) rather than as a sequence
/// of inserts whose order is the only thing tying a field to its name.
pub fn record<const N: usize>(pairs: [(&str, Var); N]) -> Record {
    pairs
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
}

/// The font's own numbers, bound in every figure whether the caller says so or
/// not.
///
/// A picture that sets a word on a line has to know how far that face's middle
/// sits above its baseline, and how wide a monospaced character is. Those are
/// facts about the font, not about the screen, and this crate is the one that
/// ships the table ([`crate::font`]) — so they are bound here rather than
/// carried through the scene's bag. All five are in **em**: multiply by the
/// size the statement is set at.
///
/// ```text
/// let row_line = $( $top_y - $mono_half * $text ) for $count;
/// let gutter = $( 5 * $mono_advance * $text + 2 * $gap );
/// ```
///
/// A `let` may not take one of these names ([`bind`] refuses a second
/// definition), which is the point: one metric, one definition, in the table
/// the renderer also reads. A caller that binds one of them anyway wins, which
/// is how a test pins a metric — never how a scene should lay a page out.
pub fn font_vars() -> Vars {
    font_vars_of(Font::builtin())
}

/// [`font_vars`] in a face the caller brought: a figure set in another font
/// reads that font's ascent and half-line, not the built-in one's.
pub fn font_vars_of(font: &Font) -> Vars {
    use crate::font::Face;
    let mut vars = Vars::new();
    for (name, value) in [
        ("ui_ascent", Face::Ui.ascent(font)),
        ("ui_half", Face::Ui.half(font)),
        ("mono_ascent", Face::Mono.ascent(font)),
        ("mono_half", Face::Mono.half(font)),
        ("mono_advance", Face::Mono.advance(font, '0')),
    ] {
        vars.insert(name.to_string(), Var::Num(f64::from(value)));
    }
    vars
}

/// Expands every `$name` in `src`, leaving strings and comments alone.
///
/// Reports every problem it meets rather than stopping at the first: a scene
/// that forgot two variables should hear about both in one run, and a scene
/// whose two runs disagree about their length should hear about that too.
pub fn substitute(src: &str, vars: &Vars) -> Result<String, Vec<Diag>> {
    substitute_with(src, vars, Font::builtin())
}

/// [`substitute`] in a face the caller brought.
pub fn substitute_with(
    src: &str,
    vars: &Vars,
    font: &Font,
) -> Result<String, Vec<Diag>> {
    expand_all(src, vars, false, font).map(|(text, _)| text)
}

/// Expands every `$name`, and hands back the numbers the file defined for
/// itself as well.
///
/// The `let` table is a decision the *drawing* made — where a band starts, how
/// wide a gutter is — and a caller that has to agree with the picture (a hit
/// test on a wheel, say) should ask the picture rather than keep a second copy
/// of the number. Only this file's own `let`s are returned: the font's metrics
/// and the caller's bag are not the page's, and a caller that reads one back
/// would be reading its own handwriting.
pub fn substitute_lets(src: &str, vars: &Vars) -> Result<(String, Vars), Vec<Diag>> {
    substitute_lets_with(src, vars, Font::builtin())
}

/// [`substitute_lets`] in a face the caller brought.
pub fn substitute_lets_with(
    src: &str,
    vars: &Vars,
    font: &Font,
) -> Result<(String, Vars), Vec<Diag>> {
    expand_all(src, vars, true, font)
}

/// The one expansion pass; `substitute` and `substitute_lets` differ only in
/// whether the definitions are collected.
fn expand_all(
    src: &str,
    vars: &Vars,
    keep_lets: bool,
    font: &Font,
) -> Result<(String, Vars), Vec<Diag>> {
    let mut out = String::with_capacity(src.len() + 64);
    let mut lets = Vars::new();
    let mut diags = Vec::new();
    // `let` binds for the rest of the file, on top of what the caller gave —
    // and the font's numbers sit underneath both, so a picture can set a word
    // on a line without the scene carrying a metric over. A caller that names
    // one of them still wins, which is how a test pins it.
    let mut scope = font_vars_of(font);
    scope.extend(
        vars.iter()
            .map(|(name, value)| (name.clone(), value.clone())),
    );
    for seg in split(src) {
        if begins_with_let(&seg.text) {
            match bind(&seg, &mut scope, font) {
                Ok((name, value)) => {
                    if keep_lets {
                        lets.insert(name, value);
                    }
                }
                Err(mut found) => diags.append(&mut found),
            }
            // A definition is not a statement, so the parser never sees it —
            // but the lines it occupied stay, or every diagnostic below it
            // would point one line too high.
            out.push_str(&"\n".repeat(seg.text.matches('\n').count()));
            continue;
        }
        match expand(&seg, &scope, font) {
            Ok(text) => out.push_str(&text),
            Err(mut found) => diags.append(&mut found),
        }
    }
    if diags.is_empty() {
        Ok((out, lets))
    } else {
        Err(diags)
    }
}

/// The name whose value is which copy of a statement this is, from one.
///
/// Reserved: a scene cannot bind it, and a statement that mentions it is never
/// taken for one that runs.
const COPY: &str = "i";

/// Whether this segment is a definition rather than a statement.
fn begins_with_let(text: &str) -> bool {
    text[head(text)..]
        .strip_prefix("let")
        .is_some_and(|rest| rest.starts_with(|c: char| c.is_whitespace()))
}

/// Binds one definition: `let name = 算式;` or `let name = 算式 for 个数;`.
///
/// The second form is a run — one number per copy the file will make — and it
/// is the only repetition the language has, which is why `$i` is the number
/// that needs no binding.
///
/// Hands back what it bound, so the caller can keep the page's own table
/// ([`substitute_lets`]).
fn bind(seg: &Seg, scope: &mut Vars, font: &Font) -> Result<(String, Var), Vec<Diag>> {
    let text = &seg.text;
    let after_let = head(text) + "let".len();
    let trimmed = text[after_let..].trim_start();
    let body_at = after_let + (text[after_let..].len() - trimmed.len());
    let body = trimmed.trim_end();
    let body = body.strip_suffix(';').map(str::trim_end).unwrap_or(body);
    let fail = |at: usize, msg: String| Err(vec![one(seg, at, msg)]);

    let Some(equal) = body.find('=') else {
        return fail(body_at, "`let` 写成 `let 名字 = 算式;`".to_string());
    };
    let name = body[..equal].trim();
    let rhs = body[equal + 1..].trim();
    if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return fail(body_at, format!("`{name}` 不是一个名字"));
    }
    if name.starts_with(|c: char| c.is_ascii_digit()) {
        return fail(body_at, format!("`{name}` 以数字开头，不能当名字"));
    }
    if name == COPY {
        return fail(
            body_at,
            "`i` 是保留名：一条语句的第几份自己就是 `$i`，不用定值".to_string(),
        );
    }
    if scope.contains_key(name) {
        return fail(body_at, format!("`{name}` 前面已经定过一次，换个名字"));
    }
    if rhs.is_empty() {
        return fail(body_at, format!("`let {name} =` 后面少了算式"));
    }

    // The right-hand side is an expression; ` for n` after it asks for a run.
    let rhs_at = body_at + body.find(rhs).unwrap_or(0);
    let expr_at = rhs_at + (rhs.len() - rhs.trim_start().len());
    let (expr, repeat) = match find_for(rhs) {
        Some(at) => {
            let tail = &rhs[at + 3..];
            let count = tail.trim();
            let count_at = rhs_at + at + 3 + (tail.len() - tail.trim_start().len());
            (rhs[..at].trim_end(), Some((count, count_at)))
        }
        None => (rhs, None),
    };

    // A definition may also be about a run as a whole — its length, one entry
    // of it, or the same run in another order. Those three never go through the
    // expression: an expression is one number, and a run is not. The shapes are
    // fixed (`count( $列 )`, `item( $列, n )`, `sort( $列, 字段 )`) because a
    // definition is read by a person, not only by the compiler.
    if let Some((call, args)) = call_head(expr) {
        let run = match (call, args.as_slice()) {
            ("count", [one]) => counted(one, scope).map(|len| Ok(Var::Num(len as f64))),
            ("item", [list, index]) => item_of(list, index, scope, font),
            ("sort", [list]) => sorted_run(list, None, scope),
            ("sort", [list, field]) => sorted_run(list, Some(field), scope),
            _ => None,
        };
        if let Some(run) = run {
            if repeat.is_some() {
                return fail(
                    expr_at,
                    format!("`{call}( … )` 已经是一列，不再写 ` for`"),
                );
            }
            let value = match run {
                Ok(value) => value,
                Err(msg) => return fail(expr_at, msg),
            };
            scope.insert(name.to_string(), value.clone());
            return Ok((name.to_string(), value));
        }
        if matches!(call, "count" | "item" | "sort") {
            return fail(
                expr_at,
                format!(
                    "`{call}` 的写法不对：`count( $列 )` / `item( $列, 0 )` / `sort( $列, 字段 )`"
                ),
            );
        }
    }
    // `count( $列 ) + 1` 不走上面那条：括号不在末尾，读不成一次调用。说清楚
    // 它为什么不行，比让作者在"一串值"里猜要好。
    if let Some(call) = run_called(expr) {
        return fail(
            expr_at,
            format!(
                "`{call}` 只能占满右端：`{call}( $列{} )`；要加减，先定一个数再算",
                if call == "item" {
                    ", 0"
                } else if call == "sort" {
                    ", 字段"
                } else {
                    ""
                }
            ),
        );
    }

    let value = match repeat {
        None => Var::Num(f64::from(defined(
            expr,
            font,
            scope,
            None,
            place(seg, expr_at),
        )?)),
        Some((count_src, count_at)) => {
            // The count is a number, or a run — and then it is "one copy per
            // datum", which is the same sentence the statement form says. A
            // file that already has the column should not have to be handed its
            // length as a second name.
            let count = match counted_run(count_src, scope) {
                Some(len) => len as f32,
                None => {
                    defined(count_src, font, scope, None, place(seg, count_at))?.round()
                }
            };
            if !(0.0..=4096.0).contains(&count) {
                return fail(count_at, format!("`for {count}` 不是一份的个数"));
            }
            let mut run = Vec::with_capacity(count as usize);
            for index in 0..count as usize {
                run.push(defined(
                    expr,
                    font,
                    scope,
                    Some(index),
                    place(seg, expr_at),
                )?);
            }
            Var::Nums(run)
        }
    };
    scope.insert(name.to_string(), value.clone());
    Ok((name.to_string(), value))
}

/// `名字( 参数, 参数 )` as a definition's whole right-hand side.
///
/// The three run-shaped definitions share this: a name, a bracket, and the
/// arguments as written. They are not expressions — `calc` never sees them —
/// because a run is not one number.
fn call_head(src: &str) -> Option<(&str, Vec<&str>)> {
    let src = src.trim();
    let open = src.find('(')?;
    let call = src[..open].trim();
    if call.is_empty() || !call.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    let inner = src[open + 1..].trim_end().strip_suffix(')')?;
    let args = inner.split(',').map(str::trim).collect();
    Some((call, args))
}

/// Whether the right-hand side *begins* with one of the run-shaped calls.
///
/// Used only to report a shape that is close to right: `count( $列 ) + 1` is a
/// number the file could not write, and "是一串值" is not where the author
/// went wrong.
fn run_called(src: &str) -> Option<&'static str> {
    ["count", "item", "sort"].into_iter().find(|word| {
        src.trim_start()
            .strip_prefix(word)
            .is_some_and(|rest| rest.trim_start().starts_with('('))
    })
}

/// A bare `$name` as the whole argument, or `None`.
fn run_name(src: &str, scope: &Vars) -> Option<usize> {
    let name = src.trim().strip_prefix('$')?;
    if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return None;
    }
    match scope.get(name) {
        Some(value) => value.run_len(),
        None => None,
    }
}

/// `count( $列 )`: how many entries the column has.
///
/// The length is the column's, so a scene that hands a column over never hands
/// its length over as well — two copies of one number drift, and a drawing that
/// drifts draws past its own data (`LESSONS.md` §192).
fn counted(one: &str, scope: &Vars) -> Option<usize> {
    run_name(one, scope)
}

/// `item( $列, n )`: one entry of a run, counting from zero.
///
/// A record of a table is the case this exists for: a run of rows can be
/// sorted by one field and then read back row by row, which is how a chain of
/// labels that pushes rightward gets its three marks in the order it meets
/// them.
///
/// `n` is a number, not only a run of digits: the row a statement wants is
/// often the one a number already names — the row under the cursor, the one
/// after it — and asking the scene to hand that row over a second time, as a
/// separate one-row run, puts the same judgement in two places.
fn item_of(
    list: &str,
    index: &str,
    scope: &Vars,
    font: &Font,
) -> Option<Result<Var, String>> {
    let name = list.trim().strip_prefix('$')?;
    let value = scope.get(name)?;
    let nth = match defined(index.trim(), font, scope, None, (0, 0)) {
        Ok(nth) => nth,
        Err(mut found) => {
            let why = found
                .pop()
                .map(|diag| diag.msg)
                .unwrap_or_else(|| "要一个数".to_string());
            return Some(Err(format!("`item` 的第二个参数要一个数：{why}")));
        }
    };
    let nth = nth.round();
    if !(0.0..=4096.0).contains(&nth) {
        return Some(Err(format!(
            "`item( ${name}, {} )` 不是第几项",
            number(f64::from(nth))
        )));
    }
    let index = nth as usize;
    Some(match value.item(index) {
        Some(item) => Ok(item),
        None => Err(format!("`${name}` 没有第 {} 项", index + 1)),
    })
}

/// `sort( $列, 字段 )`: the same run, ordered by one field of each entry.
///
/// Ascending, and **stable**: two rows whose field ties keep the order the
/// caller handed them in. A tie broken by nothing is a picture that swaps two
/// labels between one frame and the next, and the reader sees a flicker rather
/// than a rule. A run of numbers sorts by itself when the field is left out.
fn sorted_run(
    list: &str,
    field: Option<&str>,
    scope: &Vars,
) -> Option<Result<Var, String>> {
    let name = list.trim().strip_prefix('$')?;
    let value = scope.get(name)?;
    Some(match value {
        Var::Records(rows) => {
            let Some(field) = field else {
                return Some(Err(
                    "`sort( $列 )` 要写按哪一项排：`sort( $列, 字段 )`".to_string()
                ));
            };
            let keys: Result<Vec<f64>, String> = rows
                .iter()
                .map(|row| match row.get(field) {
                    Some(Var::Num(n)) => Ok(*n),
                    Some(_) => Err(format!("`{field}` 不是数，排不了")),
                    None => Err(format!("有一条没有 `{field}` 这一项")),
                })
                .collect();
            let ordered = rows.clone();
            match keys {
                Ok(keys) => {
                    // 稳定的：并列的按调用方给的次序，不按 id 或内存。
                    let mut slots: Vec<usize> = (0..ordered.len()).collect();
                    slots.sort_by(|a, b| keys[*a].total_cmp(&keys[*b]));
                    Ok(Var::Records(
                        slots.into_iter().map(|i| ordered[i].clone()).collect(),
                    ))
                }
                Err(msg) => Err(msg),
            }
        }
        Var::Nums(items) => {
            let mut ordered = items.clone();
            ordered.sort_by(f32::total_cmp);
            Ok(Var::Nums(ordered))
        }
        Var::Texts(items) => {
            let mut ordered = items.clone();
            ordered.sort();
            Ok(Var::Texts(ordered))
        }
        Var::Words(items) => {
            let mut ordered = items.clone();
            ordered.sort();
            Ok(Var::Words(ordered))
        }
        _ => Err("`sort` 要的是一列，不是一个数".to_string()),
    })
}

/// The length of the run a `for` names outright, if that is what it names.
///
/// Only a bare `$name`: an expression is a number, and asking for "the length
/// of `$a + 1`" would be a rule nobody could state in one sentence.
fn counted_run(src: &str, scope: &Vars) -> Option<usize> {
    let src = src.trim();
    let name = src.strip_prefix('$')?;
    if !name.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return None;
    }
    scope.get(name)?.run_len()
}

/// Where `for` starts in a definition's right-hand side, at bracket depth zero.
fn find_for(rhs: &str) -> Option<usize> {
    let bytes = rhs.as_bytes();
    let mut depth = 0i32;
    for (i, byte) in bytes.iter().enumerate() {
        match byte {
            b'(' => depth += 1,
            b')' => depth -= 1,
            b' ' | b'\t' | b'\n' if depth == 0 => {
                let rest = &rhs[i + 1..];
                if let Some(tail) = rest.strip_prefix("for")
                    && tail.starts_with(|c: char| c.is_whitespace())
                {
                    return Some(i + 1);
                }
            }
            _ => {}
        }
    }
    None
}

/// (line, column) of a byte offset inside a segment, in characters.
fn place(seg: &Seg, at: usize) -> (u32, u32) {
    let mut line = seg.line;
    let mut col = seg.col;
    for ch in seg.text[..at.min(seg.text.len())].chars() {
        if ch == '\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }
    (line, col)
}

/// A diagnostic at a byte offset of a segment.
fn one(seg: &Seg, at: usize, msg: String) -> Diag {
    let (line, col) = place(seg, at);
    Diag { line, col, msg }
}

/// A number a definition needs: names resolve to one number each, and `$i` is
/// the copy being built, if there is one.
fn defined(
    src: &str,
    font: &Font,
    scope: &Vars,
    index: Option<usize>,
    at: (u32, u32),
) -> Result<f32, Vec<Diag>> {
    let mut lookup = |name: &str, _pos: usize| -> Result<f32, String> {
        // A field of a row is a number like any other: `$loci:p1`.
        if split_field(name).0 == COPY {
            return match index {
                Some(i) => Ok((i + 1) as f32),
                None => Err("`let` 不在任何一份里，不能用 `$i`".to_string()),
            };
        }
        match named(scope, index, name)? {
            Var::Num(n) => Ok(n as f32),
            _ => Err("是一串值，算式里只能出现一个数".to_string()),
        }
    };
    let mut words = |name: &str, _pos: usize| -> Result<String, String> {
        match named(scope, index, name)? {
            Var::Text(line) | Var::Word(line) => Ok(line),
            _ => Err(format!("`{name}` 不是一句话")),
        }
    };
    crate::calc::eval(src, font, &mut lookup, &mut words).map_err(|fail| {
        vec![Diag {
            line: at.0,
            col: at.1 + fail.at as u32,
            msg: fail.msg,
        }]
    })
}

/// A number a statement needs: a run is the copy's element, a scalar is itself.
fn computed(
    src: &str,
    font: &Font,
    vars: &Vars,
    row: Option<usize>,
    at: (u32, u32),
) -> Result<f32, Vec<Diag>> {
    let mut lookup = |name: &str, _pos: usize| -> Result<f32, String> {
        if name == COPY {
            return Ok(row.map(|i| i as f32 + 1.0).unwrap_or(1.0));
        }
        match named(vars, row, name)? {
            Var::Num(n) => Ok(n as f32),
            _ => Err("是一串值，算式里只能出现一个数".to_string()),
        }
    };
    let mut words = |name: &str, _pos: usize| -> Result<String, String> {
        match named(vars, row, name)? {
            Var::Text(line) | Var::Word(line) => Ok(line),
            _ => Err(format!("`{name}` 不是一句话")),
        }
    };
    crate::calc::eval(src, font, &mut lookup, &mut words).map_err(|fail| {
        vec![Diag {
            line: at.0,
            col: at.1 + fail.at as u32,
            msg: fail.msg,
        }]
    })
}

/// The value one `$名字` names, already picked out of the copy being built and
/// with its `:field` applied: both closures above start from here.
fn named(scope: &Vars, row: Option<usize>, name: &str) -> Result<Var, String> {
    // `$loci:p1` names a field, not a bag entry; `loci` is the entry.
    let (base, field) = split_field(name);
    let Some(value) = scope.get(base) else {
        return Err(format!("没有给 `$` 变量 `{base}` 定值"));
    };
    let picked = match row {
        Some(i) => value
            .item(i)
            .ok_or_else(|| format!("变量 `{base}` 没有第 {} 项", i + 1))?,
        None => value.clone(),
    };
    field_of(picked, field)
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
fn expand(seg: &Seg, vars: &Vars, font: &Font) -> Result<String, Vec<Diag>> {
    let refs = scan(&seg.text, seg.line, seg.col);
    if refs.is_empty() {
        // No name to bind, but the text may still need this pass: a `$` with no
        // name after it (the reporting side has to see it), or a `pick` whose
        // condition names nothing. Both are cheap to look for, and a statement
        // that has neither comes back as it went in.
        return render(&seg.text, seg.line, seg.col, vars, None, font);
    }

    let mut diags = Vec::new();
    let mut count: Option<usize> = None;
    for (line, col, name, indexed) in &refs {
        // `$i` is the copy, so it exists in every copy and never sets the count.
        if name == COPY {
            continue;
        }
        // `$says[$stage]` names one row already: the table it comes from has as
        // many rows as there are stages, and repeating the statement once per
        // row would draw the same sentence five times.
        if *indexed {
            continue;
        }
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
        None => render(&seg.text, seg.line, seg.col, vars, None, font),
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
                match render(body, seg.line, seg.col, vars, Some(i), font) {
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

/// Every `$name` a statement mentions, with where it appears and whether a
/// bracket comes right after it (`$says[$stage]` — one row, not a run).
fn scan(text: &str, line: u32, col: u32) -> Vec<(u32, u32, String, bool)> {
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
        // A field (`:p1`) belongs to the reference, not to the name: the run
        // length and the "did you mean" hint are about `loci`. A bracket right
        // after the name (`$says[$stage]`) says the reference names one row of
        // a table, which is why the statement is not repeated once per row —
        // the bracket's own `$` is picked up by the next turn of this loop.
        let indexed = chars.get(i) == Some(&'[');
        let mut tail = 0;
        if chars.get(i) == Some(&':') {
            let mut k = i + 1;
            while k < chars.len() && (chars[k].is_alphanumeric() || chars[k] == '_') {
                k += 1;
            }
            if k > i + 1 {
                tail = k - i;
                i = k;
            }
        }
        col += (name.chars().count() + 1 + tail) as u32;
        if !name.is_empty() {
            out.push((at.0, at.1, name, indexed));
        }
    }
    out
}

/// `<word>(` 从这里开始吗？是就交出右括号的位置和各个参数的范围。
///
/// 参数按**顶层**逗号切（括号里的逗号属于那一臂，比如嵌一条取一），所以一
/// 臂里可以再写一条 `pick` 或 `mix`。名字要一个字一个字对上：`pickle` 不是
/// `pick`。
fn call_at(
    chars: &[char],
    at: usize,
    word: &str,
) -> Option<(usize, Vec<(usize, usize)>)> {
    let letters: Vec<char> = word.chars().collect();
    if chars.len() < at + letters.len() || chars[at..at + letters.len()] != letters[..] {
        return None;
    }
    let after = at + letters.len();
    if chars
        .get(after)
        .is_some_and(|c| c.is_alphanumeric() || *c == '_')
    {
        return None;
    }
    let mut open = after;
    while chars.get(open).is_some_and(|c| c.is_whitespace()) {
        open += 1;
    }
    if chars.get(open) != Some(&'(') {
        return None;
    }
    let mut depth = 0i32;
    let mut close = None;
    let mut arms = Vec::new();
    let mut start = open + 1;
    let mut k = open;
    while k < chars.len() {
        match chars[k] {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    arms.push((start, k));
                    close = Some(k);
                    break;
                }
            }
            ',' if depth == 1 => {
                arms.push((start, k));
                start = k + 1;
            }
            _ => {}
        }
        k += 1;
    }
    Some((close?, arms))
}

/// 一条 `pick` 取出的那个名字，已经渲染过（两臂里也能有 `$`）。
///
/// 条件走的是 `$( … )` 同一条求值路，所以比较与函数在里面都能写；真假的判据
/// 只有一个：非零就是真。
fn choose(
    chars: &[char],
    arms: &[(usize, usize)],
    line: u32,
    col: u32,
    vars: &Vars,
    row: Option<usize>,
    font: &Font,
) -> Result<String, Vec<Diag>> {
    if arms.len() != 3 {
        return Err(vec![Diag {
            line,
            col,
            msg: format!(
                "`pick` 要三样：一个条件、真时取的名字、假时取的名字（这里给了 {}）",
                arms.len()
            ),
        }]);
    }
    let text_of =
        |range: &(usize, usize)| -> String { chars[range.0..range.1].iter().collect() };
    let (cond, yes, no) = (text_of(&arms[0]), text_of(&arms[1]), text_of(&arms[2]));
    if cond.trim().is_empty() || yes.trim().is_empty() || no.trim().is_empty() {
        return Err(vec![Diag {
            line,
            col,
            msg: "`pick` 的三样都不能空".to_string(),
        }]);
    }
    let value = computed(&cond, font, vars, row, (line, col))?;
    let chosen = if value != 0.0 { &arms[1] } else { &arms[2] };
    // The arm arrives with the blanks around it — `pick( 0, warm, accent )@0.45`
    // hands over `accent ` — and a name with a trailing space is not a name: the
    // parser only glues `@` to a word when the digit follows it immediately. So
    // the arm is trimmed before it is rendered, the way a bare `$name` arm would
    // read.
    render(
        text_of(chosen).trim(),
        line,
        col + chosen.0 as u32,
        vars,
        row,
        font,
    )
}

/// `mix( 甲, 乙, 量 )`：两个颜色按量调成一个，量夹在 0..1。
///
/// 混的是 sRGB 的四个通道（透明度一起），与场景里 `theme::mix` 同一个式子：
/// 这是"一个颜色再弱一点"的唯一写法。出来是一个字面颜色，图里其余部分照旧只认
/// 名字——所以混的**档位**归图（`mix( $own, bg, 0.70 )`），被混的**色相**若来自
/// 数据映射（碱基、氨基酸家族）仍由场景交（§210）。
fn blend(
    chars: &[char],
    arms: &[(usize, usize)],
    line: u32,
    col: u32,
    vars: &Vars,
    row: Option<usize>,
    font: &Font,
) -> Result<String, Vec<Diag>> {
    let fail = |at: usize, msg: String| {
        Err(vec![Diag {
            line,
            col: col + at as u32,
            msg,
        }])
    };
    if arms.len() != 3 {
        return fail(
            arms.last().map_or(0, |range| range.1),
            format!("`mix` 要三个：甲色、乙色、量（这里给了 {}）", arms.len()),
        );
    }
    let text_of =
        |range: &(usize, usize)| -> String { chars[range.0..range.1].iter().collect() };
    let mut inks = Vec::new();
    for (index, range) in arms[..2].iter().enumerate() {
        let text = text_of(range);
        let spelt = match render(&text, line, col + range.0 as u32, vars, row, font) {
            Ok(text) => text,
            Err(mut found) => return Err(std::mem::take(&mut found)),
        };
        match ink_of(&spelt) {
            Ok(ink) => inks.push(ink),
            Err(msg) => {
                let name = if index == 0 { "甲色" } else { "乙色" };
                return fail(range.0, format!("`mix` 的{name}：{msg}"));
            }
        }
    }
    let amount = match computed(&text_of(&arms[2]), font, vars, row, (line, col)) {
        Ok(value) => value.clamp(0.0, 1.0),
        Err(mut found) => return Err(std::mem::take(&mut found)),
    };
    let (from, to) = (inks[0], inks[1]);
    let at = |a: f32, b: f32| a + (b - a) * amount;
    Ok(Rgba::with_alpha(
        at(from.r, to.r),
        at(from.g, to.g),
        at(from.b, to.b),
        at(from.a, to.a),
    )
    .hex())
}

/// 一个颜色名写成的颜色：`accent`、`gap@0.4`、`#rrggbb`、`#rrggbbaa`。
///
/// 与编译器的 `color_of` 认同一套写法，只是这里读的是一段已经替换过的文本，
/// 而以 `#` 开头的量是 `mix` 自己刚算出来的那种。
fn ink_of(text: &str) -> Result<Rgba, String> {
    let text = text.trim();
    let (base, opacity) = match text.split_once('@') {
        Some((base, spec)) => (base, Some(spec)),
        None => (text, None),
    };
    // 两种写法都认：一个名字（`accent`、`text_dim`），或者一个已经写好的
    // 字面颜色（`mix` 算出来的那种，`#rrggbb` / `#rrggbbaa`）。
    let ink = if let Some(digits) = base.strip_prefix('#') {
        parse_hex(digits)
            .ok_or_else(|| format!("`{base}` 不是 `#rrggbb` 或 `#rrggbbaa`"))?
    } else {
        let Some(ink) = palette::get(base) else {
            let hint = nearest(base, &palette::NAMES)
                .map(|name| format!("，是不是 `{name}`？"))
                .unwrap_or_default();
            return Err(format!("没有叫 `{base}` 的颜色{hint}"));
        };
        ink
    };
    match opacity {
        None => Ok(ink),
        Some(spec) => match spec.trim().parse::<f32>() {
            Ok(alpha) if (0.0..=1.0).contains(&alpha) => {
                Ok(Rgba::with_alpha(ink.r, ink.g, ink.b, alpha))
            }
            _ => Err(format!("`@{spec}` 不是一个 0..1 的不透明度")),
        },
    }
}

/// Substitutes into one statement. `row` is the element to take from every run,
/// or `None` when the statement mentions only scalars.
fn render(
    text: &str,
    line: u32,
    col: u32,
    vars: &Vars,
    row: Option<usize>,
    font: &Font,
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
        // 两个值级别的东西：`pick( 条件, 这一个, 那一个 )` 取一个名字，
        // `mix( 甲, 乙, 量 )` 把两个颜色按量调成一个。它们都是这条语句自己的
        // 写法，不是算式里的函数——`$( … )` 里只有数，而这里的参数是名字。
        if let Some((close, arms)) = call_at(&chars, i, "pick") {
            match choose(&chars, &arms, line, col, vars, row, font) {
                Ok(text) => out.push_str(&text),
                Err(mut found) => diags.append(&mut found),
            }
            col += (close - i + 1) as u32;
            i = close + 1;
            continue;
        }
        if let Some((close, arms)) = call_at(&chars, i, "mix") {
            match blend(&chars, &arms, line, col, vars, row, font) {
                Ok(text) => out.push_str(&text),
                Err(mut found) => diags.append(&mut found),
            }
            col += (close - i + 1) as u32;
            i = close + 1;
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
        // `$( … )`: one expression, folded here, so the parser only sees a
        // number. Its brackets may nest; the first unbalanced `)` ends it.
        if chars.get(i) == Some(&'(') {
            let mut depth = 0i32;
            let mut close = None;
            let mut k = i;
            while k < chars.len() {
                match chars[k] {
                    '(' => depth += 1,
                    ')' => {
                        depth -= 1;
                        if depth == 0 {
                            close = Some(k);
                            break;
                        }
                    }
                    _ => {}
                }
                k += 1;
            }
            let Some(close) = close else {
                diags.push(Diag {
                    line: start.0,
                    col: start.1,
                    msg: "`$(` 的括号没有关上".to_string(),
                });
                break;
            };
            let expr: String = chars[i + 1..close].iter().collect();
            let at = (start.0, start.1 + 2);
            match computed(&expr, font, vars, row, at) {
                Ok(value) => out.push_str(&number(f64::from(value))),
                Err(mut found) => diags.append(&mut found),
            }
            col += (close - bang + 1) as u32;
            i = close + 1;
            continue;
        }
        let mut name = String::new();
        while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
            name.push(chars[i]);
            i += 1;
        }
        // `$says[$stage]` — the row a name picks out of a table. The bracket
        // holds one name (`$stage`), one field of the row this copy is on
        // (`$keys:mark`), or one bare word (`open`, `place.inner`); the row is
        // the one whose `key` is that word, and `:field` follows as usual.
        // Which row a picture wants is often a word the scene already had to
        // work out, so the whole table travels and the file says which row it
        // reads, instead of receiving that one row pre-assembled. A field is
        // what lets a table of keys read a second table: each copy of the
        // statement asks for the line its own row names.
        let mut select: Option<String> = None;
        if chars.get(i) == Some(&'[') {
            let open_at = i;
            let mut k = i + 1;
            let mut inner = String::new();
            while k < chars.len() && chars[k] != ']' {
                inner.push(chars[k]);
                k += 1;
            }
            let bracket_at = start.1 + (open_at - bang) as u32;
            if k >= chars.len() {
                diags.push(Diag {
                    line: start.0,
                    col: bracket_at,
                    msg: "`[` 没有关上：`$says[$stage]:strip`".to_string(),
                });
                break;
            }
            let inner = inner.trim();
            let key = match inner.strip_prefix('$') {
                Some(other) => {
                    let other = other.trim();
                    // `$keys:mark` — the field of the row this copy is on.
                    let (name, field) = match other.split_once(':') {
                        Some((name, field)) => (name.trim(), Some(field.trim())),
                        None => (other, None),
                    };
                    let Some(value) = vars.get(name) else {
                        diags.push(Diag {
                            line: start.0,
                            col: bracket_at,
                            msg: format!("`[` 里的 `${name}` 没有定值"),
                        });
                        break;
                    };
                    let value = match field {
                        None => Some(value.clone()),
                        Some(field) => {
                            let Some(at) = row else {
                                diags.push(Diag {
                                    line: start.0,
                                    col: bracket_at,
                                    msg: format!(
                                        "`[` 里的 `${name}:{field}` 是某一行的字段，这一条语句没有按行复制"
                                    ),
                                });
                                break;
                            };
                            let Some(one) = value.item(at) else {
                                diags.push(Diag {
                                    line: start.0,
                                    col: bracket_at,
                                    msg: format!("`${name}` 没有第 {} 项", at + 1),
                                });
                                break;
                            };
                            match field_of(one, Some(field)) {
                                Ok(one) => Some(one),
                                Err(why) => {
                                    diags.push(Diag {
                                        line: start.0,
                                        col: bracket_at,
                                        msg: format!("`${name}:{field}` {why}"),
                                    });
                                    break;
                                }
                            }
                        }
                    };
                    match value {
                        Some(Var::Word(word)) => word,
                        Some(Var::Text(text)) => text,
                        _ => {
                            diags.push(Diag {
                                line: start.0,
                                col: bracket_at,
                                msg: format!(
                                    "`[` 里的 `${other}` 要是一个词，不是一个数"
                                ),
                            });
                            break;
                        }
                    }
                }
                None => inner.to_string(),
            };
            if key.is_empty() {
                diags.push(Diag {
                    line: start.0,
                    col: bracket_at,
                    msg: "`[...]` 里是空的：要一个名字或一个词".to_string(),
                });
                break;
            }
            select = Some(key);
            i = k + 1;
        }
        // `$loci:p1` — the field of a row. The colon is part of the reference,
        // not of the name the scene bound, so `loci` stays one bag entry.
        let mut field = String::new();
        if chars.get(i) == Some(&':') {
            let colon_at = i;
            i += 1;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                field.push(chars[i]);
                i += 1;
            }
            if field.is_empty() {
                diags.push(Diag {
                    line: start.0,
                    col: start.1 + (colon_at - bang) as u32,
                    msg: "`:` 后面要一个字段名：`$loci:p1`".to_string(),
                });
                continue;
            }
        }
        col += (i - bang) as u32;
        if name.is_empty() {
            diags.push(Diag {
                line: start.0,
                col: start.1,
                msg: "`$` 后面要一个名字：`$left`、`$tick_line`，或者一段算式 `$( … )`"
                    .to_string(),
            });
            continue;
        }
        // The copy number, for a statement that is repeated.
        if name == COPY {
            if !field.is_empty() {
                diags.push(Diag {
                    line: start.0,
                    col: start.1,
                    msg: "`$i` 是第几份，不是一个记录".to_string(),
                });
                continue;
            }
            out.push_str(&number(row.map(|i| i as f64 + 1.0).unwrap_or(1.0)));
            continue;
        }
        let field = if field.is_empty() {
            None
        } else {
            Some(field.as_str())
        };
        // The reference as the author wrote it, for the diagnostic: `$loci:gap`.
        let shown = match field {
            Some(field) => format!("{name}:{field}"),
            None => name.clone(),
        };
        match vars.get(&name) {
            Some(value) => {
                // A bracket picks the row first; `:field` then reads it like
                // any other record.
                let value = match select.as_deref() {
                    Some(key) => match named_row(value, key) {
                        Ok(row) => row,
                        Err(why) => {
                            diags.push(Diag {
                                line: start.0,
                                col: start.1,
                                msg: format!("`${name}[{key}]` {why}"),
                            });
                            continue;
                        }
                    },
                    None => value.clone(),
                };
                let picked = match row {
                    Some(i) => value.item(i),
                    None => Some(value),
                };
                match picked {
                    Some(value) => match field_of(value, field)
                        .and_then(|value| value.literal(vars))
                    {
                        Ok(text) => out.push_str(&text),
                        Err(why) => diags.push(Diag {
                            line: start.0,
                            col: start.1,
                            msg: format!("变量 `${shown}` {why}"),
                        }),
                    },
                    None => diags.push(Diag {
                        line: start.0,
                        col: start.1,
                        msg: format!(
                            "变量 `${shown}` 没有第 {} 项",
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
            Var::Records(items) => Some(items.len()),
            _ => None,
        }
    }

    /// Element `i` of a run; a scalar is the same value everywhere.
    fn item(&self, i: usize) -> Option<Var> {
        match self {
            Var::Nums(items) => items.get(i).map(|n| Var::Num(f64::from(*n))),
            Var::Points(items) => items.get(i).map(|(x, y)| Var::Point(*x, *y)),
            Var::Texts(items) => items.get(i).cloned().map(Var::Text),
            Var::Words(items) => items.get(i).cloned().map(Var::Word),
            Var::Records(items) => items.get(i).cloned().map(Var::Record),
            scalar => Some(scalar.clone()),
        }
    }

    /// The figure source's spelling of this value.
    ///
    /// A number is written as a plain decimal the DSL's own lexer accepts. A
    /// text value is quoted, because `text` takes a string and the caller should
    /// not have to remember to bring the quotes. A text value's own `{name}`
    /// holes are filled here, with the same values the drawing reads
    /// ([`spell`]), so a sentence handed over as a template prints the numbers
    /// the figure has rather than a string some caller had to assemble.
    ///
    /// A number a scene computed is written **as itself** ([`exact`]), not at
    /// six places: the value may be printed rather than measured — `$gap`
    /// under a label — and how it rounds at two places depends on which side of
    /// the tie it sits, which six places forgets. Geometry narrows to `f32`
    /// after parsing, so the longer spelling costs the drawing nothing.
    fn literal(&self, vars: &Vars) -> Result<String, String> {
        match self {
            Var::Num(n) => Ok(exact(*n)),
            Var::Point(x, y) => Ok(format!(
                "({}, {})",
                number(f64::from(*x)),
                number(f64::from(*y))
            )),
            Var::Text(text) => quoted(&interpolate(text, vars)?),
            Var::Word(word) => bare(word),
            Var::Record(_) => {
                Err("是一条记录，要写 `$名字:字段` 取其中的一项".to_string())
            }
            Var::Nums(_)
            | Var::Points(_)
            | Var::Texts(_)
            | Var::Words(_)
            | Var::Records(_) => {
                Err("是一串值，只能出现在一条会被重复的语句里".to_string())
            }
        }
    }
}

/// Splits `$name:field` in two; a name with no colon has no field.
///
/// The colon lives in the reference, not in the variable's name, so a scene
/// binds `loci` once and the file says which column of it this statement wants.
fn split_field(name: &str) -> (&str, Option<&str>) {
    match name.split_once(':') {
        Some((base, field)) => (base, Some(field)),
        None => (name, None),
    }
}

/// The value one reference names: the field of a record, or the value itself.
///
/// A field on something that is not a record, and a record named without a
/// field, are both mistakes the author should hear about at the `$` — the
/// alternative is printing a row's first column by accident.
fn field_of(value: Var, field: Option<&str>) -> Result<Var, String> {
    match (value, field) {
        (Var::Record(row), Some(field)) => row.get(field).cloned().ok_or_else(|| {
            let names: Vec<&str> = row.keys().map(String::as_str).collect();
            format!(
                "是一条记录，没有 `{field}` 这一项（有：{}）",
                names.join(", ")
            )
        }),
        (Var::Record(_), None) => {
            Err("是一条记录，要写 `$名字:字段` 取其中的一项".to_string())
        }
        (value, None) => Ok(value),
        (_, Some(field)) => Err(format!("不是一个记录，没有 `:{field}`")),
    }
}

/// The row whose `key` is `key`, out of a table.
///
/// A table read by name rather than by position: the name is a word the scene
/// already carries (`$stage`), so which row it means is the drawing's question.
/// A miss lists the keys the table does have — the same courtesy [`field_of`]
/// shows for a misspelt field, and the reason a bracket does not quietly fall
/// back to the first row.
fn named_row(value: &Var, key: &str) -> Result<Var, String> {
    let Var::Records(rows) = value else {
        return Err("不是一张表，不能用 `[...]` 取行".to_string());
    };
    let found = rows
        .iter()
        .find(|row| matches!(row.get("key"), Some(Var::Word(word)) if word == key));
    match found {
        Some(row) => Ok(Var::Record(row.clone())),
        None => {
            let mut names: Vec<&str> = rows
                .iter()
                .filter_map(|row| match row.get("key") {
                    Some(Var::Word(word)) => Some(word.as_str()),
                    _ => None,
                })
                .collect();
            if names.is_empty() {
                return Err("这张表没有 `key` 一栏，按名字取不了行".to_string());
            }
            let total = names.len();
            names.truncate(8);
            let rest = if total > 8 {
                format!(" …（共 {total} 行）")
            } else {
                String::new()
            };
            Err(format!(
                "表里没有 `{key}` 这一行（有：{}{rest}）",
                names.join(", ")
            ))
        }
    }
}

/// A word as the DSL takes it: bare, and only what a key value may be.
///
/// A colour name and a hexadecimal colour both travel this way — `accent`,
/// `#6675942e` — which is why the check is about not breaking the statement
/// rather than about being an identifier.
fn bare(word: &str) -> Result<String, String> {
    if word.is_empty() {
        return Err("是一个空词".to_string());
    }
    if word.chars().any(|c| " \t\n;=\"()".contains(c)) {
        return Err("不是一个能裸写的词（颜色名、`mono` 这类）".to_string());
    }
    Ok(word.to_string())
}

/// A string as the DSL takes it: quoted, with no escapes.
fn quoted(text: &str) -> Result<String, String> {
    // The lexer has no escapes: a quote or a newline inside the value would
    // end the string somewhere the author did not.
    if text.contains('"') {
        return Err("里有一个引号，DSL 的字符串不能带引号".to_string());
    }
    if text.contains('\n') {
        return Err("里有换行，一行文案只能是一行".to_string());
    }
    Ok(format!("\"{text}\""))
}

/// A number a scene computed, written as itself.
///
/// The shortest decimal that reads back as the same `f64`, so the lexer gives
/// the drawing — and any label it prints — the value the scene had. [`number`]
/// keeps six places, which is enough for a length and no use at all to a number
/// that is about to be rounded to two: `0.045` sits on one side of that tie or
/// the other depending on the bits past the sixth place.
fn exact(n: f64) -> String {
    if !n.is_finite() {
        return "0".to_string();
    }
    // `Display` for `f64` prints the shortest round-tripping decimal and never
    // an exponent, which is exactly what the lexer reads.
    let text = format!("{n}");
    if text == "-0" { "0".to_string() } else { text }
}

/// A length as the DSL writes it: plain decimal, no exponent, six places.
///
/// The lexer takes digits and one dot, so `1e-3` is not a number it can read.
/// Six places is finer than a logical pixel matters and coarse enough that a
/// coordinate computed from a division does not walk out to seventeen digits.
fn number(n: f64) -> String {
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

/// A number as a sentence writes it: `digits` places after the point, trailing
/// zeroes dropped, and one place kept so a zero still reads `0.0` rather than
/// `0.` — which is what `fst::show` used to do in Rust.
///
/// Two places is the default because that is what a screen shows: `0.14` is a
/// reading, `0.1428571` is a number the reader has to round in their head.
/// A number at a fixed count of places, trailing zeros and all.
///
/// The counterpart of [`spell`], and the difference is the whole point: a
/// reading on a dial is `0.00`, not `0.0`, because a column of readings that
/// drops a zero per row is a column of different widths. A width is what
/// `spell` means; a dial is what this means.
pub fn placed(value: f64, digits: usize) -> String {
    if !value.is_finite() {
        return number(value);
    }
    format!("{:.*}", digits, value)
}

pub fn spell(value: f64, digits: usize) -> String {
    if !value.is_finite() {
        return number(value);
    }
    let mut text = format!("{:.*}", digits, value);
    // Keep at least one place after the point: `0.40` shortens to `0.4`, and
    // `0.00` to `0.0`.
    let keep = text.find('.').map(|dot| dot + 2).unwrap_or(text.len());
    while text.len() > keep && text.ends_with('0') {
        text.pop();
    }
    text
}

/// 图上共有几种"印法"，报错时整串说出来。
///
/// 每个名字各有它在等的屏：`p` 是 `fdr` 的二十个 p 值与三处截止线，`sci` 是
/// `evalue` 的期望次数，`si` 是 `spectrum` 的两个计数，`bases` 是 `evalue` 的
/// 库大小（Mb / Gb / Tb），`plain` 是 `codon` 氨基酸卡的五项测量值。五种都曾
/// 写在场景里（`fdr::show_p`、`evalue::scientific`、`spectrum::compact`、
/// `evalue::size`、`codon::trimmed`）——它们不是内容，是"这个数印成什么样"的
/// 规则，所以归语言（`docs/LESSONS.md` §179、§181）。`num`、`signed`、`tally`
/// 是后来补的三种"差额"：量出来的小数、带符号的份额、带符号的计数。`score` 与
/// `bits` 是同一件事的两种位数：半位分（`blosum` 十六格）与整位分（`profile`
/// 的价目表）。
pub const FORMATS: &str = "p/sci/si/bases/plain/num/signed/bits/score/tally";

/// 一个数按 `format=` 说的印法写出来。
///
/// 五种都比 `spell` 多知道一件事：这个数属于哪一类数量级。
///
/// - `p`：四舍五入到四位后去尾零；小于 `0.0001` 时四位会印成 `0`，那读起来
///   像"一个检验都没有"，所以改走指数（`1e-6`）。
/// - `sci`：`1e-3..1e2` 平写，小数位按指数定（越小的数印得越细），范围外
///   `1.1e-6`。这是"一个期望次数"：`0.0034` 有三位有效数字，`1.1e-6` 不必。
/// - `si`：`1.2M`、`12k`——一个计数写短，只到千与百万，因为再大就不是
///   `spectrum` 的数了。
/// - `bases`：`1.5 Tb`、`800 Mb`——碱基数按 Mb/Gb/Tb，整数不带 `.0`。
/// - `plain`：两位去尾零，整数不带点：`6`、`32.5`、`0.2`。卡片与句子表里的
///   测量值用它（`codon` 的氨基酸卡，§181）——它不是 `p`，因为这里没有
///   小到要换指数的那一类数，也不是 `spell`，因为 `6.0` 该读成 `6`。
/// - `num`：和 `plain` 同一件事，四位：一张表按概率加权相加出来的分数
///   （`0.0625`、`-0.5`、`0`）。两位会把这个数印成 `0.06`，而 `spell` 会把
///   整整一格（`-1`）印成 `-1.0`——它是量出来的，不是仪表读数。
/// - `signed`：三位，**符号常在**：`+0.250`、`-0.180`、`+0.000`。`ld` 的 D 与
///   它那个上下界用它：那个数"往哪边差"是它的一半意思，三位是份额的写法
///   （`decimals=3` 的正数没有加号，负号只在负的时候出现）。
/// - `score`：一位，**符号常在**：`+0.9`、`-2.1`、`+0.0`。`blosum` 的十六格
///   用它：一个对数几率分数看的是"比随机多多少"，所以符号是它的一半意思，
///   而两位小数在这个量上没有意义（分数本来就只有一位）。一次也没数到的对
///   没有分数可印，那一格是文案里的 `-inf`，不经过这里。
/// - `tally`：整数，**正号常在**：`+1`、`+0`、`-2`。`lambda` 格子里的分数用它：
///   那个数是一个计数之差，"偏好哪一边"比差多少更要说，而它没有小数位可留
///   （`signed` 会把它印成 `+1.000`）。零照 `{:+}` 的规矩印成 `+0`。
/// - `bits`：两位，**符号常在**：`+2.06`、`-0.26`、`+0.00`。`profile` 的价目表
///   与两条总分用它：一位价目太小（五档只差 0.74 一档）、三位比它的来源更准
///   （价目是百分之一位，第三位永远是 0），而符号是它的一半意思——这一列多给
///   还是少给。它与 `score` 是同一个意思的两种位数：`score` 是比随机多多少的
///   半位分（`blosum`），`bits` 是整位分。
pub fn printed(value: f64, form: &str) -> String {
    match form {
        "p" => {
            if !value.is_finite() {
                return number(value);
            }
            if value < 0.0001 {
                return format!("{value:.0e}");
            }
            let text = format!("{value:.4}");
            let trimmed = text.trim_end_matches('0').trim_end_matches('.');
            if trimmed.is_empty() || trimmed == "-0" {
                "0".to_owned()
            } else {
                trimmed.to_owned()
            }
        }
        "plain" => {
            if !value.is_finite() {
                return number(value);
            }
            let text = format!("{value:.2}");
            let trimmed = text.trim_end_matches('0').trim_end_matches('.');
            if trimmed.is_empty() || trimmed == "-0" {
                "0".to_owned()
            } else {
                trimmed.to_owned()
            }
        }
        "num" => {
            if !value.is_finite() {
                return number(value);
            }
            let text = format!("{value:.4}");
            let trimmed = text.trim_end_matches('0').trim_end_matches('.');
            if trimmed.is_empty() || trimmed == "-0" {
                "0".to_owned()
            } else {
                trimmed.to_owned()
            }
        }
        "signed" => {
            if !value.is_finite() {
                return number(value);
            }
            let sign = if value < 0.0 { '-' } else { '+' };
            format!("{sign}{:.3}", value.abs())
        }
        "score" => {
            if !value.is_finite() {
                return number(value);
            }
            let sign = if value < 0.0 { '-' } else { '+' };
            format!("{sign}{:.1}", value.abs())
        }
        "bits" => {
            if !value.is_finite() {
                return number(value);
            }
            let sign = if value < 0.0 { '-' } else { '+' };
            format!("{sign}{:.2}", value.abs())
        }
        "tally" => {
            if !value.is_finite() {
                return number(value);
            }
            let whole = value.round() as i64;
            if whole < 0 {
                format!("{whole}")
            } else {
                format!("+{whole}")
            }
        }
        "sci" => {
            if !value.is_finite() || value <= 0.0 {
                return "0".to_owned();
            }
            let exponent = value.log10().floor() as i32;
            if (-3..=2).contains(&exponent) {
                let places = (2 - exponent).max(0) as usize;
                let mut text = format!("{value:.places$}");
                while text.ends_with('0') {
                    text.pop();
                }
                if text.ends_with('.') {
                    text.pop();
                }
                text
            } else {
                format!("{:.1}e{exponent}", value / 10f64.powi(exponent))
            }
        }
        "si" => {
            if !value.is_finite() {
                return number(value);
            }
            if value >= 1_000_000.0 {
                format!("{:.1}M", value / 1e6)
            } else if value >= 1_000.0 {
                format!("{:.0}k", value / 1e3)
            } else {
                spell(value, 0)
            }
        }
        "bases" => {
            if !value.is_finite() {
                return number(value);
            }
            let (scaled, unit) = if value >= 1e12 {
                (value / 1e12, "Tb")
            } else if value >= 1e9 {
                (value / 1e9, "Gb")
            } else {
                (value / 1e6, "Mb")
            };
            // A whole number keeps no decimal: `2 Gb`, not `2.0 Gb`.
            let text = if (scaled - scaled.round()).abs() < 1e-9 {
                format!("{}", scaled.round() as i64)
            } else {
                format!("{scaled:.1}")
            };
            format!("{text} {unit}")
        }
        _ => spell(value, 2),
    }
}

/// Fills the `{name}` holes in a sentence from `vars`.
///
/// A hole is `{name}` — a number two places after the point, a text as it
/// stands — or `{name:digits}` for another count of places (`{index:0}` for a
/// whole number, `{ratio:3}` for a finer reading). A hole may also name one of
/// `FORMATS` instead of a count (`{p:p}`, `{hits:sci}`), because a sentence about
/// a p-value reads the same numbers the line beside it prints. Text values are
/// inserted as they stand: a sentence may name another sentence, and the inner
/// one is not opened a second time.
///
/// This is the same pass a `Var::Text` gets when it enters the figure, so a
/// sentence and the marks it talks about are spelled from one bag of values;
/// `copy::say` calls it too, for the lines that are said rather than drawn.
pub fn interpolate(text: &str, vars: &Vars) -> Result<String, String> {
    if !text.contains('{') {
        return Ok(text.to_owned());
    }
    let mut out = String::with_capacity(text.len() + 16);
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            return Err("里有一个 `{` 没有关上".to_string());
        };
        let hole = &after[..close];
        let (name, spec) = match hole.split_once(':') {
            Some((name, spec)) if FORMATS.split('/').any(|known| known == spec) => {
                (name, Some(Spec::Form(spec)))
            }
            Some((name, spec)) if spec.starts_with('.') => {
                let digits: usize = spec[1..].parse().map_err(|_| {
                    format!("里的 `{{{hole}}}` 要给一个位数或一种印法（{}）", FORMATS)
                })?;
                if digits > 6 {
                    return Err(format!("里的 `{{{hole}}}` 最多六位"));
                }
                (name, Some(Spec::Fixed(digits)))
            }
            Some((name, spec)) => {
                let digits: usize = spec.parse().map_err(|_| {
                    format!("里的 `{{{hole}}}` 要给一个位数或一种印法（{}）", FORMATS)
                })?;
                if digits > 6 {
                    return Err(format!("里的 `{{{hole}}}` 最多六位"));
                }
                (name, Some(Spec::Digits(digits)))
            }
            None => (hole, None),
        };
        match vars.get(name) {
            Some(Var::Num(n)) => out.push_str(&match spec {
                Some(Spec::Form(form)) => printed(*n, form),
                Some(Spec::Fixed(digits)) => placed(*n, digits),
                Some(Spec::Digits(digits)) => spell(*n, digits),
                None => spell(*n, 2),
            }),
            Some(Var::Text(text)) | Some(Var::Word(text)) => out.push_str(text),
            Some(_) => {
                return Err(format!(
                    "里的 `{{{name}}}` 是一串值，句子只收一个数或一句话"
                ));
            }
            None => return Err(format!("要 `{{{name}}}`，交上来的值里没有它")),
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

/// How a sentence's hole writes the number it names: a count of places, or one
/// of the four forms above.
enum Spec<'a> {
    /// `{x:2}` — at most this many places; trailing zeros drop.
    Digits(usize),
    /// `{x:.2}` — exactly this many; a dial reads `0.00`.
    Fixed(usize),
    Form(&'a str),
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

    fn record(pairs: &[(&str, Var)]) -> Record {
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
    fn a_variable_is_written_as_the_number_it_holds() {
        // 0.8 − 0.1 − 0.6 is 0.10000000000000003, not 0.1. Six places would
        // print `0.1`, and a label rounded from that would be rounding a
        // different number than the one the screen computed.
        let n = 0.8 - 0.1 - 0.6;
        let out = substitute("size=$n;", &vars(&[("n", Var::Num(n))])).expect("bound");
        assert_eq!(out, format!("size={n};"));
        assert_ne!(out, "size=0.1;");
        // A value that round-trips already is left short: a coordinate stays a
        // coordinate.
        assert_eq!(number_of("size=$n;"), "size=12;");
    }

    #[test]
    fn a_number_that_is_not_a_number_prints_nothing_useful() {
        assert_eq!(exact(f64::INFINITY), "0");
        assert_eq!(exact(f64::NAN), "0");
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

    /// `item` 的第二个参数是一条算式，不只是一个数：那一行常常是某个数已经
    /// 指着的行（光标下那一行、它后面那一行），让场景再交一份"只有这一行的
    /// 列"就是把同一个判据写两遍。
    #[test]
    fn an_item_is_named_by_a_number_the_figure_computes() {
        let rows = Var::Records(vec![
            record(&[("text", Var::Text("甲".to_string()))]),
            record(&[("text", Var::Text("乙".to_string()))]),
        ]);
        let out = substitute(
            "let at = $( $n - 1 );\nlet row = item( $rows, $at );\ntext (0, 0) $row:text;",
            &vars(&[("rows", rows), ("n", Var::Num(2.0))]),
        )
        .expect("bound");
        assert!(out.contains("\"乙\""), "{out}");
    }

    /// 越界说哪一列、要第几项；参数不是数，说它要一个数。
    #[test]
    fn an_item_says_what_it_could_not_find() {
        let rows =
            vars(&[("rows", Var::Records(vec![record(&[("k", Var::Num(1.0))])]))]);
        let found =
            substitute("let row = item( $rows, 3 );", &rows).expect_err("out of range");
        assert!(found[0].msg.contains("第 4 项"), "{found:?}");

        let found = substitute("let row = item( $rows, $missing );", &rows)
            .expect_err("no such name");
        assert!(found[0].msg.contains("第二个参数"), "{found:?}");
    }

    /// `$表[$词]:字段`：按名字取行。名字常常是场景已经算出来的词（阶段名），
    /// 所以整张表交过来、由图说读哪一行，而不是场景把那一行先挑好。
    #[test]
    fn a_bracket_picks_the_row_its_name_names() {
        let rows = || {
            Var::Records(vec![
                record(&[
                    ("key", Var::Word("ask".to_string())),
                    ("nar", Var::Text("问".to_string())),
                ]),
                record(&[
                    ("key", Var::Word("walk".to_string())),
                    ("nar", Var::Text("走".to_string())),
                ]),
            ])
        };
        let out = substitute(
            "text (0, 0) $says[$stage]:nar;",
            &vars(&[("says", rows()), ("stage", Var::Word("walk".to_string()))]),
        )
        .expect("bound");
        assert!(out.contains("\"走\""), "{out}");

        // 裸词也一样：名字已经是字面的时候不必绕一个变量。
        let out = substitute("text (0, 0) $says[walk]:nar;", &vars(&[("says", rows())]))
            .expect("bound");
        assert!(out.contains("\"走\""), "{out}");
    }

    /// 表里的键可以在按行复制时取当前行：一张表的 `name` 指的是另一张表的行。
    #[test]
    fn a_bracket_reads_the_key_of_the_row_it_is_on() {
        let keys = || {
            Var::Records(vec![
                record(&[("name", Var::Word("one".to_string()))]),
                record(&[("name", Var::Word("two".to_string()))]),
            ])
        };
        let lines = || {
            Var::Records(vec![
                record(&[
                    ("key", Var::Word("one".to_string())),
                    ("text", Var::Text("第一行".to_string())),
                ]),
                record(&[
                    ("key", Var::Word("two".to_string())),
                    ("text", Var::Text("第二行".to_string())),
                ]),
            ])
        };
        let out = substitute(
            "text (0, $ys) $lines[$keys:name]:text for 2;",
            &vars(&[
                ("keys", keys()),
                ("lines", lines()),
                ("ys", Var::Nums(vec![10.0, 20.0])),
            ]),
        )
        .expect("bound");
        // 每一份问的是它自己那一行，而不是第一行两次。
        assert!(out.contains("\"第一行\""), "{out}");
        assert!(out.contains("\"第二行\""), "{out}");
        assert_eq!(out.matches("text").count(), 2, "{out}");

        // 字段名拼错：报出来的是这一行有哪些字段，不是一个空键。
        let found = substitute(
            "text (0, $ys) $lines[$keys:nam]:text for 2;",
            &vars(&[
                ("keys", keys()),
                ("lines", lines()),
                ("ys", Var::Nums(vec![10.0, 20.0])),
            ]),
        )
        .expect_err("no field");
        assert!(found[0].msg.contains("name"), "{found:?}");
    }

    /// 按名字取行而没有这一行：说表里有哪些名字，不悄悄退回第一行。
    #[test]
    fn a_bracket_says_which_rows_the_table_has() {
        let rows = vars(&[(
            "says",
            Var::Records(vec![record(&[
                ("key", Var::Word("ask".to_string())),
                ("nar", Var::Text("问".to_string())),
            ])]),
        )]);
        let found =
            substitute("text (0, 0) $says[walk]:nar;", &rows).expect_err("no row");
        assert!(found[0].msg.contains("ask"), "{found:?}");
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

    /// A table row: several values that are one datum. Reading them by field
    /// keeps the row together — a scene builds one row, not six lists that must
    /// line up — and a statement says which column it wants.
    #[test]
    fn a_record_column_reads_one_field_per_copy() {
        let rows = vec![
            record(&[
                ("p1", Var::Num(0.8)),
                ("name", Var::Text("L01".to_string())),
            ]),
            record(&[
                ("p1", Var::Num(0.4)),
                ("name", Var::Text("L02".to_string())),
            ]),
        ];
        let out = substitute(
            "text ($x, 0) $loci:name; rect (0, 0) ($( $x * $loci:p1 ), 1);",
            &vars(&[("loci", Var::Records(rows)), ("x", Var::Num(10.0))]),
        )
        .expect("bound");
        assert_eq!(
            out,
            "text (10, 0) \"L01\"; text (10, 0) \"L02\"; \
             rect (0, 0) (8, 1); rect (0, 0) (4, 1);"
        );
    }

    #[test]
    fn a_row_is_not_a_value_a_slot_can_take() {
        let rows = vec![record(&[("p1", Var::Num(0.8))])];
        let whole =
            substitute("rect $loci (1, 1);", &vars(&[("loci", Var::Records(rows))]))
                .expect_err("a record is several values");
        assert!(whole[0].msg.contains("是一条记录"), "{}", whole[0].msg);

        let missing = substitute(
            "rect (0, 0) ($( $loci:p9 ), 1);",
            &vars(&[("loci", Var::Records(vec![record(&[("p1", Var::Num(0.8))])]))]),
        )
        .expect_err("no such field");
        assert!(missing[0].msg.contains("p9"), "{}", missing[0].msg);
        assert!(missing[0].msg.contains("p1"), "{}", missing[0].msg);

        let scalar =
            substitute("rect (0, 0) ($x:p1, 1);", &vars(&[("x", Var::Num(1.0))]))
                .expect_err("a number has no fields");
        assert!(scalar[0].msg.contains("不是一个记录"), "{}", scalar[0].msg);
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

    /// 字体的数跟着语言来（§2.12）：图不必被交一个度量，也不许自己再定一次。
    ///
    /// 这一条守的是"一个度量一处定义"——`0.335` 抄进文件时，换字体不会跟着走；而
    /// `$mono_half` 读的是渲染端也读的那张表。
    #[test]
    fn the_fonts_numbers_come_with_the_language() {
        let src = "text (0, $( $mono_half * 12 )) \"x\" mono;";
        let out = substitute(src, &Vars::new()).expect("the metric is bound");
        assert_eq!(out, "text (0, 4.02) \"x\" mono;");

        let shadow = substitute("let mono_half = 0.335;", &Vars::new())
            .expect_err("not the file's");
        assert!(
            shadow[0].msg.contains("前面已经定过一次"),
            "{}",
            shadow[0].msg
        );

        // 场景可以顶掉一个——这是测试钉住一个度量的方式，也是唯一的正经理由。
        let pinned =
            substitute(src, &vars(&[("mono_half", Var::Num(1.0))])).expect("bound");
        assert_eq!(pinned, "text (0, 12) \"x\" mono;");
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

    /// Two places is the default because that is what a screen shows; the
    /// point's last zero stays so a zero reads `0.0` and not `0.`.
    #[test]
    fn a_sentence_spells_a_number_the_way_the_screen_has_always() {
        assert_eq!(spell(0.14, 2), "0.14");
        assert_eq!(spell(0.4, 2), "0.4");
        assert_eq!(spell(0.0, 2), "0.0");
        assert_eq!(spell(3.0, 2), "3.0");
        assert_eq!(spell(10.0, 2), "10.0");
        assert_eq!(spell(0.1869, 2), "0.19");
        assert_eq!(spell(12.0, 0), "12");
        assert_eq!(spell(0.1869, 0), "0");
        assert_eq!(spell(0.1869, 3), "0.187");
    }

    /// The sentence and the drawing read one bag: the sentence carries the
    /// holes, the bag carries the numbers.
    #[test]
    fn a_text_value_has_its_holes_filled_from_the_same_bag() {
        let out = substitute(
            "text (0, 0) $line size=20;",
            &vars(&[
                (
                    "line",
                    Var::Text("第 {index:0} 个位点：差 {gap}".to_string()),
                ),
                ("index", Var::Num(3.0)),
                ("gap", Var::Num(0.08)),
            ]),
        )
        .expect("bound");
        assert_eq!(out, "text (0, 0) \"第 3 个位点：差 0.08\" size=20;");
    }

    /// A sentence may name another sentence — the report's last line names
    /// one of four verdicts — and the inner one is not opened again.
    #[test]
    fn a_hole_may_hold_a_sentence_that_has_no_holes_of_its_own() {
        let out = interpolate(
            "{ratio} 走完 {share:0}%：{verdict}",
            &vars(&[
                ("ratio", Var::Num(0.14)),
                ("share", Var::Num(34.0)),
                ("verdict", Var::Text("有一部分分化".to_string())),
            ]),
        )
        .expect("filled");
        assert_eq!(out, "0.14 走完 34%：有一部分分化");
    }

    /// A hole naming a column, or naming nothing, is a mistake the author
    /// should hear about where they wrote the `$`.
    #[test]
    fn a_hole_that_cannot_be_filled_is_reported_where_the_sentence_enters() {
        let missing = substitute(
            "text (0, 0) $line;",
            &vars(&[("line", Var::Text("{gap}".to_string()))]),
        )
        .expect_err("no value");
        assert!(missing[0].msg.contains("gap"), "{}", missing[0].msg);

        let column = substitute(
            "text (0, 0) $line;",
            &vars(&[
                ("line", Var::Text("{gap}".to_string())),
                ("gap", Var::Nums(vec![0.1, 0.2])),
            ]),
        )
        .expect_err("a column is not one number");
        assert!(column[0].msg.contains("一串值"), "{}", column[0].msg);
    }

    #[test]
    fn a_hole_asks_for_a_whole_number_with_a_zero() {
        let diags = interpolate("{gap:x}", &vars(&[("gap", Var::Num(0.5))]))
            .expect_err("not a count of places");
        assert!(diags.contains("位数"), "{diags}");
        let too_fine = interpolate("{gap:7}", &vars(&[("gap", Var::Num(0.5))]))
            .expect_err("finer than a screen");
        assert!(too_fine.contains("最多六位"), "{too_fine}");
    }

    /// 一句话里的数与它旁边那一行印法相同：p 值句读 `{p:p}`，计数句读 `{n:si}`。
    #[test]
    fn a_hole_may_name_one_of_the_forms() {
        let bag = vars(&[
            ("p", Var::Num(0.00002)),
            ("flat", Var::Num(0.0025)),
            ("hits", Var::Num(0.003361)),
            ("n", Var::Num(1234567.0)),
            ("db", Var::Num(1.5e12)),
            ("weight", Var::Num(6.0)),
            ("share", Var::Num(32.5)),
        ]);
        assert_eq!(
            interpolate("{p:p} · {flat:p} · {hits:sci} · {n:si} · {db:bases}", &bag)
                .unwrap(),
            "2e-5 · 0.0025 · 0.00336 · 1.2M · 1.5 Tb"
        );
        // 卡片那一类：整数不带点，半格留着。
        assert_eq!(
            interpolate("{weight:plain} · {share:plain}", &bag).unwrap(),
            "6 · 32.5"
        );
        // 印法名与位数的位置是同一个，写错一个要说清楚两种都收。
        let wrong = interpolate("{p:percent}", &bag).expect_err("no such form");
        assert!(wrong.contains("印法"), "{wrong}");
    }

    /// 一句话里的数也有两种读法：`{x:2}` 是最多两位（0.5 印 `0.5`），
    /// `{x:.2}` 是就两位（0.5 印 `0.50`）。账本那句与表盘那一列用同一个说法。
    /// 句子里的差额：`{d:signed}` 与图里的 `format=signed` 同一个出口。
    #[test]
    fn a_hole_can_keep_its_sign() {
        let bag = vars(&[("d", Var::Num(-0.18)), ("z", Var::Num(0.0))]);
        assert_eq!(interpolate("D = {d:signed}", &bag).unwrap(), "D = -0.180");
        assert_eq!(interpolate("D = {z:signed}", &bag).unwrap(), "D = +0.000");
    }

    /// 一个对数几率分数：一位、符号常在——`0` 是"与随机一样"，不是"没数到"。
    #[test]
    fn a_score_keeps_one_place_and_says_minus_infinity() {
        let bag = vars(&[
            ("up", Var::Num(0.94)),
            ("down", Var::Num(-2.1)),
            ("flat", Var::Num(0.0)),
        ]);
        assert_eq!(interpolate("{up:score}", &bag).unwrap(), "+0.9");
        assert_eq!(interpolate("{down:score}", &bag).unwrap(), "-2.1");
        assert_eq!(interpolate("{flat:score}", &bag).unwrap(), "+0.0");
    }

    /// 一个整位分：两位、符号常在。`profile` 的价目只到百分之一位，第三位
    /// 永远是 0——`signed` 会把每一格印成 `+2.060`。
    #[test]
    fn a_bit_score_keeps_two_places_and_its_sign() {
        let bag = vars(&[
            ("top", Var::Num(2.06)),
            ("miss", Var::Num(-0.26)),
            ("lev", Var::Num(0.0)),
        ]);
        assert_eq!(interpolate("{top:bits}", &bag).unwrap(), "+2.06");
        assert_eq!(interpolate("{miss:bits}", &bag).unwrap(), "-0.26");
        // 零是"这一列四票都不给这个字母"，不是"没量到"：它照样带正号。
        assert_eq!(interpolate("{lev:bits}", &bag).unwrap(), "+0.00");
    }

    /// 一句话里的数也有两种读法：`{x:2}` 是最多两位（0.5 印 `0.5`），
    /// `{x:.2}` 是就两位（0.5 印 `0.50`）。账本那句与表盘那一列用同一个说法。
    #[test]
    fn a_hole_can_keep_its_places_the_way_a_dial_does() {
        let bag = vars(&[
            ("half", Var::Num(0.5)),
            ("one", Var::Num(1.0)),
            ("third", Var::Num(0.3333)),
        ]);
        assert_eq!(
            interpolate("{half:2} · {half:.2}", &bag).unwrap(),
            "0.5 · 0.50"
        );
        assert_eq!(
            interpolate("{one:2} · {one:.2}", &bag).unwrap(),
            "1.0 · 1.00"
        );
        assert_eq!(
            interpolate("{third:.3} · {third:3}", &bag).unwrap(),
            "0.333 · 0.333"
        );
        // `.` 后面只能跟位数：写个别的字，两种写法都要在报错里点名。
        let diags = interpolate("{half:.x}", &bag).expect_err("not a count of places");
        assert!(diags.contains("位数") && diags.contains("印法"), "{diags}");
        let too_fine = interpolate("{half:.7}", &bag).expect_err("finer than a screen");
        assert!(too_fine.contains("最多六位"), "{too_fine}");
    }

    /// 一页自己定的数能从编译结果里读回来：`let` 是版面做的决定，读它的人
    /// 不该再抄一份。
    #[test]
    fn a_page_hands_back_the_numbers_it_defined() {
        let (text, lets) = substitute_lets(
            "let half = $( $w * 0.5 );\nrect (0, 0) (1, $half);",
            &vars(&[("w", Var::Num(80.0))]),
        )
        .expect("bound");
        // `let` 那一行留一个空行占位（诊断要按原行号指），所以两头去空白。
        assert_eq!(text.trim(), "rect (0, 0) (1, 40);");
        assert_eq!(lets.get("half"), Some(&Var::Num(40.0)));
        // 一摞数也是一条 `let`，读回来还是那一摞。
        let (_, lets) = substitute_lets("let row = $( $i * 2 ) for 3;", &Vars::new())
            .expect("a run of three");
        assert_eq!(lets.get("row"), Some(&Var::Nums(vec![2.0, 4.0, 6.0])));
    }

    /// 交出去的那袋数不是这一页写的，读回来不该有它们；字体的五个度量也一样
    /// ——问"这一页决定了什么"，不能听见自己刚才说的话。
    #[test]
    fn the_bag_and_the_font_are_not_the_page_s_own_numbers() {
        let (_, lets) = substitute_lets(
            "let half = $( $ui_half * 2 );",
            &vars(&[("w", Var::Num(80.0))]),
        )
        .expect("the metric is bound");
        assert_eq!(
            lets.get("half"),
            Some(&Var::Num(f64::from(
                crate::font::Face::Ui.half(Font::builtin()) * 2.0,
            )))
        );
        assert!(
            !lets.contains_key("w"),
            "the caller's bag is not the page's"
        );
        assert!(!lets.contains_key("ui_half"));
    }
}
