import { readFileSync } from "node:fs";

import { edgeDeployFlags } from "./edgeDeploy";

const changedPaths = readFileSync(0, "utf8")
  .split(/\r?\n/)
  .map((line) => line.trim())
  .filter((line) => line.length > 0);

const flags = edgeDeployFlags(changedPaths);
process.stdout.write(`thameslink=${flags.thameslink}\nsky=${flags.sky}\n`);
