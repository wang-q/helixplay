//! One line of commentary under the table: what the current cell is doing.
//!
//! Every word is derived from the trace, never from a separate state, so the
//! sentence and the picture can never disagree.

use helixplay_core::align::{AlignTrace, StepFrom};
use helixplay_core::codon::Base;

use crate::demo::{Demo, Scene};
use crate::loc::{Key, Lang, Loc};

/// Commentary for the open scene at `tick`; empty when the scene has none.
pub fn line(demo: &Demo, tick: usize, loc: &Loc) -> String {
    if demo.scene == Scene::Codon {
        return codon_line(demo, tick, loc);
    }
    let Some(trace) = demo.table() else {
        return String::new();
    };
    if trace.fill_steps() == 0 {
        return String::new();
    }
    let body = if tick + 1 >= demo.timeline_len() {
        loc.text(done_key(trace)).to_owned()
    } else if tick < trace.fill_steps() {
        fill_line(trace, tick, loc)
    } else {
        back_line(trace, tick, loc)
    };
    // The basics scene is where the three ideas behind the recurrence get
    // named; the other table scenes reuse the same numbers without the lesson.
    match demo.scene {
        Scene::Dp => match idea_line(trace, tick, loc) {
            Some(idea) => format!("{idea}   {body}"),
            None => body,
        },
        _ => body,
    }
}

/// Commentary for the wheel: one sentence per reading step, all of it read off
/// the codon the scene holds.
fn codon_line(demo: &Demo, tick: usize, loc: &Loc) -> String {
    let codon = demo.codon;
    let base = |base: Base| base.letter().to_string();
    match tick {
        0 => format!(
            "{} {} · {}",
            loc.text(Key::OrdFirst),
            base(codon.first),
            loc.text(Key::RingInner)
        ),
        1 => format!(
            "{} {} · {}",
            loc.text(Key::OrdSecond),
            base(codon.second),
            loc.text(Key::RingMiddle)
        ),
        2 => format!(
            "{} {} · {}",
            loc.text(Key::OrdThird),
            base(codon.third),
            loc.text(Key::RingOuter)
        ),
        _ => {
            let acid = codon.amino();
            let name = match loc.lang {
                Lang::Zh => acid.name_zh(),
                Lang::En => acid.name_en(),
            };
            let head = format!(
                "{} {} → {} · {}",
                loc.text(Key::CodonOf),
                codon.rna(),
                acid.triplet(),
                name
            );
            let note = if acid.is_stop() {
                Some(Key::NarCodonStop)
            } else if acid.is_start() {
                Some(Key::NarCodonStart)
            } else {
                None
            };
            match note {
                Some(key) => format!("{head}  {}", loc.text(key)),
                None => head,
            }
        }
    }
}

/// Sign that turns a stored value into the number the reader should see: costs
/// under the unit-cost scheme, scores otherwise.
fn shown(trace: &AlignTrace, value: i32) -> i32 {
    if trace.is_edit() { -value } else { value }
}

/// Word for the number in a cell: a cost in the basics scenes, a score in the
/// alignment scene.
fn value_label(trace: &AlignTrace, loc: &Loc) -> &'static str {
    if trace.is_edit() {
        loc.text(Key::Cost)
    } else {
        loc.text(Key::Score)
    }
}

/// Sentence for the closing tick.
fn done_key(trace: &AlignTrace) -> Key {
    if trace.is_edit() {
        Key::NarDoneEdit
    } else {
        Key::NarDoneAlign
    }
}

/// Sentence for a cell the fill phase is writing.
fn fill_line(trace: &AlignTrace, tick: usize, loc: &Loc) -> String {
    let Some(step) = trace.steps.get(tick) else {
        return String::new();
    };
    let cell = format!("D[{}][{}]", step.row, step.col);
    match step.candidates {
        None => format!(
            "{cell}  {} {} {}",
            loc.text(Key::NarBorder),
            value_label(trace, loc),
            shown(trace, step.value)
        ),
        Some([diag, up, left]) => {
            let direction = match step.from {
                StepFrom::Diag => Key::NarDiag,
                StepFrom::Up => Key::NarUp,
                _ => Key::NarLeft,
            };
            let reason = reason_of(trace, step.from, step.row, step.col);
            format!(
                "{cell}  {} {} · {} {} · {} {}  →  {} {}（{}）",
                loc.text(Key::NarUp),
                shown(trace, up),
                loc.text(Key::NarLeft),
                shown(trace, left),
                loc.text(Key::NarDiag),
                shown(trace, diag),
                loc.text(direction),
                shown(trace, step.value),
                loc.text(reason),
            )
        }
    }
}

