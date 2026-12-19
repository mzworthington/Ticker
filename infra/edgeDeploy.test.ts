import assert from "node:assert/strict";
import test from "node:test";

import { edgeDeployFlags, skyDeployNeeded, thameslinkDeployNeeded } from "./edgeDeploy";

test("sky worker changes deploy the sky edge only", () => {
  const paths = ["crates/sky-worker/src/lib.rs"];
  assert.equal(skyDeployNeeded(paths), true);
  assert.equal(thameslinkDeployNeeded(paths), false);
});

test("thameslink worker changes deploy the thameslink edge only", () => {
  const paths = ["crates/ticker-worker/src/lib.rs"];
  assert.equal(thameslinkDeployNeeded(paths), true);
  assert.equal(skyDeployNeeded(paths), false);
});

test("sky infra changes deploy the sky edge only", () => {
  const paths = ["infra/sky/index.ts"];
  assert.equal(skyDeployNeeded(paths), true);
  assert.equal(thameslinkDeployNeeded(paths), false);
});

test("thameslink infra changes deploy the thameslink edge only", () => {
  const paths = ["infra/index.ts"];
  assert.equal(thameslinkDeployNeeded(paths), true);
  assert.equal(skyDeployNeeded(paths), false);
});

test("shared bearer helper changes deploy both edges", () => {
  const paths = ["crates/edge-auth/src/lib.rs"];
  assert.equal(thameslinkDeployNeeded(paths), true);
  assert.equal(skyDeployNeeded(paths), true);
});

test("sky protocol changes deploy the sky edge only", () => {
  const paths = ["crates/sky-protocol/src/lib.rs"];
  assert.equal(skyDeployNeeded(paths), true);
  assert.equal(thameslinkDeployNeeded(paths), false);
});

test("thameslink protocol changes deploy the thameslink edge only", () => {
  const paths = ["crates/ticker-protocol/src/lib.rs"];
  assert.equal(thameslinkDeployNeeded(paths), true);
  assert.equal(skyDeployNeeded(paths), false);
});

test("sky hostname defaults deploy the sky edge only", () => {
  const paths = ["infra/skyDefaults.ts"];
  assert.equal(skyDeployNeeded(paths), true);
  assert.equal(thameslinkDeployNeeded(paths), false);
});

test("ci workflow changes deploy both edges", () => {
  const paths = [".github/workflows/ci.yml"];
  assert.equal(thameslinkDeployNeeded(paths), true);
  assert.equal(skyDeployNeeded(paths), true);
});

test("edge deploy flags name each product independently", () => {
  assert.deepEqual(edgeDeployFlags(["crates/sky-worker/src/lib.rs"]), {
    thameslink: false,
    sky: true,
  });
});
