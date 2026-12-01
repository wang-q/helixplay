//! What a tree looks like once it is read and laid out.
//!
//! Two halves: the Newick reader (a format with more corners than it looks),
//! and the layout (four properties that make a drawing a tree rather than a
//! pile of segments).

use helixsvg::ir::{Anchor, Item, P, Rgba, Style};
use helixsvg::newick::{self, Node};
use helixsvg::tree::{self, Mode, Options};

fn opt(mode: Mode) -> Options {
    Options {
        gap: 50.0,
        depth: 200.0,
        mode,
        label: 12.0,
        label_color: Rgba::rgb(1.0, 1.0, 1.0),
        support: 0.0,
        branch: Style {
            stroke: Some(Rgba::rgb(1.0, 1.0, 1.0)),
            ..Style::default()
        },
    }
}

/// Leaf names in the order the source wrote them.
fn leaves(root: &Node) -> Vec<String> {
    let mut out = Vec::new();
    root.walk(&mut |n| {
        if n.is_leaf() {
            out.push(n.name.clone());
        }
    });
    out
}

#[test]
fn branch_lengths_and_support_values_survive_the_round_trip() {
    let root = newick::parse("((A:0.1,B:0.2)90:0.3,C:0.4);").expect("parses");
    assert_eq!(leaves(&root), ["A", "B", "C"]);
    assert_eq!(root.children.len(), 2);
    assert_eq!(root.children[0].name, "90");
    assert!((root.children[0].length - 0.3).abs() < 1e-6);
    assert!((root.children[1].length - 0.4).abs() < 1e-6);
    assert!((root.children[0].children[1].length - 0.2).abs() < 1e-6);
}

#[test]
fn a_quoted_name_may_hold_spaces_and_doubled_quotes() {
    let root = newick::parse("('Homo sapiens':1,'O''Brien':2);").expect("parses");
    assert_eq!(leaves(&root), ["Homo sapiens", "O'Brien"]);
}

#[test]
fn comments_and_whitespace_are_skipped_and_the_semicolon_is_optional() {
    let root = newick::parse(" [&R] ( (A , B) [and=0.99] , C ) ").expect("parses");
    assert_eq!(leaves(&root), ["A", "B", "C"]);
}

#[test]
fn a_branch_without_a_length_is_one_unit_long() {
    let root = newick::parse("(A,B);").expect("parses");
    assert_eq!(root.children[0].length, newick::DEFAULT_LENGTH);
}

#[test]
fn broken_trees_say_where_they_broke() {
    let cases = [
        ("(A,B;", "遇到 `;`"),
        ("(A B);", "要 `,`"),
        ("();", "一个子树都没有"),
        ("(A,B))", "之后还有"),
        ("(A:);", "要一个枝长"),
        ("", "空树"),
    ];
    for (src, want) in cases {
        let err = newick::parse(src).expect_err(src);
        assert!(err.contains(want), "{src}: {err}");
    }
}

#[test]
fn tips_keep_their_order_and_are_evenly_spaced_about_the_origin() {
    let root = newick::parse("((A:1,B:1):1,(C:1,D:1):1);").expect("parses");
    let items = tree::draw(&root, &opt(Mode::Phylogram));
    let ys: Vec<f32> = items
        .iter()
        .filter_map(|item| match item {
            Item::Text { pos, .. } => Some(pos.y),
            _ => None,
        })
        .collect();
    assert_eq!(ys, [75.0, 25.0, -25.0, -75.0]);
}

#[test]
fn a_phylogram_stretches_the_longest_path_to_depth() {
    let root = newick::parse("((A:1,B:2):3,C:1);").expect("parses");
    let items = tree::draw(&root, &opt(Mode::Phylogram));
    let deepest = items
        .iter()
        .filter_map(|item| match item {
            Item::Text { pos, .. } => Some(pos.x),
            _ => None,
        })
        .fold(f32::MIN, f32::max);
    // B is the longest path (3 + 2 = 5 of 5), so its label is the furthest right,
    // and the label starts 0.6 em past the tip.
    assert!((deepest - (200.0 + 7.2)).abs() < 0.01, "{deepest}");
}