/// Sentence for a cell the traceback is walking.
fn back_line(trace: &AlignTrace, tick: usize, loc: &Loc) -> String {
    let Some(&(row, col)) = trace.revealed_path(tick).last() else {
        return String::new();
    };
    let cell = format!("D[{row}][{col}]");
    let back = loc.text(Key::NarBack);
    match trace.from_of(row, col) {
        StepFrom::Border => format!(
            "{back} {cell}  {} {} {}",
            loc.text(Key::NarBorder),
            value_label(trace, loc),
            shown(trace, trace.value(row, col))
        ),
        StepFrom::Zero => format!("{back} {cell}  {}", loc.text(Key::NarReset)),
        from => format!(
            "{back} {cell}  ← {}（{}）",
            loc.text(direction_of(from)),
            loc.text(reason_of(trace, from, row, col))
        ),
    }
}

/// Direction label matching a `StepFrom`.
fn direction_of(from: StepFrom) -> Key {
    match from {
        StepFrom::Diag | StepFrom::Zero | StepFrom::Border => Key::NarDiag,
        StepFrom::Up => Key::NarUp,
        StepFrom::Left => Key::NarLeft,
    }
}

/// What the step cost or earned, in words.
fn reason_of(trace: &AlignTrace, from: StepFrom, row: usize, col: usize) -> Key {
    match from {
        StepFrom::Diag => {
            if trace.a.residue(row - 1) == trace.b.residue(col - 1) {
                Key::NarMatch
            } else {
                Key::NarSub
            }
        }
        // From above: a residue of the first sequence paired with nothing.
        StepFrom::Up => Key::NarDel,
        StepFrom::Left => Key::NarIns,
        StepFrom::Zero => Key::NarReset,
        StepFrom::Border => Key::NarBorder,
    }
}

/// The three ideas of the recurrence, named while the table is still small.
fn idea_line(trace: &AlignTrace, tick: usize, loc: &Loc) -> Option<&'static str> {
    let key = match tick {
        0 => Key::IdeaState,
        1 => Key::IdeaMove,
        2 => Key::IdeaOrder,
        _ if tick + 1 == trace.fill_steps() => Key::IdeaAnswer,
        _ => return None,
    };
    Some(loc.text(key))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Options;

    fn demo(scene: &str) -> Demo {
        Demo::new(&Options {
            scene: Some(scene.to_owned()),
            ..Default::default()
        })
    }

    #[test]
    fn the_basics_scene_names_a_state_and_walks_the_table() {
        let demo = demo("dp");
        let loc = Loc::default();
        let first = line(&demo, 0, &loc);
        assert!(first.contains("状态"), "{first}");

        // Step 4 is the left border of row 1, step 5 the first interior cell.
        let middle = line(&demo, 5, &loc);
        assert!(middle.contains("D[1][1]"), "{middle}");
        assert!(middle.contains("→"), "{middle}");

        let last = line(&demo, demo.timeline_len() - 1, &loc);
        assert_eq!(last, Key::NarDoneEdit.zh());
    }

    #[test]
    fn the_narration_shows_costs_for_edit_scenes_and_scores_for_alignment() {
        let edit = demo("edit");
        let align = demo("align");
        let loc = Loc::default();
        let edit_line = line(&edit, 2, &loc);
        let align_line = line(&align, 2, &loc);
        assert!(edit_line.contains("D[0][2]"), "{edit_line}");
        assert!(align_line.contains("D[0][2]"), "{align_line}");
        // Unit cost: the second border cell costs 2; the textbook score is -2.
        assert!(edit_line.contains("代价 2"), "{edit_line}");
        assert!(align_line.contains("得分 -2"), "{align_line}");
    }

    #[test]
    fn the_tree_scene_has_no_narration() {
        let demo = demo("tree");
        assert!(line(&demo, 0, &Loc::default()).is_empty());
    }
}
