//! 算式：`let` 与 `$( … )` 里的 `+ - * / min max clamp abs round floor ceil`，
//! 以及 `sin cos atan2 sqrt`。
//!
//! 这门语言仍然是数据。算式**在解析前**就折成一个数：`$( 62 + 20 )` 到了语法树里
//! 只有 `82`，到了 IR 里还是 `82`，SVG 里也是 `82`。所以三道代价都不存在——
//! 字体子集扫到的仍是字面量（不扫算式，算式里本来也只有数），诊断仍指向作者写的
//! 那一行那一列，`svg(ir)` 与读入端仍一一对应。
//!
//! 加的是一条判据清楚的边界：**能算的只有数，不能有名字、条件和循环**。图要由人来
//! 改时（版面写在 `figure.hxs` 里），总得有一个地方能写 `(1600 - 62 - 74 - 92) / 2`；
//! 让人心算，就是把算术从一门会报错的语言搬进草稿纸。见 `docs/HELIXSVG.md` §2.9.1。
//!
//! 角度一律是**度**：`wedge from=` 是度，`rotate=` 是度，`sin`/`cos` 收的也是度，
//! `atan2` 还的也是度。作者不该为了一个圆的切分去记 6.283。算式内部按 `f64` 求三角，
//! 折回 `f32` 时整角（30°、45°、60°）就落回 0.5、0.7071、0.866 这些该有的数上。

use std::fmt;

use crate::font::Font;

/// 一处算式错误：`at` 是算式里的第几个字符（从 0 起）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fail {
    /// 出错的字符位置。
    pub at: usize,
    /// 错在哪儿，以及该写什么。
    pub msg: String,
}

impl Fail {
    fn new(at: usize, msg: impl Into<String>) -> Self {
        Self {
            at,
            msg: msg.into(),
        }
    }
}

impl fmt::Display for Fail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.msg)
    }
}

/// 把 `src` 折成一个数。`lookup` 收 `$名字` 与位置，它决定这个名字是几，或者为什么
/// 不是数——一个算式自己不知道 `$bar_width` 是多少，也不该知道。`words` 是同一件事
/// 对一句话那一侧的答法：`width( $copy:label, $size )` 要的是那句话本身，不是它的值。
pub fn eval(
    src: &str,
    font: &Font,
    lookup: &mut dyn FnMut(&str, usize) -> Result<f32, String>,
    words: &mut dyn FnMut(&str, usize) -> Result<String, String>,
) -> Result<f32, Fail> {
    let mut parser = Parser {
        chars: src.chars().collect(),
        pos: 0,
        font,
        lookup,
        words,
    };
    let value = parser.value()?;
    parser.space();
    if parser.pos < parser.chars.len() {
        let rest: String = parser.chars[parser.pos..].iter().take(12).collect();
        return Err(Fail::new(
            parser.pos,
            format!("算式在这里就结束了，后面还有 `{rest}`"),
        ));
    }
    if !value.is_finite() {
        return Err(Fail::new(0, "算式没有得到一个有限的数"));
    }
    Ok(value)
}

/// 全部函数名，报错时整串说出来。
///
/// `sin`/`cos` 收度、`atan2` 还度，与 `wedge from=`、`rotate=` 同一个单位；`sqrt` 与
/// `abs` 是长度那一类。`ln`/`log10`/`exp` 是对数轴那一类：一条 p 值轴、一条期望
/// 次数轴、一条测序深度轴都是"按十进位等距"的，位置是 `log10` 之后才成比例，而
/// 图上没有第二条式子能替代它（`fdr`、`evalue`、`spectrum` 三屏都在等，见
/// `docs/LESSONS.md` §179）。`width` 是唯一收**一句话**的函数：一行字接着另一行字
/// 画时，起点等于前一句的宽（`net` 的"空位"与它后面那串空位，§207）。没有 `tan`、
/// 没有 `asin`：图里还没有一句话需要它们，加了就是一份没人读的名单（§175）。
const FUNCTIONS: &str =
    "min/max/clamp/abs/round/floor/ceil/sin/cos/atan2/sqrt/ln/log10/exp/width";

