# HelixLang 已迁到独立仓

图形语言（DSL、IR、SVG / HTML / PDF 写出端、`hxs` 命令行）现在住在独立仓
[`../../helixlang`](../../helixlang)，规格与白名单的正式文本是那一仓的
[`docs/HELIXLANG.md`](../../helixlang/docs/HELIXLANG.md)。

- 本仓库各处写的 `HELIXLANG.md §N` 都指那一份，编号不变。
- `§5` 之后不是语言本身，而是**参考绑定**：`assets/scenes/<scene>/figure.hxs`、`scene_figure`
  的页槽位、`copy.*.txt`。这些约定在 `crates/helixplay-app`，不在图语言里。
- 本仓按**已发布包**编译：`helixplay-app` 写 `helixlang = "0.2.0"`，`Cargo.lock` 带 source 与
  checksum。要用旁边检出里尚未发版的改动，临时加
  `cargo test --config 'patch.crates-io.helixlang.path="../helixlang"'`（`build` / `run` 同理），
  用完**不带 `--config`** 再跑一次 `cargo check`，让 `Cargo.lock` 改回 registry 条目——带路径
  条目的 lock 不许提交。
