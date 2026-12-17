# @drawnw/core

[drawnw](https://github.com/drawnw/spec) ファイルを読み込み・検査するライブラリ。
[drawnw-core](https://github.com/drawnw/drawnw-core) (Rust) を WebAssembly にしたもので、ブラウザと Node.js の両方で動く。
CLI の `drawnw-check` と同じ結果を返す。

```console
$ npm install @drawnw/core
```

```js
// ブラウザ / バンドラ: 最初に init() で .wasm を読み込む
import init, { check, parse } from "@drawnw/core";
await init();

const result = check(yamlText, "ja"); // { ok, errorCount, warningCount, diagnostics }
const parsed = parse(yamlText);       // { ok, value, hasComments, diagnostics } (スキーマは検証しない)
```

```js
// Node.js: init() は不要
import { check } from "@drawnw/core";
```

drawnw の内容の型は `@drawnw/core/types` にある。

```ts
import type { DrawnwDocument } from "@drawnw/core/types";
```

API とルールの説明は [drawnw-core の README](https://github.com/drawnw/drawnw-core#readme) を参照。