/// 递归下降：`value` 管或，`and` 管与，`cmp` 管比较，`sum` 管加减，`term` 管乘除，
/// `unary` 管负号，`primary` 管数与括号。
///
/// 比较与逻辑是**给值位置用的**：`fill = pick( $a > $b, match, miss );` 里的条件
/// 就是一条算式。它们只产出 0 与 1（§182），所以"真"不是一个新的类型，是一个数。
struct Parser<'a> {
    chars: Vec<char>,
    pos: usize,
    font: &'a Font,
    lookup: &'a mut dyn FnMut(&str, usize) -> Result<f32, String>,
    words: &'a mut dyn FnMut(&str, usize) -> Result<String, String>,
}

impl Parser<'_> {
    fn space(&mut self) {
        while self.pos < self.chars.len() && self.chars[self.pos].is_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&mut self) -> Option<char> {
        self.space();
        self.chars.get(self.pos).copied()
    }

    /// `||`：两臂都已被求值（没有副作用，所以不必短路），真为 1。
    fn value(&mut self) -> Result<f32, Fail> {
        let mut out = self.and()?;
        while self.peek() == Some('|') && self.chars.get(self.pos + 1) == Some(&'|') {
            self.pos += 2;
            let rhs = self.and()?;
            out = truth(out != 0.0 || rhs != 0.0);
        }
        Ok(out)
    }

    /// `&&`：真为 1。
    fn and(&mut self) -> Result<f32, Fail> {
        let mut out = self.cmp()?;
        while self.peek() == Some('&') && self.chars.get(self.pos + 1) == Some(&'&') {
            self.pos += 2;
            let rhs = self.cmp()?;
            out = truth(out != 0.0 && rhs != 0.0);
        }
        Ok(out)
    }

    /// 一次比较，`< <= > >= == !=`。只认一次：`a < b < c` 后面剩下 `< c`，会
    /// 报"算式在这里就结束了"，而不是悄悄拿 0/1 再比一次。
    fn cmp(&mut self) -> Result<f32, Fail> {
        let out = self.sum()?;
        let next = self.chars.get(self.pos + 1).copied();
        let (mut op, mut width) = match self.peek() {
            Some('<') => ("<", 1),
            Some('>') => (">", 1),
            Some('=') if next == Some('=') => ("==", 2),
            Some('!') if next == Some('=') => ("!=", 2),
            _ => return Ok(out),
        };
        if width == 1 && self.chars.get(self.pos + 1) == Some(&'=') {
            op = match op {
                "<" => "<=",
                _ => ">=",
            };
            width = 2;
        }
        self.pos += width;
        let rhs = self.sum()?;
        Ok(truth(match op {
            "<" => out < rhs,
            "<=" => out <= rhs,
            ">" => out > rhs,
            ">=" => out >= rhs,
            "==" => out == rhs,
            _ => out != rhs,
        }))
    }

    fn sum(&mut self) -> Result<f32, Fail> {
        let mut out = self.term()?;
        loop {
            match self.peek() {
                Some('+') => {
                    self.pos += 1;
                    out += self.term()?;
                }
                Some('-') => {
                    self.pos += 1;
                    out -= self.term()?;
                }
                _ => return Ok(out),
            }
        }
    }

    fn term(&mut self) -> Result<f32, Fail> {
        let mut out = self.unary()?;
        loop {
            match self.peek() {
                Some('*') => {
                    self.pos += 1;
                    out *= self.unary()?;
                }
                Some('/') => {
                    let at = self.pos;
                    self.pos += 1;
                    let rhs = self.unary()?;
                    if rhs == 0.0 {
                        return Err(Fail::new(at, "除以 0"));
                    }
                    out /= rhs;
                }
                _ => return Ok(out),
            }
        }
    }

    fn unary(&mut self) -> Result<f32, Fail> {
        match self.peek() {
            Some('-') => {
                self.pos += 1;
                Ok(-self.unary()?)
            }
            Some('+') => {
                self.pos += 1;
                self.unary()
            }
            _ => self.primary(),
        }
    }

    fn primary(&mut self) -> Result<f32, Fail> {
        let at = self.pos;
        // `$( … )` is a group: it may wrap a whole expression, here or in a
        // `let`, and it costs nothing extra to read it as one.
        if self.chars.get(self.pos) == Some(&'$')
            && self.chars.get(self.pos + 1) == Some(&'(')
        {
            self.pos += 1;
        }
        match self.peek() {
            Some('(') => {
                self.pos += 1;
                let value = self.value()?;
                if self.peek() != Some(')') {
                    return Err(Fail::new(at, "括号没有关上"));
                }
                self.pos += 1;
                Ok(value)
            }
            Some('$') => {
                self.pos += 1;
                let name = self.name();
                if name.is_empty() {
                    return Err(Fail::new(at, "`$` 后面要一个名字"));
                }
                (self.lookup)(&name, at).map_err(|msg| Fail::new(at, msg))
            }
            Some(c) if c.is_ascii_digit() || c == '.' => self.number(),
            Some(c) if c.is_alphabetic() => self.call(),
            Some(c) => Err(Fail::new(at, format!("算式里没有 `{c}` 这个写法"))),
            None => Err(Fail::new(at, "算式没写完")),
        }
    }

    /// `width( $一句话, 字号 )`：这一行的宽，按字体表算，不是估的。
    ///
    /// 第一个参数是一句话，不是数，所以它不走 `value()`：这里只认 `$名字`
    /// （`$copy:label` 这种带冒号的也是一个名字），由 `words` 取出那句话。
    /// 一句话接着另一句话画时，后一句的起点就是前一句的宽加上一个缝——
    /// 那是版面里唯一一个"只有字体知道"的数。
    fn width_of_a_line(&mut self, at: usize) -> Result<f32, Fail> {
        let opening = self.pos;
        if self.peek() != Some('$') {
            return Err(Fail::new(
                opening,
                "`width` 的第一个参数要一句话，写成 `$名字`（比如 `$copy:label`）",
            ));
        }
        self.pos += 1;
        let name_at = self.pos;
        let name = self.name();
        if name.is_empty() {
            return Err(Fail::new(name_at, "`$` 后面要一个名字"));
        }
        let text =
            (self.words)(&name, name_at).map_err(|msg| Fail::new(name_at, msg))?;
        if self.peek() != Some(',') {
            return Err(Fail::new(at, "`width` 要两个参数：一句话与它的字号"));
        }
        self.pos += 1;
        let size = self.value()?;
        if self.peek() != Some(')') {
            return Err(Fail::new(at, "`width` 只收一句话与一个字号"));
        }
        self.pos += 1;
        Ok(crate::font::Face::Ui.width(self.font, &text, size))
    }

    fn name(&mut self) -> String {
        let mut name = String::new();
        while self.pos < self.chars.len()
            && (self.chars[self.pos].is_alphanumeric() || self.chars[self.pos] == '_')
        {
            name.push(self.chars[self.pos]);
            self.pos += 1;
        }
        // `$loci:p1` — the field of a row — is one name here; which value that
        // is, the caller decides, the same split the substitution pass makes.
        if self.chars.get(self.pos) == Some(&':') {
            let mut field = String::new();
            let mut k = self.pos + 1;
            while k < self.chars.len()
                && (self.chars[k].is_alphanumeric() || self.chars[k] == '_')
            {
                field.push(self.chars[k]);
                k += 1;
            }
            if !field.is_empty() {
                name.push(':');
                name.push_str(&field);
                self.pos = k;
            }
        }
        name
    }

    fn number(&mut self) -> Result<f32, Fail> {
        let at = self.pos;
        let mut text = String::new();
        while self.pos < self.chars.len()
            && (self.chars[self.pos].is_ascii_digit() || self.chars[self.pos] == '.')
        {
            text.push(self.chars[self.pos]);
            self.pos += 1;
        }
        text.parse()
            .map_err(|_| Fail::new(at, format!("`{text}` 不是一个数")))
    }

    fn call(&mut self) -> Result<f32, Fail> {
        let at = self.pos;
        let name = self.name();
        if self.peek() != Some('(') {
            return Err(Fail::new(
                at,
                format!(
                    "算式里没有 {name}；要取变量写 `${name}`，要函数写 {}",
                    FUNCTIONS
                ),
            ));
        }
        self.pos += 1;
        if name == "width" {
            return self.width_of_a_line(at);
        }
        let mut args = Vec::new();
        loop {
            args.push(self.value()?);
            match self.peek() {
                Some(',') => self.pos += 1,
                Some(')') => {
                    self.pos += 1;
                    break;
                }
                _ => return Err(Fail::new(at, format!("`{name}(` 的括号没有关上"))),
            }
        }
        let wanted = match name.as_str() {
            "min" | "max" | "atan2" => 2,
            "clamp" => 3,
            "abs" | "round" | "floor" | "ceil" | "sin" | "cos" | "sqrt" => 1,
            "ln" | "log10" | "exp" => 1,
            _ => {
                return Err(Fail::new(
                    at,
                    format!("没有叫 `{name}` 的函数，只有 {}", FUNCTIONS),
                ));
            }
        };
        if args.len() != wanted {
            return Err(Fail::new(
                at,
                format!("`{name}` 要 {wanted} 个参数，这里给了 {}", args.len()),
            ));
        }
        Ok(match name.as_str() {
            "min" => args[0].min(args[1]),
            "max" => args[0].max(args[1]),
            "clamp" => {
                let (value, low, high) = (args[0], args[1], args[2]);
                if low > high {
                    return Err(Fail::new(at, "`clamp` 的下界比上界大"));
                }
                if value < low {
                    low
                } else if value > high {
                    high
                } else {
                    value
                }
            }
            "abs" => args[0].abs(),
            "round" => args[0].round(),
            "floor" => args[0].floor(),
            "ceil" => args[0].ceil(),
            "sin" => degrees(args[0]).sin() as f32,
            "cos" => degrees(args[0]).cos() as f32,
            "atan2" => {
                let (y, x) = (f64::from(args[0]), f64::from(args[1]));
                if y == 0.0 && x == 0.0 {
                    return Err(Fail::new(at, "`atan2` 的原点没有方向"));
                }
                y.atan2(x).to_degrees() as f32
            }
            "sqrt" => {
                let radicand = args[0];
                if radicand < 0.0 {
                    return Err(Fail::new(at, "`sqrt` 不能开负数"));
                }
                f64::from(radicand).sqrt() as f32
            }
            "ln" | "log10" => {
                let value = args[0];
                if value <= 0.0 {
                    return Err(Fail::new(at, format!("`{name}` 不能取 0 或负数")));
                }
                let base = f64::from(value);
                let out = if name == "ln" {
                    base.ln()
                } else {
                    base.log10()
                };
                out as f32
            }
            _ => {
                let out = f64::from(args[0]).exp() as f32;
                if !out.is_finite() {
                    return Err(Fail::new(at, "`exp` 溢出了，图里放不下这个数"));
                }
                out
            }
        })
    }
}

