//! Which demo is on screen and the traces behind it.

use bevy::prelude::Resource;
use helixplay_core::align::{AlignMode, AlignTrace};
use helixplay_core::codon::Codon;
use helixplay_core::library::{
    ALIGN_EXAMPLES, AlignExample, DP_EXAMPLES, EDIT_EXAMPLES, TREE_EXAMPLES, TreeExample,
};
use helixplay_core::score::Scoring;
use helixplay_core::tree::{DistanceModel, TreeTrace};

use crate::cli::Options;
use crate::loc::Key;

/// Which demo is on screen, in teaching order: the basics first, then the
/// algorithm the basics were preparing for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scene {
    /// The genetic code wheel: what a triplet codes for.
    Codon,
    /// Dynamic programming on the smallest table.
    Dp,
    /// Unit-cost edit distance.
    Edit,
    /// Scoring-based sequence alignment.
    #[default]
    Align,
    /// UPGMA dendrogram.
    Tree,
}

impl Scene {
    /// Every scene, in the order the gallery lists them.
    pub const ALL: [Scene; 5] = [
        Scene::Codon,
        Scene::Dp,
        Scene::Edit,
        Scene::Align,
        Scene::Tree,
    ];

    /// Parses `--scene`; unknown values fall back to the alignment demo.
    pub fn from_option(value: Option<&str>) -> Option<Self> {
        match value.map(str::to_ascii_lowercase).as_deref() {
            Some("codon") | Some("genetic-code") | Some("code") => Some(Scene::Codon),
            Some("dp") | Some("dynamic") | Some("dynamic-programming") => {
                Some(Scene::Dp)
            }
            Some("edit") | Some("edit-distance") | Some("levenshtein") => {
                Some(Scene::Edit)
            }
            Some("align") | Some("alignment") | Some("nw") | Some("sw") => {
                Some(Scene::Align)
            }
            Some("tree") | Some("phylo") | Some("phylogeny") => Some(Scene::Tree),
            _ => None,
        }
    }

    /// True for the scenes drawn as a filled table.
    pub fn is_table(self) -> bool {
        matches!(self, Scene::Dp | Scene::Edit | Scene::Align)
    }

    /// Scene name, used by the subtitle and the gallery.
    pub fn name(self) -> Key {
        match self {
            Scene::Codon => Key::SceneCodon,
            Scene::Dp => Key::SceneDp,
            Scene::Edit => Key::SceneEdit,
            Scene::Align => Key::SceneAlign,
            Scene::Tree => Key::SceneTree,
        }
    }

    /// One line saying what this scene teaches.
    pub fn tagline(self) -> Key {
        match self {
            Scene::Codon => Key::TagCodon,
            Scene::Dp => Key::TagDp,
            Scene::Edit => Key::TagEdit,
            Scene::Align => Key::TagAlign,
            Scene::Tree => Key::TagTree,
        }
    }

    /// Section the gallery files this scene under.
    pub fn category(self) -> Category {
        match self {
            Scene::Codon | Scene::Dp | Scene::Edit => Category::Basics,
            Scene::Align => Category::Alignment,
            Scene::Tree => Category::Phylogeny,
        }
    }
}

/// Gallery section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    /// What comes before the algorithms: DP and edit distance.
    Basics,
    /// Pairwise alignment.
    Alignment,
    /// Distance-based clustering.
    Phylogeny,
}

impl Category {
    /// Section heading.
    pub fn label(self) -> Key {
        match self {
            Category::Basics => Key::CategoryBasics,
            Category::Alignment => Key::CategoryAlignment,
            Category::Phylogeny => Key::CategoryPhylogeny,
        }
    }
}

/// Reading steps on the codon wheel: first base, second base, third base, and
/// the amino acid the triplet codes for.
pub const READ_STEPS: usize = 4;

/// Phase of the current trace, shown next to the step counter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The wheel lighting up one reading step at a time.
    Read,
    /// Alignment table being filled.
    Fill,
    /// Traceback walking the chosen cells.
    Trace,
    /// Tree clusters being merged.
    Merge,
}

