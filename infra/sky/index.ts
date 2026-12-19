import * as fs from "node:fs";
import * as path from "node:path";

import * as cloudflare from "@pulumi/cloudflare";
import * as pulumi from "@pulumi/pulumi";

import { skyHostname } from "../skyDefaults";
import { zoneLookupArgs } from "../zoneLookup";

const config = new pulumi.Config();
const accountId = config.require("accountId");
const zoneName = config.get("zoneName") ?? "mzworthington.co.uk";
const hostname = config.get("hostname") ?? skyHostname();
const workerName = config.get("workerName") ?? "sky-ticker";

const skyApiKey = pulumi.secret(process.env.SKY_TICKER_API_KEY ?? "");
const adsbLolApiKey = pulumi.secret(process.env.ADSBLOL_API_KEY ?? "");

const workerBuildDir = path.resolve(process.cwd(), "../../crates/sky-worker/build");
const shimPath = path.join(workerBuildDir, "index.js");
const wasmPath = path.join(workerBuildDir, "index_bg.wasm");
if (!fs.existsSync(shimPath) || !fs.existsSync(wasmPath)) {
  throw new Error(
    "Worker build missing (expected build/index.js + build/index_bg.wasm). Run: cd crates/sky-worker && worker-build --release",
  );
}

const zone = cloudflare.getZoneOutput(zoneLookupArgs(zoneName));

const workerScript = new cloudflare.WorkersScript("sky-ticker-worker", {
  accountId,
  scriptName: workerName,
  content: fs.readFileSync(shimPath, "utf8"),
  mainModule: "index.js",
  contentType: "application/javascript+module",
  compatibilityDate: "2026-11-01",
  files: {
    "index_bg.wasm": {
      contentBase64: fs.readFileSync(wasmPath).toString("base64"),
      contentType: "application/wasm",
    },
  },
  bindings: [
    { name: "SKY_TICKER_API_KEY", type: "secret_text", text: skyApiKey },
    { name: "ADSBLOL_API_KEY", type: "secret_text", text: adsbLolApiKey },
    { name: "HOME_LAT", type: "plain_text", text: "51.0056" },
    { name: "HOME_LON", type: "plain_text", text: "-0.1053" },
    { name: "NEARBY_RADIUS_NM", type: "plain_text", text: "10" },
  ],
});

const workerDomain = new cloudflare.WorkersCustomDomain("sky-ticker-domain", {
  accountId,
  zoneId: zone.zoneId,
  zoneName,
  hostname,
  service: workerScript.scriptName,
});

export const endpointUrl = pulumi.interpolate`https://${workerDomain.hostname}`;
export const workerScriptName = workerScript.scriptName;
