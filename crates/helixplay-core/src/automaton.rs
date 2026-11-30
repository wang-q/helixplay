//! Many patterns, one pass: the automaton instead of the index.
//!
//! A k-mer index keeps a second copy of the data and answers one query; the
//! Burrows–Wheeler transform keeps the text itself and answers one pattern. Both
//! charge per query, which is fine until a scanner has to look for twenty motifs
//! at once. This screen merges the patterns instead: shared prefixes become one
//! path (five patterns, nineteen characters, fourteen edges), every node gets a
//! *failure link* to the longest suffix that is still a prefix of some pattern,
//! and the text is then read once. After each letter the machine is in a state,
//! and a state may carry several outputs - the pattern ending here, plus every
//! pattern its failure chain lands on.
//!
//! The failure link is the whole trick, so the screen gives it its own act: a
//! trie alone can be walked, but every mismatch would send the reader back to
//! the root and re-read letters already known.
//!
//! Timeline: the trie one character at a time, the failure links in breadth
//! first order, then the text one base at a time, then the bill. Text length
//! never changes with the number of patterns, which is the figure the two
//! counters at the bottom print.

use std::collections::VecDeque;

/// The root of every trie.
const ROOT: usize = 0;

/// One text and the patterns looked for in it.
pub struct Example {
    /// Identifier used by `--example`.
    pub id: &'static str,
    /// Name in the subtitle.
    pub zh: &'static str,
    /// Name in the subtitle, English.
    pub en: &'static str,
    /// One sentence the dump prints: what the reader should find.
    pub question: &'static str,
    /// The English version of the question.
    pub question_en: &'static str,
    /// The text, one base per column on screen.
    pub text: &'static str,
    /// What is looked for, in the order the screen lists them.
    pub patterns: &'static [&'static str],
}

/// The examples.
pub static EXAMPLES: &[Example] = &[
    Example {
        id: "automaton-gattaca",
        zh: "GATTACA 里的六个模式",
        en: "six patterns in GATTACA",
        question: "六个模式、十九个碱基，能不能只读一遍就全找出来？",
        question_en: "six patterns, nineteen bases: can one pass find them all?",
        text: "GATTACAGATTACAGATTA",
        patterns: &["GAT", "GATT", "AT", "ATTA", "TAC", "CAG"],
    },
    Example {
        id: "automaton-tandem",
        zh: "串在一起的 ATAT",
        en: "tandem ATAT",
        question: "重复的 ATAT 一个挨一个，扫过去会不会漏掉第二个？",
        question_en: "the ATATs overlap: does a single pass miss the next one?",
        text: "ATATATATC",
        patterns: &["ATAT", "TAT", "AT"],
    },
];

/// Looks up an example by identifier.
pub fn example(id: &str) -> Option<&'static Example> {
    EXAMPLES.iter().find(|entry| entry.id == id)
}

/// One node of the trie.
#[derive(Clone, Debug)]
pub struct Node {
    /// Letter on the edge that leads here; the root has none.
    pub letter: char,
    /// The node this one hangs from; `None` at the root.
    pub parent: Option<usize>,
    /// Which node comes next for a given letter, in the order they were added.
    pub children: Vec<(char, usize)>,
    /// The longest proper suffix of this node's path that is a prefix of some
    /// pattern. `None` until the link is set; the root and the first layer point
    /// at the root.
    pub fail: Option<usize>,
    /// Patterns that end exactly here, plus the ones its failure link carries.
    pub outputs: Vec<usize>,
    /// Letters from the root, root included as 0.
    pub depth: usize,
}

impl Node {
    /// True when some pattern ends at this node.
    pub fn is_output(&self) -> bool {
        !self.outputs.is_empty()
    }
}

/// One pattern found once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit {
    /// Index into `Example::patterns`.
    pub pattern: usize,
    /// Index of the text letter this occurrence **ends** on.
    pub end: usize,
    /// The tick at which the machine reports it.
    pub tick: usize,
}

/// Which part of the story a tick belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// The text and the patterns, with nothing built yet.
    Ask,
    /// Adding one pattern character at a time.
    Build,
    /// Setting the failure links, breadth first.
    Link,
    /// Reading the text, one letter per tick.
    Scan,
    /// The two bills side by side.
    Report,
}

/// One replayable state: how much of the trie exists, how many links are set,
/// how far the text has been read.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    /// Which part of the story this is.
    pub stage: Stage,
    /// Edges of the trie built so far.
    pub edges: usize,
    /// Failure links set so far.
    pub linked: usize,
    /// Text letters read so far.
    pub scanned: usize,
    /// The state the machine sits in after the last letter read.
    pub state: usize,
}

