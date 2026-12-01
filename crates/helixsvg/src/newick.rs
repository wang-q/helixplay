//! Newick, and nothing else.
//!
//! The format every tree tool writes and reads: `((A:0.1,B:0.2)90:0.3,C);`.
//! This module only turns that string into a tree. It has no opinion about
//! where the branches go — [`crate::tree`] does the layout.
//!
//! Grammar, in full:
//!
//! ```text
//! tree    := subtree ';'?
//! subtree := '(' subtree (',' subtree)* ')' label? (':' length)?
//!          | label (':' length)?
//! label   := bare | '\'' (any except '\'' | '\'\'')* '\''
//! bare    := any run of characters outside `(),:;[]` and whitespace
//! ```
//!
//! Square brackets are comments and may appear anywhere: `[&R]` at the front,
//! `[&support=98]` after a node. They are skipped, not recorded.

/// One node: a leaf when `children` is empty.
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    /// Taxon name, or an internal label (usually a support value).
    pub name: String,
    /// Branch length below this node. [`DEFAULT_LENGTH`] when the source gives
    /// none, so a tree written without lengths still has somewhere to go.
    pub length: f32,
    /// Children, in the order written.
    pub children: Vec<Node>,
}

/// Length assumed for a branch the source does not give one for.
///
/// A tree without lengths is a cladogram; giving every branch 1 makes a
/// phylogram of it draw as a cladogram, which is what the author meant.
pub const DEFAULT_LENGTH: f32 = 1.0;

impl Node {
    /// A leaf with no length.
    pub fn leaf(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            length: DEFAULT_LENGTH,
            children: Vec::new(),
        }
    }

    /// True when this node has no children.
    pub fn is_leaf(&self) -> bool {
        self.children.is_empty()
    }

    /// How many leaves hang off this node.
    pub fn leaf_count(&self) -> usize {
        if self.is_leaf() {
            1
        } else {
            self.children.iter().map(Node::leaf_count).sum()
        }
    }

    /// Visits every node, parents before children.
    pub fn walk(&self, f: &mut impl FnMut(&Node)) {
        f(self);
        for child in &self.children {
            child.walk(f);
        }
    }
}

/// Parses a Newick string.
///
/// The error names the character offset it gave up at, because a tree on one
/// line has no useful line number: `(` at column 47 is what a reader needs.
pub fn parse(src: &str) -> Result<Node, String> {
    let chars: Vec<char> = src.chars().collect();
    let mut p = Parser {
        chars: &chars,
        at: 0,
    };
    p.skip_noise();
    if p.peek().is_none() {
        return Err("这是一棵空树".to_string());
    }
    let root = p.subtree()?;
    p.skip_noise();
    if p.peek() == Some(';') {
        p.at += 1;
        p.skip_noise();
    }
    if let Some(c) = p.peek() {
        return Err(p.here(format!("收尾的 `;` 之后还有 `{c}`")));
    }
    Ok(root)
}

struct Parser<'a> {
    chars: &'a [char],
    at: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    fn here(&self, msg: impl Into<String>) -> String {
        format!("第 {} 个字符：{}", self.at + 1, msg.into())
    }

    /// Skips whitespace and `[…]` comments, which may nest.
    fn skip_noise(&mut self) {
        loop {
            match self.peek() {
                Some(c) if c.is_whitespace() => self.at += 1,
                Some('[') => {
                    let mut depth = 0usize;
                    while let Some(c) = self.peek() {
                        self.at += 1;
                        match c {
                            '[' => depth += 1,
                            ']' => {
                                depth = depth.saturating_sub(1);
                                if depth == 0 {
                                    break;
                                }
                            }
                            _ => {}
                        }
                    }
                }
                _ => return,
            }
        }
    }

    fn subtree(&mut self) -> Result<Node, String> {
        self.skip_noise();
        let mut children = Vec::new();
        let name;
        if self.peek() == Some('(') {
            self.at += 1;
            loop {
                self.skip_noise();
                if self.peek() == Some(')') {
                    return Err(self.here("`()` 里一个子树都没有"));
                }
                children.push(self.subtree()?);
                self.skip_noise();
                match self.peek() {
                    Some(',') => self.at += 1,
                    Some(')') => {
                        self.at += 1;
                        break;
                    }
                    Some(c) => {
                        return Err(self.here(format!("子树之间要 `,`，这里遇到 `{c}`")));
                    }
                    None => return Err(self.here("`(` 没有收尾的 `)`")),
                }
            }
            name = self.label();
        } else {
            name = self.label();
            if name.is_empty() {
                return Err(self.here("这里要一个叶名，或者一个 `(`"));
            }
        }
        self.skip_noise();
        let mut length = DEFAULT_LENGTH;
        if self.peek() == Some(':') {
            self.at += 1;
            length = self.number()?;
        }
        Ok(Node {
            name,
            length,
            children,
        })
    }

    /// A name: quoted, or a bare run up to the next delimiter.
    fn label(&mut self) -> String {
        self.skip_noise();
        let mut out = String::new();
        if self.peek() == Some('\'') {
            self.at += 1;
            while let Some(c) = self.peek() {
                self.at += 1;
                if c == '\'' {
                    // A doubled quote is one literal quote, per the format.
                    if self.peek() == Some('\'') {
                        out.push('\'');
                        self.at += 1;
                    } else {
                        break;
                    }
                } else {
                    out.push(c);
                }
            }
            return out;
        }
        while let Some(c) = self.peek() {
            if matches!(c, '(' | ')' | ',' | ':' | ';' | '[' | ']') || c.is_whitespace()
            {
                break;
            }
            out.push(c);
            self.at += 1;
        }
        out
    }

    fn number(&mut self) -> Result<f32, String> {
        self.skip_noise();
        let start = self.at;
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E') {
                self.at += 1;
            } else {
                break;
            }
        }
        if start == self.at {
            return Err(self.here("`:` 后面要一个枝长"));
        }
        let text: String = self.chars[start..self.at].iter().collect();
        text.parse::<f32>()
            .map_err(|_| self.here(format!("`{text}` 不是一个数")))
    }
}
