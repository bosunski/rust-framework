import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Miniflare } from "miniflare";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const build = new URL("./build/", import.meta.url);
const [script, wasm] = await Promise.all([
  readFile(new URL("index.js", build), "utf8"),
  readFile(new URL("index_bg.wasm", build)),
]);

test("the portable Laravel clock path reads both clocks in workerd", async (t) => {
  const runtime = createRuntime(t);
  const before = Date.now();

  const response = await runtime.dispatchFetch("http://clock.test/portable");
  const milliseconds = Number(await response.text());

  assert.equal(response.status, 200);
  assert.ok(milliseconds >= before && milliseconds <= Date.now());
});

for (const clock of ["instant", "system-time"]) {
  test(`the original Rust clock traps in workerd (${clock})`, { timeout: 5000 }, async (t) => {
    const panic = Promise.withResolvers();
    const runtime = createRuntime(t, ({ message }) => {
      if (message.includes("Rust panic:")) {
        panic.resolve(message);
      }
    });

    const response = await runtime.dispatchFetch(`http://clock.test/legacy/${clock}`);
    await response.text();

    assert.equal(response.status, 500);
    assert.match(await panic.promise, /time not implemented on this platform/);
  });
}

function createRuntime(t, handleStructuredLogs) {
  const runtime = new Miniflare({
    handleStructuredLogs,
    workers: [{
      config: {
        name: "laravel-clock-probe",
        compatibilityDate: "2026-12-03",
        manifest: {
          mainModule: "index.js",
          modulesRoot: fileURLToPath(build),
          modules: {
            "index.js": { type: "esm", contents: script },
            "index_bg.wasm": { type: "wasm", contents: wasm },
          },
        },
      },
    }],
  });
  t.after(() => runtime.dispose());
  return runtime;
}