#[test]
fn no_branch_ever_goes_backwards() {
    let root = newick::parse("(((A:1,B:1):2,C:1):1,D:4);").expect("parses");
    for mode in [Mode::Phylogram, Mode::Cladogram] {
        let items = tree::draw(&root, &opt(mode));
        for item in &items {
            let Item::Line { pts, .. } = item else {
                continue;
            };
            assert!(
                pts[0].x <= pts[1].x + 1e-6 || (pts[0].x - pts[1].x).abs() < 1e-6,
                "{mode:?}: {:?}",
                pts
            );
        }
    }
}

#[test]
fn a_cladogram_gives_every_level_the_same_width() {
    let root = newick::parse("((A:1,B:1):1,(C:1,D:1):1);").expect("parses");
    let items = tree::draw(&root, &opt(Mode::Cladogram));
    let xs: Vec<f32> = items
        .iter()
        .filter_map(|item| match item {
            Item::Text { pos, .. } => Some(pos.x - 7.2),
            _ => None,
        })
        .collect();
    // All three tips are two levels down, so all three land on `depth`.
    assert!(xs.iter().all(|x| (x - 200.0).abs() < 0.01), "{xs:?}");
}

#[test]
fn a_tree_with_no_lengths_is_drawn_as_a_cladogram_rather_than_collapsed() {
    let root = newick::parse("((A:0,B:0):0,(C:0,D:0):0);").expect("parses");
    let items = tree::draw(&root, &opt(Mode::Phylogram));
    let xs: Vec<f32> = items
        .iter()
        .filter_map(|item| match item {
            Item::Text { pos, .. } => Some(pos.x - 7.2),
            _ => None,
        })
        .collect();
    assert!(xs.iter().all(|x| (x - 200.0).abs() < 0.01), "{xs:?}");
}

#[test]
fn labels_sit_on_the_tip_baseline_and_supports_sit_above_their_branch() {
    let root = newick::parse("((A:1,B:1)98:1,C:2);").expect("parses");
    let mut options = opt(Mode::Phylogram);
    options.support = 10.0;
    let items = tree::draw(&root, &options);
    let texts: Vec<(P, f32, &str)> = items
        .iter()
        .filter_map(|item| match item {
            Item::Text {
                pos, size, text, ..
            } => Some((*pos, *size, text.as_str())),
            _ => None,
        })
        .collect();
    let tips: Vec<_> = texts.iter().filter(|t| t.1 == 12.0).collect();
    assert_eq!(tips.len(), 3);
    assert_eq!(tips[0].2, "A");
    // Baseline on the tip, label offset 0.6 em to the right of it.
    assert!((tips[0].0.y - 50.0).abs() < 0.01);
    let support = texts.iter().find(|t| t.2 == "98").expect("support drawn");
    assert_eq!(support.1, 10.0);
    // Above the branch it labels (that node's midpoint is 25), and just past
    // the parent's vertical, which is the root at x = 0.
    assert!((support.0.y - (25.0 + 4.5)).abs() < 0.01, "{:?}", support.0);
    assert!((support.0.x - 4.0).abs() < 0.01, "{:?}", support.0);
}

#[test]
fn a_single_taxon_is_a_label_and_nothing_else() {
    let root = newick::parse("A;").expect("parses");
    let items = tree::draw(&root, &opt(Mode::Phylogram));
    assert_eq!(items.len(), 1);
    assert!(matches!(&items[0], Item::Text { text, .. } if text == "A"));
}

#[test]
fn the_statement_puts_the_root_where_it_was_asked_to() {
    let figure = helixsvg::compile(
        "tree (100, 50) \"((A:1,B:1):1,C:2);\" depth=200 gap=40 size=12;",
    )
    .expect("compiles");
    let labels: Vec<P> = figure
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { pos, .. } => Some(*pos),
            _ => None,
        })
        .collect();
    assert_eq!(labels.len(), 3);
    // Tips are centred on y = 50: two above and below by 20 each.
    assert!((labels[0].y - 90.0).abs() < 0.01, "{:?}", labels[0]);
    assert!((labels[2].y - 10.0).abs() < 0.01, "{:?}", labels[2]);
    // And the root sits on x = 100, so nothing is left of it.
    assert!(labels.iter().all(|p| p.x > 100.0));
    // The root's vertical is the leftmost thing; its stroke reaches half a
    // pixel further left.
    assert!(figure.bounds.min.x > 99.0, "{:?}", figure.bounds);
}

