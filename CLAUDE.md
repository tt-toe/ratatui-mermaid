# ratatui-mermaid — Port Plan

## 概要

[beautiful-mermaid](https://github.com/lukilabs/beautiful-mermaid) の ASCII/Unicode レンダリング部分を Rust + ratatui に移植するプロジェクト。
出力は **ASCII文字 + Unicode Box-Drawing グリフ** のみ（ANSI色なし、SVGなし）。

---

## アーキテクチャ比較

| 元 (TypeScript)           | 移植先 (Rust)                         |
|---------------------------|---------------------------------------|
| ELK.js (graph layout)     | 独自階層グリッドレイアウト実装         |
| Mermaid パーサー (regex)  | 独自パーサー (`regex` crate)           |
| 2D char canvas (JS array) | `Vec<Vec<char>>` キャンバス            |
| A* pathfinder             | A* 実装 (`pathfinding` crate 検討)     |
| SVG / ASCII 出力          | ASCII/グリフ文字列のみ                 |
| ratatui なし              | `Widget` trait 実装                   |

---

## クレート構成

```
ratatui-mermaid/
├── CLAUDE.md
├── Cargo.toml
└── src/
    ├── lib.rs               # 公開 API: render_mermaid(text) -> String
    ├── main.rs              # デモ TUI アプリ
    │
    ├── parser/
    │   ├── mod.rs           # ダイアグラム種別検出・ディスパッチ
    │   ├── types.rs         # MermaidGraph, MermaidNode, MermaidEdge 等
    │   ├── flowchart.rs     # graph/flowchart パーサー
    │   ├── sequence.rs      # sequenceDiagram パーサー
    │   ├── class.rs         # classDiagram パーサー
    │   ├── er.rs            # erDiagram パーサー
    │   └── state.rs         # stateDiagram-v2 パーサー
    │
    ├── layout/
    │   ├── mod.rs
    │   ├── grid.rs          # フローチャート用：階層グリッド配置
    │   └── sequence.rs      # シーケンス図用：カラム配置
    │
    ├── render/
    │   ├── mod.rs
    │   ├── types.rs         # Canvas, AsciiNode, AsciiEdge, CharRole 等
    │   ├── canvas.rs        # 2D char grid, mergeCanvases, junctionMap
    │   ├── draw.rs          # ノード形状描画
    │   ├── pathfinder.rs    # A* エッジルーティング
    │   ├── flowchart.rs     # フローチャートレンダラー
    │   ├── sequence.rs      # シーケンス図レンダラー
    │   ├── class.rs         # クラス図レンダラー
    │   └── er.rs            # ER図レンダラー
    │
    └── widget.rs            # ratatui Widget 実装
```

---

## 対応ダイアグラム種別（優先順）

| 優先度 | 種別                    | 備考                                  |
|--------|-------------------------|---------------------------------------|
| 1      | flowchart / graph       | 最も一般的。TD/LR/BT/RL 対応          |
| 2      | stateDiagram-v2         | フローチャートと構造が近い             |
| 3      | sequenceDiagram         | カラム配置。別ロジック                 |
| 4      | classDiagram            | レベル配置。関係線が複雑              |
| 5      | erDiagram               | crow's foot 記法                      |

---

## ASCII/グリフ文字セット

### Box-Drawing 文字（Unicode）

```
角: ┌ ┐ └ ┘   ╭ ╮ ╯ ╰  (rounded corners for some shapes)
横: ─          縦: │
T字: ┬ ┴ ├ ┤   十字: ┼
二重: ╔ ╗ ╚ ╝ ═ ║  (state-end など特殊ノード)
点線: ╌ ╎     (dotted edges)
```

### ノード形状マッピング

| Mermaid 記法     | 形状               | ASCII 表現例                        |
|------------------|--------------------|-------------------------------------|
| `[text]`         | Rectangle          | `┌────┐` / `│text│` / `└────┘`     |
| `(text)`         | Rounded            | `╭────╮` / `│text│` / `╰────╯`     |
| `{text}`         | Diamond            | `◇` or `/text\`                     |
| `((text))`       | Circle             | `( text )`                          |
| `>text]`         | Asymmetric         | `>text]`                            |
| `[/text/]`       | Parallelogram      | `/text/`                            |
| `[(text)]`       | Cylinder           | `⌒text⌒` / box with curved top     |
| `[*]` (state)    | Pseudo-state       | `◉` or `[*]`                        |

### エッジ記法

| Mermaid  | ASCII      | スタイル        |
|----------|------------|-----------------|
| `-->`    | `──▶`      | solid arrow     |
| `-.->`   | `╌╌▶`      | dotted arrow    |
| `==>`    | `══▶`      | thick arrow     |
| `---`    | `───`      | no arrow        |

---

## 実装ステップ

### Phase 1: プロジェクト骨格
- [ ] `Cargo.toml` 設定（依存クレート選定）
- [ ] `src/lib.rs` 公開 API スケルトン
- [ ] `src/main.rs` デモ TUI (ハードコードされたサンプル図)

### Phase 2: パーサー
- [ ] `types.rs` — `MermaidGraph`, `MermaidNode`, `MermaidEdge` 定義
- [ ] `flowchart.rs` — graph/flowchart パーサー
  - ノード形状パース（多文字デリミタ優先）
  - エッジパース（`-->`, `-.->`, `==>`, ラベル付き）
  - サブグラフ
- [ ] `state.rs` — stateDiagram-v2 パーサー
- [ ] `sequence.rs` — sequenceDiagram パーサー

### Phase 3: レイアウトエンジン（ELK.js 代替）
- [ ] `layout/grid.rs` — 階層グリッド配置
  - ルートノード特定（in-degree=0）
  - レベル別配置
  - 衝突検出・シフト（4グリッド単位）
  - 3×3 ブロック予約
  - カラム幅・行高さ計算
- [ ] `layout/sequence.rs` — カラム配置

### Phase 4: ASCII レンダラー
- [ ] `render/canvas.rs` — 2D char グリッド
  - `Canvas = Vec<Vec<char>>`
  - `mergeCanvases()` + `JUNCTION_MAP`
  - `canvasToString()` → `String`
  - 垂直反転（BT レイアウト用）
- [ ] `render/draw.rs` — ノード描画
  - 形状別コーナー文字
  - テキスト中央揃え（複数行対応）
  - グリッド寸法に合わせたサイズ調整
- [ ] `render/pathfinder.rs` — A* エッジルーティング
  - マンハッタン距離ヒューリスティック
  - コーナーペナルティ
  - パス最適化（collinear 点除去）
- [ ] `render/flowchart.rs` — 統合レンダラー

### Phase 5: ratatui Widget
- [ ] `widget.rs` — `MermaidWidget` struct
  - `Widget` trait 実装
  - スクロール対応（図がターミナルより大きい場合）
  - `StatefulWidget` 検討（カーソル操作）

### Phase 6: デモ & テスト
- [ ] サンプル Mermaid 図のレンダリングテスト
- [ ] `main.rs` にインタラクティブデモ

---

## 主要クレート依存

```toml
[dependencies]
ratatui = "0.29"
crossterm = "0.28"
regex = "1"

