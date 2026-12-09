# helixsvg 已迁到独立仓

图形语言（DSL、IR、SVG 写出端、`hxs` 命令行）现在住在独立仓
[`../helixsvg`](../helixsvg)，规格与白名单的正式文本是那一仓的
[`docs/HELIXSVG.md`](../helixsvg/docs/HELIXSVG.md)。

- 本仓库各处写的 `HELIXSVG.md §N` 都指那一份，编号不变。
- `§5` 之后不是语言本身，而是**参考绑定**：`assets/scenes/<scene>/figure.hxs`、`scene_figure`
  的页槽位、`copy.*.txt`。这些约定在 `crates/helixplay-app`，不在图语言里。
- 装依赖时本仓的 `helixplay-app` 用 `path = "../../../helixsvg"` 指过去，检出时两个仓要并排。
