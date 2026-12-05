//! The `hxs` binary, run for real.
//!
//! `src/bin/hxs.rs`'s own tests decide where a path lands; these run the
//! executable and check what a *batch* does — which is the promise
//! `HELIXSVG.md` §7 makes and no unit test over `destination()` can keep.
//!
//! Every case works in its own directory under the system temp dir, so the
//! tests can run in parallel and leave no files behind.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const HXS: &str = env!("CARGO_BIN_EXE_hxs");

/// A figure that compiles, and a broken one that must not take the batch down
/// with it.
const GOOD: &str = "line (0, 0) (10, 10) stroke=text;\n";
const BROKEN: &str = "line (0, 0);\n";

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hxs-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("建不了临时目录");
    dir
}

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(HXS)
        .current_dir(dir)
        .args(args)
        .output()
        .expect("hxs 起不来")
}

#[test]
fn a_batch_writes_one_file_per_input() {
    let dir = scratch("batch");
    fs::write(dir.join("one.hxs"), GOOD).unwrap();
    fs::write(dir.join("two.hxs"), GOOD).unwrap();

    let out = run(&dir, &["one.hxs", "two.hxs", "-o", "out"]);
    assert!(out.status.success(), "批量应该成功：{out:?}");
    assert!(dir.join("out").join("one.svg").is_file());
    assert!(dir.join("out").join("two.svg").is_file());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn one_broken_source_leaves_the_rest_written() {
    let dir = scratch("broken");
    fs::write(dir.join("good.hxs"), GOOD).unwrap();
    fs::write(dir.join("bad.hxs"), BROKEN).unwrap();

    let out = run(&dir, &["bad.hxs", "good.hxs", "-o", "out"]);
    assert!(!out.status.success(), "有一个坏文件，退出码要非零");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("bad.hxs"),
        "诊断要带文件名，批量里才知道是哪一份：{stderr}"
    );
    assert!(
        dir.join("out").join("good.svg").is_file(),
        "坏文件不该连累后面的"
    );
    assert!(!dir.join("out").join("bad.svg").exists());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn stdout_refuses_more_than_one_input() {
    let dir = scratch("stdout");
    fs::write(dir.join("one.hxs"), GOOD).unwrap();
    fs::write(dir.join("two.hxs"), GOOD).unwrap();

    let out = run(&dir, &["one.hxs", "two.hxs", "-s"]);
    assert!(!out.status.success(), "两个输入不能都塞进 stdout");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("只能配一个输入"),
        "要说清为什么拒绝"
    );
    assert!(out.stdout.is_empty(), "被拒绝时不该写半截 SVG");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn an_out_with_an_html_extension_is_one_page() {
    let dir = scratch("html");
    fs::write(dir.join("fig.hxs"), GOOD).unwrap();

    let out = run(&dir, &["fig.hxs", "-o", "page.html", "-H"]);
    assert!(out.status.success(), "{out:?}");
    let page = fs::read_to_string(dir.join("page.html")).unwrap();
    assert!(page.contains("<svg"), "HTML 里要嵌着那张 SVG");
    assert!(page.contains("<!doctype html>"));
    let _ = fs::remove_dir_all(&dir);
}
