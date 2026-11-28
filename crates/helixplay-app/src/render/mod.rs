//! Render-side extras: the frosted-glass composite behind HUD panels.
//!
//! `bevy_ui` has no backdrop filter, so panels are blurred by a fullscreen pass
//! that samples the tonemapped frame; see `glass.rs`.

mod glass;

pub use glass::{GlassPlugin, GlassSurface};

#[cfg(test)]
mod shader_checks {
    //! Parses and validates every WGSL source in the crate.
    //!
    //! A shader is only handed to the driver once a scene opens, and a typo in
    //! WGSL survives `cargo build` untouched; naga is the front end wgpu runs
    //! before creating a pipeline, so this fails exactly where that would.
    //! Borrowed from starwhirl's `render::shader_checks`.

    use std::path::{Path, PathBuf};

    fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect(&path, out);
            } else if path
                .extension()
                .is_some_and(|extension| extension == "wgsl")
            {
                out.push(path);
            }
        }
    }

    #[test]
    fn every_shader_parses_and_validates() {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut shaders = Vec::new();
        collect(&source, &mut shaders);
        shaders.sort();

        // The composite and the downsample passes; a walk that finds nothing
        // would turn this test into a no-op, so the count is part of the deal.
        assert!(
            shaders.len() >= 2,
            "found {} shaders under {}",
            shaders.len(),
            source.display()
        );

        for path in shaders {
            let name = path
                .strip_prefix(&source)
                .unwrap_or(&path)
                .display()
                .to_string();
            let text = std::fs::read_to_string(&path).expect("shader source");
            let module = naga::front::wgsl::parse_str(&text).unwrap_or_else(|error| {
                panic!("{name}: {}", error.emit_to_string(&text))
            });
            let mut validator = naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::default(),
            );
            validator
                .validate(&module)
                .unwrap_or_else(|error| panic!("{name}: {error:?}"));
        }
    }
}