# A* 検討（自前実装でも可）
# pathfinding = "4"
```

---

## 既知の制約・課題

### ELK.js 非使用
- ELK.js は Rust に移植不可。独自の階層グリッドレイアウトを実装する。
- 元実装の `grid.ts` が ELK を使わずグリッド配置しているため、その部分を移植する。

### ダイアグラム複雑性
- **自己参照エッジ**（`A --> A`）: パスルーティングが特殊処理必要
- **並列エッジ**（同じ2ノード間の複数エッジ）: edge bundling
- **サブグラフ内方向上書き**: 親と子で direction が違う場合

### 文字幅
- Unicode グリフは東アジア環境で幅2になる可能性あり
- ratatui の `unicode_width` を使って整合性を保つ

### ダイヤモンド形状（`{}`）
- Box-drawing では自然な菱形が描けない → `/ \` と `\ /` で代替

---

## 未決定事項（要質問）

1. ダイヤモンド形状をどう描くか（ASCII斜線 or 角丸矩形 + ラベル）
2. classDiagram の関係線（`<|--`, `o--`, `*--` 等）の矢印グリフ選択
3. `sequenceDiagram` の activation boxes（縦長矩形）を実装するか
4. `erDiagram` の crow's foot 記法に使うグリフ（`<|`, `>|`, `o|` 等）
5. ratatui Widget のスクロール方式（`ScrollView` 外部クレート vs 自前オフセット）

---

## 参考

- [beautiful-mermaid src/ascii/](https://github.com/lukilabs/beautiful-mermaid/tree/main/src/ascii)
- [ratatui docs](https://docs.rs/ratatui)
- [Unicode Box Drawing Block](https://www.unicode.org/charts/PDF/U2500.pdf)
- [Mermaid 構文リファレンス](https://mermaid.js.org/syntax/flowchart.html)