#[test]
fn a_group_scales_a_tree_with_it() {
    let figure = helixsvg::compile(
        "group at=(200, 0) scale=2 { tree (0, 0) \"(A:1,B:1);\" depth=100 gap=20 size=10; }",
    )
    .expect("compiles");
    let texts: Vec<(P, f32)> = figure
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { pos, size, .. } => Some((*pos, *size)),
            _ => None,
        })
        .collect();
    assert_eq!(texts.len(), 2);
    // Origin 200, tip 200 wide, label 6 past it, all doubled.
    assert!(
        (texts[0].0.x - (200.0 + 2.0 * 106.0)).abs() < 0.01,
        "{texts:?}"
    );
    assert!((texts[0].1 - 20.0).abs() < 1e-6);
    // Tips 20 apart, so ±10, doubled to ±20 about the origin.
    assert!((texts[0].0.y - 20.0).abs() < 0.01);
    assert!((texts[1].0.y + 20.0).abs() < 0.01);
}

#[test]
fn what_a_tree_cannot_be_told_says_so() {
    let err = helixsvg::compile("tree (0, 0) \"(A,B);\" depth=100;");
    assert!(err.is_ok(), "sanity: this one is fine");

    let missing =
        helixsvg::compile("tree (0, 0) \"(A,B);\" gap=20;").expect_err("no depth");
    assert!(missing[0].msg.contains("depth="), "{}", missing[0].msg);

    let broken = helixsvg::compile("tree (0, 0) \"(A,B;\" depth=100;").expect_err("bad");
    assert!(broken[0].msg.contains("第 "), "{}", broken[0].msg);

    let mode = helixsvg::compile("tree (0, 0) \"(A,B);\" depth=100 mode=radial;")
        .expect_err("bad");
    assert!(mode[0].msg.contains("cladogram"), "{}", mode[0].msg);
}

/// A lopsided tree, which is where "midpoint of the children" and "midpoint of
/// the clade's extreme tips" stop agreeing.
///
/// Tips sit at 75, 25, −25, −75. The clade `(A,B)` straddles the first two, so
/// it is at 50; `((A,B),C)` has children at 50 and −25, so it is at 12.5; the
/// root has children at 12.5 and −75, so it is at −31.25. Every one of those is
/// the centre of the vertical bar above it, which is what a reader checks by
/// eye: the incoming branch must meet the bar in its middle.
#[test]
fn a_node_sits_in_the_middle_of_its_own_vertical() {
    let root = newick::parse("(((A:1,B:1):1,C:1):1,D:1);").expect("parses");
    for mode in [Mode::Phylogram, Mode::Cladogram] {
        let items = tree::draw(&root, &opt(mode));
        let mut bars: Vec<(f32, f32, f32)> = items
            .iter()
            .filter_map(|item| match item {
                Item::Line { pts, .. } if (pts[0].x - pts[1].x).abs() < 1e-6 => {
                    let (low, high) = (pts[0].y.min(pts[1].y), pts[0].y.max(pts[1].y));
                    Some((pts[0].x, low, high))
                }
                _ => None,
            })
            .collect();
        bars.sort_by(|a, b| a.0.total_cmp(&b.0));
        let centres: Vec<f32> = bars
            .iter()
            .map(|(_, low, high)| (low + high) * 0.5)
            .collect();
        // Root at 0, `((A,B),C)` a third of the way, `(A,B)` two thirds.
        assert_eq!(bars.len(), 3, "{mode:?}");
        assert!((bars[1].0 - 200.0 / 3.0).abs() < 0.01, "{mode:?}");
        let want = [-31.25, 12.5, 50.0];
        for (got, want) in centres.iter().zip(want) {
            assert!((got - want).abs() < 0.01, "{mode:?}: {centres:?}");
        }
        // The extreme-tip midpoint would put the root at 0, half a tip out.
        assert!((centres[0] + 31.25).abs() < 0.01, "{mode:?}");
    }
}

#[test]
fn an_anchor_west_label_is_the_only_thing_a_tip_draws() {
    let root = newick::parse("(A:1,B:1);").expect("parses");
    let items = tree::draw(&root, &opt(Mode::Phylogram));
    let anchors: Vec<Anchor> = items
        .iter()
        .filter_map(|item| match item {
            Item::Text { anchor, .. } => Some(*anchor),
            _ => None,
        })
        .collect();
    assert!(anchors.iter().all(|a| *a == Anchor::West));
}
