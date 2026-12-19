import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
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

test("CI detect writes printer flags without pnpm stdout", () => {
  const workflowFromInfra = resolve(
    process.cwd(),
    "../.github/workflows/ci.yml",
  );
  const workflowPath = existsSync(workflowFromInfra)
    ? workflowFromInfra
    : resolve(process.cwd(), ".github/workflows/ci.yml");
  const workflow = readFileSync(workflowPath, "utf8");
  assert.match(workflow, /printEdgeDeploy\.ts/);
  assert.doesNotMatch(
    workflow,
    /pnpm[^\n]*exec[^\n]*printEdgeDeploy\.ts[^\n]*GITHUB_OUTPUT/,
  );
});

test("CI releases sky-pico firmware on sky-pico-v tags", () => {
  const workflowFromInfra = resolve(
    process.cwd(),
    "../.github/workflows/ci.yml",
  );
  const workflowPath = existsSync(workflowFromInfra)
    ? workflowFromInfra
    : resolve(process.cwd(), ".github/workflows/ci.yml");
  const workflow = readFileSync(workflowPath, "utf8");
  assert.match(workflow, /release-sky-pico:/);
  assert.match(workflow, /sky-pico-v\*/);
  assert.match(workflow, /cargo build -p sky-pico --release --target thumbv8m.main-none-eabihf/);
});
