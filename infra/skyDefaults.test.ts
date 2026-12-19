import assert from "node:assert/strict";
import { test } from "node:test";

import { skyHostname } from "./skyDefaults";

test("sky ticker hostname stays on the dedicated sky-ticker host", () => {
  assert.equal(skyHostname(), "sky-ticker.mzworthington.co.uk");
});
