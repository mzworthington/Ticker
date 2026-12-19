function pathTouches(changedPath: string, prefix: string): boolean {
  return changedPath === prefix || changedPath.startsWith(`${prefix}/`);
}

export function skyDeployNeeded(changedPaths: readonly string[]): boolean {
  return changedPaths.some(
    (changedPath) =>
      pathTouches(changedPath, "crates/sky-worker") ||
      pathTouches(changedPath, "crates/sky-protocol") ||
      pathTouches(changedPath, "crates/edge-auth") ||
      skyOwnedInfraPath(changedPath) ||
      changedPath === ".github/workflows/ci.yml",
  );
}

function skyOwnedInfraPath(changedPath: string): boolean {
  return (
    pathTouches(changedPath, "infra/sky") ||
    changedPath === "infra/skyDefaults.ts" ||
    changedPath === "infra/skyDefaults.test.ts"
  );
}

function thameslinkInfraPath(changedPath: string): boolean {
  return pathTouches(changedPath, "infra") && !skyOwnedInfraPath(changedPath);
}

export function thameslinkDeployNeeded(changedPaths: readonly string[]): boolean {
  return changedPaths.some(
    (changedPath) =>
      pathTouches(changedPath, "crates/ticker-worker") ||
      pathTouches(changedPath, "crates/ticker-protocol") ||
      pathTouches(changedPath, "crates/edge-auth") ||
      thameslinkInfraPath(changedPath) ||
      changedPath === ".github/workflows/ci.yml",
  );
}

export function edgeDeployFlags(changedPaths: readonly string[]): {
  thameslink: boolean;
  sky: boolean;
} {
  return {
    thameslink: thameslinkDeployNeeded(changedPaths),
    sky: skyDeployNeeded(changedPaths),
  };
}