/// Everything the viewer replays.
#[derive(Resource)]
pub struct Demo {
    /// Open scene.
    pub scene: Scene,
    /// Triplet the wheel is reading.
    pub codon: Codon,
    /// Alignment scoring scheme.
    pub scoring: Scoring,
    /// Alignment recurrence.
    pub align_mode: AlignMode,
    /// Index into `ALIGN_EXAMPLES`.
    pub align_index: usize,
    /// Alignment trace for the current example.
    pub align: AlignTrace,
    /// Index into `EDIT_EXAMPLES`.
    pub edit_index: usize,
    /// Edit-distance trace, always the unit-cost scheme.
    pub edit: AlignTrace,
    /// Index into `DP_EXAMPLES`.
    pub dp_index: usize,
    /// Dynamic-programming trace, also unit cost but on a tiny table.
    pub dp: AlignTrace,
    /// Distance model.
    pub distance: DistanceModel,
    /// Index into `TREE_EXAMPLES`.
    pub tree_index: usize,
    /// Clustering trace for the current example.
    pub tree: TreeTrace,
    /// Bumped whenever a table trace is rebuilt.
    pub table_rev: u64,
    /// Bumped whenever `tree` is rebuilt.
    pub tree_rev: u64,
    /// Example id from the command line that matched nothing.
    pub unknown_example: Option<String>,
}

impl Demo {
    /// Resolves the command line into concrete traces.
    pub fn new(options: &Options) -> Self {
        let align_mode = match options
            .mode
            .as_deref()
            .map(str::to_ascii_lowercase)
            .as_deref()
        {
            Some("local") | Some("sw") => AlignMode::Local,
            _ => AlignMode::Global,
        };
        let distance = match options
            .distance
            .as_deref()
            .map(str::to_ascii_lowercase)
            .as_deref()
        {
            Some("jc") | Some("jukes-cantor") => DistanceModel::JukesCantor,
            _ => DistanceModel::P,
        };

        let mut align_index = 0;
        let mut edit_index = 0;
        let mut dp_index = 0;
        let mut tree_index = 0;
        let mut unknown_example = None;
        let mut codon = Codon::parse("AUG").expect("AUG is a codon");
        let mut scene =
            Scene::from_option(options.scene.as_deref()).unwrap_or(Scene::Align);

        if let Some(id) = options.example.as_deref() {
            if let Some(parsed) = Codon::parse(id) {
                codon = parsed;
                if options.scene.is_none() {
                    scene = Scene::Codon;
                }
            } else if let Some((index, found)) =
                find_example(ALIGN_EXAMPLES, id).map(|index| (index, Scene::Align))
            {
                align_index = index;
                if options.scene.is_none() {
                    scene = found;
                }
            } else if let Some((index, found)) =
                find_example(EDIT_EXAMPLES, id).map(|index| (index, Scene::Edit))
            {
                edit_index = index;
                if options.scene.is_none() {
                    scene = found;
                }
            } else if let Some((index, found)) =
                find_example(DP_EXAMPLES, id).map(|index| (index, Scene::Dp))
            {
                dp_index = index;
                if options.scene.is_none() {
                    scene = found;
                }
            } else if let Some(index) =
                TREE_EXAMPLES.iter().position(|entry| entry.id == id)
            {
                tree_index = index;
                if options.scene.is_none() {
                    scene = Scene::Tree;
                }
            } else {
                unknown_example = Some(id.to_owned());
            }
        }

        let align = ALIGN_EXAMPLES[align_index].trace(align_mode, Scoring::default());
        let edit = EDIT_EXAMPLES[edit_index].trace(AlignMode::Global, Scoring::edit());
        let dp = DP_EXAMPLES[dp_index].trace(AlignMode::Global, Scoring::edit());
        let tree = TREE_EXAMPLES[tree_index].trace(distance);
        Self {
            scene,
            codon,
            scoring: Scoring::default(),
            align_mode,
            align_index,
            align,
            edit_index,
            edit,
            dp_index,
            dp,
            distance,
            tree_index,
            tree,
            table_rev: 0,
            tree_rev: 0,
            unknown_example,
        }
    }