/// 一个判断的结果：真是 1，假是 0。
///
/// 这门语言没有布尔类型，也不需要一个：真值只用在两个地方——乘上一个数
/// （`0.07 * ( $kept > 0 )` 是"有保留才有底色"），或者交给 `pick` 选一个值。
/// 两种用法都只认"是不是零"，所以 1 与 0 就够了。
fn truth(holds: bool) -> f32 {
    if holds { 1.0 } else { 0.0 }
}

/// 度换弧度，按 `f64` 算：`sin(30)` 折回 `f32` 正好是 0.5，而不是 0.49999997。
fn degrees(value: f32) -> f64 {
    f64::from(value).to_radians()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 不算变量的算式：运算符优先级、括号、负号、函数。
    fn plain(src: &str) -> Result<f32, Fail> {
        let mut no_number = |name: &str, _: usize| {
            Err::<f32, String>(format!("没有给 `$` 变量 `{name}` 定值"))
        };
        let mut no_text = |name: &str, _: usize| {
            Err::<String, String>(format!("没有给 `$` 变量 `{name}` 定值"))
        };
        eval(src, Font::builtin(), &mut no_number, &mut no_text)
    }

    /// 比较产出 1 与 0，逻辑收的也是同一个真值：图里没有布尔，只有一个数。
    #[test]
    fn a_comparison_is_one_or_zero() {
        assert_eq!(plain("2 < 3").unwrap(), 1.0);
        assert_eq!(plain("2 > 3").unwrap(), 0.0);
        assert_eq!(plain("3 <= 3").unwrap(), 1.0);
        assert_eq!(plain("3 >= 4").unwrap(), 0.0);
        assert_eq!(plain("3 == 3").unwrap(), 1.0);
        assert_eq!(plain("3 != 3").unwrap(), 0.0);
        // 比较比四则低：两边先算完再比。
        assert_eq!(plain("1 + 1 == 2").unwrap(), 1.0);
        assert_eq!(plain("2 * 3 > 5").unwrap(), 1.0);
        assert_eq!(plain("-1 < 0").unwrap(), 1.0);
        // 与、或收两个真值，和 C 一样不短路 —— 这里没有副作用可省。
        assert_eq!(plain("1 < 2 && 2 < 3").unwrap(), 1.0);
        assert_eq!(plain("1 < 2 && 3 < 2").unwrap(), 0.0);
        assert_eq!(plain("1 < 2 || 3 < 2").unwrap(), 1.0);
        assert_eq!(plain("1 > 2 || 3 > 4").unwrap(), 0.0);
        // 真值就是一个数：可以乘、可以当条件。
        assert_eq!(plain("0.07 * (4 > 0)").unwrap(), 0.07);
        assert_eq!(plain("0.07 * (0 > 0)").unwrap(), 0.0);
    }

    /// 比较不连写：`a < b < c` 是作者的笔误，不是"再比一次"。
    #[test]
    fn a_comparison_does_not_chain() {
        let fail = plain("1 < 2 < 3").unwrap_err();
        assert!(fail.msg.contains("后面还有"), "{}", fail.msg);
    }

    #[test]
    fn arithmetic_folds_the_way_a_reader_writes_it() {
        assert_eq!(plain("(1600 - 62 - 74 - 92) / 2").unwrap(), 686.0);
        assert_eq!(plain("2 + 3 * 4").unwrap(), 14.0);
        assert_eq!(plain("(2 + 3) * 4").unwrap(), 20.0);
        assert_eq!(plain("-3 + 1").unwrap(), -2.0);
        assert_eq!(plain("2 - -3").unwrap(), 5.0);
        assert_eq!(plain(" 7 ").unwrap(), 7.0);
        assert_eq!(plain("0.5 * 4").unwrap(), 2.0);
    }

    #[test]
    fn the_functions_are_the_ones_a_layout_needs() {
        assert_eq!(plain("max(80, 30)").unwrap(), 80.0);
        assert_eq!(plain("min(80, 30)").unwrap(), 30.0);
        assert_eq!(plain("clamp(4, 16, 30)").unwrap(), 16.0);
        assert_eq!(plain("clamp(40, 16, 30)").unwrap(), 30.0);
        assert_eq!(plain("clamp(20, 16, 30)").unwrap(), 20.0);
        assert_eq!(plain("round(2.6)").unwrap(), 3.0);
        assert_eq!(plain("floor(2.6)").unwrap(), 2.0);
        assert_eq!(plain("ceil(2.2)").unwrap(), 3.0);
        assert_eq!(plain("abs(-2.5)").unwrap(), 2.5);
        assert_eq!(plain("max(80, 30) + 1").unwrap(), 81.0);
    }

    #[test]
    fn a_name_comes_from_the_caller_and_nowhere_else() {
        let mut vars = std::collections::BTreeMap::new();
        vars.insert("left", 100.0f32);
        vars.insert("width", 24.0f32);
        let mut no_text =
            |name: &str, _: usize| Err::<String, String>(format!("没有一句话 `{name}`"));
        let value = eval(
            "($left - 4) / $width",
            Font::builtin(),
            &mut |name, _| {
                vars.get(name)
                    .copied()
                    .ok_or_else(|| format!("没有给 `$` 变量 `{name}` 定值"))
            },
            &mut no_text,
        )
        .unwrap();
        assert_eq!(value, 4.0);
    }

    #[test]
    fn a_mistake_says_where_and_what_to_write() {
        assert_eq!(plain("1 / 0").unwrap_err().at, 2);
        assert!(plain("1 / 0").unwrap_err().msg.contains("除以 0"));
        assert!(plain("2 +").unwrap_err().msg.contains("没写完"));
        assert!(plain("(2 + 3").unwrap_err().msg.contains("括号没有关上"));
        assert!(plain("2 3").unwrap_err().msg.contains("后面还有"));
        assert!(
            plain("clamp(1, 2)")
                .unwrap_err()
                .msg
                .contains("要 3 个参数")
        );
        assert!(plain("clamp(1, 3, 2)").unwrap_err().msg.contains("下界"));
        assert!(plain("tan(45)").unwrap_err().msg.contains("没有叫 `tan`"));
        assert!(plain("sin(1, 2)").unwrap_err().msg.contains("要 1 个参数"));
        assert!(plain("sqrt(-1)").unwrap_err().msg.contains("负数"));
        assert!(plain("atan2(0, 0)").unwrap_err().msg.contains("原点"));
        assert!(plain("width * 2").unwrap_err().msg.contains("`$width`"));
        assert!(plain("2 # 3").unwrap_err().msg.contains("后面还有"));
    }

    /// 一句话的宽出自字体表：一个汉字一格，因此两个字在 13.5 上正好 27；
    /// 拉丁字母按各自的宽，所以同一句话不能用"字数乘字号"去估。
    #[test]
    fn a_line_is_as_wide_as_its_face_says() {
        let mut words = |name: &str, _: usize| -> Result<String, String> {
            match name {
                "copy:label" => Ok("空位".to_string()),
                "copy:word" => Ok("free".to_string()),
                other => Err(format!("没有一句话 `{other}`")),
            }
        };
        let mut no_number = |name: &str, _: usize| {
            Err::<f32, String>(format!("没有给 `$` 变量 `{name}` 定值"))
        };
        let mut width =
            |src: &str| eval(src, Font::builtin(), &mut no_number, &mut words);

        assert_eq!(width("width( $copy:label, 13.5 )").unwrap(), 27.0);
        let free = width("width( $copy:word, 13.5 )").unwrap();
        assert!((free - 22.572).abs() < 0.01, "{free}");
        // 它是个数，能和别的数一起用：后一句从前一句的右边起。
        let after = width("width( $copy:label, 13.5 ) + 18").unwrap();
        assert_eq!(after, 45.0);
        // 第一个参数必须是一句话，第二个必须是字号。
        assert!(
            width("width( 13.5, 13.5 )")
                .unwrap_err()
                .msg
                .contains("要一句话")
        );
        assert!(
            width("width( $copy:label )")
                .unwrap_err()
                .msg
                .contains("两个参数")
        );
        assert!(
            width("width( $copy:label, 13.5, 2 )")
                .unwrap_err()
                .msg
                .contains("只收一句话")
        );
        assert!(
            width("width( $copy:missing, 13.5 )")
                .unwrap_err()
                .msg
                .contains("没有一句话")
        );
    }

    /// 角度是度：一个圆的切分写在图里时，作者数的是 90、45、5.625，不是 1.5708。
    #[test]
    fn the_angles_are_degrees_and_the_whole_ones_come_back_whole() {
        assert_eq!(plain("sin(30)").unwrap(), 0.5);
        assert_eq!(plain("cos(60)").unwrap(), 0.5);
        assert_eq!(plain("sin(90)").unwrap(), 1.0);
        assert_eq!(plain("sin(-90)").unwrap(), -1.0);
        assert_eq!(plain("atan2(1, 1)").unwrap(), 45.0);
        assert_eq!(plain("atan2(0, -1)").unwrap(), 180.0);
        assert_eq!(plain("atan2(-1, 0)").unwrap(), -90.0);
        assert_eq!(plain("sqrt(9)").unwrap(), 3.0);
        assert_eq!(plain("sqrt(2)").unwrap(), std::f32::consts::SQRT_2);
        assert!(
            (plain("cos(45)").unwrap() - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6
        );
        // 一个圆的半径与角度一起用：`$radius` 乘上它就该落在圆周上。
        let mut vars = std::collections::BTreeMap::new();
        vars.insert("r", 100.0f32);
        let mut no_text =
            |name: &str, _: usize| Err::<String, String>(format!("没有一句话 `{name}`"));
        let x = eval(
            "$r * sin(90)",
            Font::builtin(),
            &mut |name, _| {
                vars.get(name)
                    .copied()
                    .ok_or_else(|| format!("没有给 `$` 变量 `{name}` 定值"))
            },
            &mut no_text,
        )
        .unwrap();
        assert_eq!(x, 100.0);
    }
}
