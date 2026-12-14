import assert from "node:assert/strict";
import test from "node:test";

import { workerScriptMigrations } from "./workerMigrations";

test("omits migrations once the v1 Durable Object tag is already on the script", () => {
  assert.equal(workerScriptMigrations("v1"), undefined);
});