    /// Open table trace, or `None` while the tree or codon scene is up.
    pub fn table(&self) -> Option<&AlignTrace> {
        match self.scene {
            Scene::Dp => Some(&self.dp),
            Scene::Edit => Some(&self.edit),
            Scene::Align => Some(&self.align),
            Scene::Codon | Scene::Tree => None,
        }
    }

    /// Example behind the open table scene.
    pub fn table_example(&self) -> Option<&'static AlignExample> {
        match self.scene {
            Scene::Dp => Some(&DP_EXAMPLES[self.dp_index]),
            Scene::Edit => Some(&EDIT_EXAMPLES[self.edit_index]),
            Scene::Align => Some(&ALIGN_EXAMPLES[self.align_index]),
            Scene::Codon | Scene::Tree => None,
        }
    }

    /// Current tree example.
    pub fn tree_example(&self) -> &'static TreeExample {
        &TREE_EXAMPLES[self.tree_index]
    }

    /// Number of replayable states in the open scene.
    pub fn timeline_len(&self) -> usize {
        match self.scene {
            Scene::Codon => READ_STEPS,
            _ => match self.table() {
                Some(trace) => trace.timeline_len(),
                None => self.tree.merge_count() + 1,
            },
        }
    }

    /// Which phase `tick` belongs to.
    pub fn phase(&self, tick: usize) -> Phase {
        if self.scene == Scene::Codon {
            return Phase::Read;
        }
        match self.table() {
            Some(trace) if tick < trace.fill_steps() => Phase::Fill,
            Some(_) => Phase::Trace,
            None => Phase::Merge,
        }
    }

    /// Rebuilds the table trace of the open scene after a parameter change.
    pub fn rebuild_table(&mut self) {
        match self.scene {
            Scene::Dp => {
                self.dp =
                    DP_EXAMPLES[self.dp_index].trace(AlignMode::Global, Scoring::edit());
            }
            Scene::Edit => {
                self.edit = EDIT_EXAMPLES[self.edit_index]
                    .trace(AlignMode::Global, Scoring::edit());
            }
            Scene::Align => {
                self.align = ALIGN_EXAMPLES[self.align_index]
                    .trace(self.align_mode, self.scoring);
            }
            Scene::Codon | Scene::Tree => return,
        }
        self.table_rev += 1;
    }

    /// Rebuilds the tree trace after a model change.
    pub fn rebuild_tree(&mut self) {
        self.tree = TREE_EXAMPLES[self.tree_index].trace(self.distance);
        self.tree_rev += 1;
    }

    /// Switches scene, keeping every trace as it is.
    pub fn set_scene(&mut self, scene: Scene) {
        self.scene = scene;
    }

    /// Advances to the next example of the open scene, or the next codon on
    /// the wheel.
    pub fn next_example(&mut self) {
        match self.scene {
            Scene::Codon => {
                self.codon = self.codon.stepped(1);
                return;
            }
            Scene::Dp => {
                self.dp_index = (self.dp_index + 1) % DP_EXAMPLES.len();
            }
            Scene::Edit => {
                self.edit_index = (self.edit_index + 1) % EDIT_EXAMPLES.len();
            }
            Scene::Align => {
                self.align_index = (self.align_index + 1) % ALIGN_EXAMPLES.len();
            }
            Scene::Tree => {
                self.tree_index = (self.tree_index + 1) % TREE_EXAMPLES.len();
                self.rebuild_tree();
                return;
            }
        }
        self.rebuild_table();
    }

    /// Flips the parameter of the open scene: recurrence or distance model.
    /// The basics scenes have no parameter.
    pub fn toggle_parameter(&mut self) {
        match self.scene {
            Scene::Align => {
                self.align_mode = match self.align_mode {
                    AlignMode::Global => AlignMode::Local,
                    AlignMode::Local => AlignMode::Global,
                };
                self.rebuild_table();
            }
            Scene::Tree => {
                self.distance = match self.distance {
                    DistanceModel::P => DistanceModel::JukesCantor,
                    DistanceModel::JukesCantor => DistanceModel::P,
                };
                self.rebuild_tree();
            }
            Scene::Codon | Scene::Dp | Scene::Edit => {}
        }
    }

    /// Points the wheel at another triplet without walking the list.
    pub fn set_codon(&mut self, codon: Codon) {
        self.codon = codon;
    }
}