/// The whole replay: the trie, the links and every hit with its tick.
pub struct Trace {
    /// The example being replayed.
    pub example: &'static Example,
    nodes: Vec<Node>,
    /// Node indices in the order their failure links were set.
    links: Vec<usize>,
    /// Every occurrence, in the order the machine reports them.
    hits: Vec<Hit>,
    steps: Vec<Step>,
    text: Vec<char>,
    patterns: Vec<Vec<char>>,
    /// Failure links followed while reading the text.
    followed: usize,
}

impl Trace {
    /// Number of replayable states: the question, one tick per trie edge, one
    /// per failure link, one per text letter, then the bill.
    pub fn timeline_len(&self) -> usize {
        self.steps.len()
    }

    /// The state at `tick`, clamped to the last one.
    pub fn step(&self, tick: usize) -> &Step {
        &self.steps[tick.min(self.steps.len() - 1)]
    }

    /// The trie.
    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    /// The text, one base per column.
    pub fn text(&self) -> &[char] {
        &self.text
    }

    /// The patterns as letters, for the list on the right.
    pub fn patterns(&self) -> &[Vec<char>] {
        &self.patterns
    }

    /// Nodes in the order their failure links were set.
    pub fn links(&self) -> &[usize] {
        &self.links
    }

    /// Every occurrence the machine reports, in order.
    pub fn hits(&self) -> &[Hit] {
        &self.hits
    }

    /// Occurs reported up to and including `tick`.
    pub fn hits_until(&self, tick: usize) -> impl Iterator<Item = &Hit> {
        self.hits.iter().filter(move |hit| hit.tick <= tick)
    }

    /// How many times one pattern has been reported by `tick`.
    pub fn count_until(&self, pattern: usize, tick: usize) -> usize {
        self.hits_until(tick)
            .filter(|hit| hit.pattern == pattern)
            .count()
    }

    /// Whether a node exists yet: the root always does, the rest appear one per
    /// tick as their edge is added.
    pub fn appears(&self, tick: usize, node: usize) -> bool {
        node == ROOT || node <= self.step(tick).edges
    }

    /// Whether a node's failure link has been set.
    pub fn linked(&self, tick: usize, node: usize) -> bool {
        self.links
            .iter()
            .position(|&index| index == node)
            .is_some_and(|rank| rank < self.step(tick).linked)
    }

    /// The state the machine is in at `tick`, or `None` before it reads anything.
    pub fn state(&self, tick: usize) -> Option<usize> {
        let step = self.step(tick);
        (step.scanned > 0).then_some(step.state)
    }

    /// The failure link of a node, once the screen has set it.
    pub fn fail(&self, node: usize) -> Option<usize> {
        self.nodes[node].fail
    }

    /// The letters on the path from the root to `node`, root excluded.
    pub fn path(&self, node: usize) -> String {
        let mut letters = Vec::new();
        let mut at = node;
        while let Some(parent) = self.nodes[at].parent {
            letters.push(self.nodes[at].letter);
            at = parent;
        }
        letters.reverse();
        letters.into_iter().collect()
    }

    /// Characters compared by the obvious method: every start position against
    /// every pattern, one character at a time, stopping at the first mismatch.
    pub fn naive_comparisons(&self) -> usize {
        let mut compares = 0;
        for start in 0..self.text.len() {
            for pattern in &self.patterns {
                for (offset, &letter) in pattern.iter().enumerate() {
                    let Some(&seen) = self.text.get(start + offset) else {
                        break;
                    };
                    compares += 1;
                    if seen != letter {
                        break;
                    }
                }
            }
        }
        compares
    }

    /// Steps the machine takes over the text: one per letter, plus one per
    /// failure link it has to follow mid-text.
    pub fn machine_steps(&self) -> usize {
        self.text.len() + self.followed
    }

    /// Failure links followed while reading the text.
    pub fn follows(&self) -> usize {
        self.followed
    }
}