/// Position of `id` in an example list.
fn find_example(list: &'static [AlignExample], id: &str) -> Option<usize> {
    list.iter().position(|entry| entry.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_id_selects_the_matching_scene() {
        let options = Options {
            example: Some("apes".to_owned()),
            ..Default::default()
        };
        let demo = Demo::new(&options);
        assert_eq!(demo.scene, Scene::Tree);
        assert_eq!(demo.tree_example().id, "apes");
    }

    #[test]
    fn basics_examples_open_their_own_scene() {
        let dp = Demo::new(&Options {
            example: Some("dp-lecture".to_owned()),
            ..Default::default()
        });
        assert_eq!(dp.scene, Scene::Dp);

        let edit = Demo::new(&Options {
            example: Some("edit-words".to_owned()),
            ..Default::default()
        });
        assert_eq!(edit.scene, Scene::Edit);
        assert_eq!(edit.table().unwrap().best_cost(), 3);
    }

    #[test]
    fn an_unknown_example_is_reported_not_fatal() {
        let options = Options {
            example: Some("nope".to_owned()),
            ..Default::default()
        };
        let demo = Demo::new(&options);
        assert_eq!(demo.unknown_example.as_deref(), Some("nope"));
        assert_eq!(demo.scene, Scene::Align);
    }

    #[test]
    fn timeline_covers_the_traceback_for_alignment() {
        let demo = Demo::new(&Options::default());
        let trace = &demo.align;
        assert_eq!(demo.timeline_len(), trace.fill_steps() + trace.path.len());
        assert_eq!(demo.phase(0), Phase::Fill);
        assert_eq!(demo.phase(demo.timeline_len() - 1), Phase::Trace);
    }

    #[test]
    fn timeline_covers_one_state_per_merge_for_trees() {
        let options = Options {
            scene: Some("tree".to_owned()),
            ..Default::default()
        };
        let demo = Demo::new(&options);
        assert_eq!(demo.timeline_len(), demo.tree.merge_count() + 1);
        assert_eq!(demo.phase(0), Phase::Merge);
    }

    #[test]
    fn toggling_the_parameter_rebuilds_and_bumps_the_revision() {
        let mut demo = Demo::new(&Options::default());
        let before = demo.table_rev;
        demo.toggle_parameter();
        assert_eq!(demo.align_mode, AlignMode::Local);
        assert!(demo.table_rev > before);
    }

    #[test]
    fn the_basics_scenes_ignore_the_mode_key() {
        let mut demo = Demo::new(&Options {
            scene: Some("edit".to_owned()),
            ..Default::default()
        });
        let before = demo.table_rev;
        demo.toggle_parameter();
        assert_eq!(demo.align_mode, AlignMode::Global);
        assert_eq!(demo.table_rev, before);
    }

    #[test]
    fn every_scene_has_either_a_table_or_a_tree() {
        for scene in Scene::ALL {
            let demo = Demo::new(&Options {
                scene: Some(format!("{scene:?}").to_ascii_lowercase()),
                ..Default::default()
            });
            assert_eq!(demo.scene, scene);
            assert_eq!(demo.table().is_some(), scene.is_table());
            assert!(demo.timeline_len() > 1);
        }
    }

    #[test]
    fn the_basics_come_first_in_the_gallery_order() {
        assert_eq!(Scene::ALL[0].category(), Category::Basics);
        assert_eq!(Scene::ALL[1].category(), Category::Basics);
        assert_eq!(Scene::ALL.iter().filter(|s| s.is_table()).count(), 3);
    }
}