/// Builds the trie, links it, and reads the text.
pub fn trace(example: &'static Example) -> Trace {
    let text: Vec<char> = example.text.chars().collect();
    let patterns: Vec<Vec<char>> = example
        .patterns
        .iter()
        .map(|pattern| pattern.chars().collect())
        .collect();

    let mut nodes = vec![Node {
        letter: '\0',
        parent: None,
        children: Vec::new(),
        fail: None,
        outputs: Vec::new(),
        depth: 0,
    }];
    let mut edges = Vec::new();

    for (index, pattern) in patterns.iter().enumerate() {
        let mut at = ROOT;
        for &letter in pattern {
            at = match child_of(&nodes, at, letter) {
                Some(next) => next,
                None => {
                    nodes.push(Node {
                        letter,
                        parent: Some(at),
                        children: Vec::new(),
                        fail: None,
                        outputs: Vec::new(),
                        depth: nodes[at].depth + 1,
                    });
                    let next = nodes.len() - 1;
                    nodes[at].children.push((letter, next));
                    edges.push((at, next));
                    next
                }
            };
        }
        nodes[at].outputs.push(index);
    }

    // Breadth first, because a node's failure link is built from its parent's,
    // and the parent's must already be known.
    let mut links = Vec::new();
    let mut queue: VecDeque<usize> = VecDeque::new();
    let first: Vec<usize> = nodes[ROOT].children.iter().map(|(_, next)| *next).collect();
    for child in first {
        nodes[child].fail = Some(ROOT);
        links.push(child);
        queue.push_back(child);
    }
    while let Some(node) = queue.pop_front() {
        let children = nodes[node].children.clone();
        for (letter, child) in children {
            let from = nodes[node].fail.unwrap_or(ROOT);
            let fail = walk(&nodes, from, letter);
            nodes[child].fail = Some(fail);
            // A pattern that ends on the failure chain ends here too: `GAT`'s
            // failure link lands on `AT`, so reading `GAT` reports both.
            let inherited = nodes[fail].outputs.clone();
            for pattern in inherited {
                if !nodes[child].outputs.contains(&pattern) {
                    nodes[child].outputs.push(pattern);
                }
            }
            links.push(child);
            queue.push_back(child);
        }
    }

    let total_edges = edges.len();
    let total_links = links.len();

    let mut steps = vec![Step {
        stage: Stage::Ask,
        edges: 0,
        linked: 0,
        scanned: 0,
        state: ROOT,
    }];
    for edge in 1..=total_edges {
        steps.push(Step {
            stage: Stage::Build,
            edges: edge,
            linked: 0,
            scanned: 0,
            state: ROOT,
        });
    }
    for linked in 1..=total_links {
        steps.push(Step {
            stage: Stage::Link,
            edges: total_edges,
            linked,
            scanned: 0,
            state: ROOT,
        });
    }

    let mut hits = Vec::new();
    let mut state = ROOT;
    let mut follows = 0;
    for (end, &letter) in text.iter().enumerate() {
        let tick = total_edges + total_links + end + 1;
        let (next, hops) = walk_counted(&nodes, state, letter);
        follows += hops;
        state = next;
        for &pattern in &nodes[state].outputs {
            hits.push(Hit { pattern, end, tick });
        }
        steps.push(Step {
            stage: Stage::Scan,
            edges: total_edges,
            linked: total_links,
            scanned: end + 1,
            state,
        });
    }
    steps.push(Step {
        stage: Stage::Report,
        edges: total_edges,
        linked: total_links,
        scanned: text.len(),
        state,
    });

    debug_assert_eq!(steps.len(), total_edges + total_links + text.len() + 2);

    Trace {
        example,
        nodes,
        links,
        hits,
        steps,
        text,
        patterns,
        followed: follows,
    }
}

/// The child of `node` reached by `letter`, if the trie has one.
fn child_of(nodes: &[Node], node: usize, letter: char) -> Option<usize> {
    nodes[node]
        .children
        .iter()
        .find(|(seen, _)| *seen == letter)
        .map(|(_, next)| *next)
}

/// Follows `letter` from `node`, taking failure links until a child exists,
/// ending at the root when nothing matches.
fn walk(nodes: &[Node], node: usize, letter: char) -> usize {
    let mut at = node;
    loop {
        if let Some(next) = child_of(nodes, at, letter) {
            return next;
        }
        if at == ROOT {
            return ROOT;
        }
        at = nodes[at].fail.unwrap_or(ROOT);
    }
}

/// Same walk, counting how many failure links it had to follow.
fn walk_counted(nodes: &[Node], node: usize, letter: char) -> (usize, usize) {
    let mut at = node;
    let mut hops = 0;
    loop {
        if let Some(next) = child_of(nodes, at, letter) {
            return (next, hops);
        }
        if at == ROOT {
            return (ROOT, hops);
        }
        at = nodes[at].fail.unwrap_or(ROOT);
        hops += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn replay(index: usize) -> Trace {
        trace(&EXAMPLES[index])
    }

    #[test]
    fn the_trie_keeps_one_copy_of_a_shared_prefix() {
        let trace = replay(0);
        // 3 + 4 + 2 + 4 + 3 + 3 = 19 characters, but `GAT` is a prefix of
        // `GATT` and `AT` of `ATTA`, so the trie grows 14 edges: 15 nodes.
        assert_eq!(trace.nodes().len(), 15);
        assert_eq!(trace.links().len(), 14);
        let letters: usize = trace.patterns().iter().map(Vec::len).sum();
        assert_eq!(letters, 19);
    }

    #[test]
    fn every_pattern_is_reported_where_it_ends() {
        let trace = replay(0);
        let last = trace.timeline_len() - 1;
        let counts: Vec<usize> = (0..trace.patterns().len())
            .map(|pattern| trace.count_until(pattern, last))
            .collect();
        // `GAT`, `GATT`, `AT`, `ATTA` appear three times each in three repeats
        // of `GATTACA`; `TAC` and `CAG` twice, because the third repeat is cut
        // short.
        assert_eq!(counts, vec![3, 3, 3, 3, 2, 2]);
        assert_eq!(trace.hits().len(), 16);
    }

    #[test]
    fn one_base_can_report_two_patterns() {
        let trace = replay(0);
        // Third base is the `T` of `GAT`; that node's failure link lands on
        // `AT`, so both are reported on the same tick.
        let here: Vec<usize> = trace
            .hits()
            .iter()
            .filter(|hit| hit.end == 2)
            .map(|hit| hit.pattern)
            .collect();
        assert_eq!(here, vec![0, 2]);
        // And both belong to the same tick.
        assert!(
            trace
                .hits()
                .iter()
                .filter(|hit| hit.end == 2)
                .all(|hit| hit.tick == trace.hits()[0].tick)
        );
    }

    #[test]
    fn the_failure_link_lands_on_a_suffix_that_is_also_a_prefix() {
        let trace = replay(0);
        let find = |path: &str| {
            let mut at = ROOT;
            for letter in path.chars() {
                at = trace.nodes()[at]
                    .children
                    .iter()
                    .find(|(seen, _)| *seen == letter)
                    .map(|(_, next)| *next)
                    .unwrap_or_else(|| panic!("no path {path}"));
            }
            at
        };
        // `GAT` ends on `T`, and `AT` is both its longest suffix and a prefix
        // of a pattern of this trie - that is the link.
        assert_eq!(trace.fail(find("GAT")), Some(find("AT")));
        // `ATTA` ends on `A`; its longest suffix that is a prefix is `TA`.
        assert_eq!(trace.fail(find("ATTA")), Some(find("TA")));
        // The first layer has nowhere to go but the root.
        assert_eq!(trace.fail(find("G")), Some(ROOT));
    }

    #[test]
    fn the_machine_reads_the_text_once() {
        let trace = replay(0);
        // One tick per base, plus one per failure hop; the naive method pays for
        // every start position and every pattern.
        assert_eq!(trace.machine_steps(), trace.text().len() + trace.follows());
        assert!(trace.follows() > 0);
        assert!(
            trace.naive_comparisons() > trace.machine_steps() * 3,
            "naive {} against machine {}",
            trace.naive_comparisons(),
            trace.machine_steps()
        );
    }

    #[test]
    fn the_timeline_is_edges_links_text_and_the_two_ends() {
        let trace = replay(0);
        let edges = trace.step(trace.timeline_len() - 1).edges;
        let links = trace.step(trace.timeline_len() - 1).linked;
        assert_eq!(edges, 14);
        assert_eq!(links, 14);
        assert_eq!(trace.timeline_len(), 14 + 14 + 19 + 2);
        // The acts come in order, and the last build tick already shows the
        // whole trie.
        assert_eq!(trace.step(0).stage, Stage::Ask);
        assert_eq!(trace.step(1).stage, Stage::Build);
        assert_eq!(trace.step(edges).edges, edges);
        assert_eq!(trace.step(edges + 1).stage, Stage::Link);
        assert_eq!(trace.step(edges + links + 1).stage, Stage::Scan);
        assert_eq!(trace.step(trace.timeline_len() - 1).stage, Stage::Report);
    }

    #[test]
    fn overlapping_copies_are_all_found() {
        let trace = replay(1);
        let last = trace.timeline_len() - 1;
        // `ATATATATC`: `ATAT` at 0, 2 and 4; `TAT` at 1, 3 and 5; `AT` at
        // 0, 2, 4 and 6.
        assert_eq!(trace.count_until(0, last), 3);
        assert_eq!(trace.count_until(1, last), 3);
        assert_eq!(trace.count_until(2, last), 4);
    }

    #[test]
    fn a_node_exists_only_after_its_edge_is_added() {
        let trace = replay(0);
        assert!(trace.appears(0, ROOT));
        assert!(!trace.appears(0, 1));
        assert!(trace.appears(1, 1));
        assert!(!trace.appears(1, 2));
        // Failure links are set in breadth first order, so a shallow node is
        // linked before a deep one.
        assert!(trace.linked(15, 1));
        assert!(!trace.linked(15, 5));
    }

    #[test]
    fn every_example_names_itself() {
        for entry in EXAMPLES {
            assert!(!entry.patterns.is_empty());
            for pattern in entry.patterns {
                assert!(!pattern.is_empty());
                assert!(
                    entry.text.contains(pattern),
                    "{} never contains {pattern}",
                    entry.id
                );
            }
            assert_eq!(example(entry.id).map(|found| found.id), Some(entry.id));
        }
    }
}
