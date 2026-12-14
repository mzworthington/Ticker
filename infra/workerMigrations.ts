export type WorkerScriptMigrations = {
  newTag: string;
  newSqliteClasses: string[];
};

/**
 * Cloudflare applies a Durable Object migration once. A later script upload that
 * repeats it without old_tag is rejected: got tag '' when the script is already on v1.
 */
export function workerScriptMigrations(
  appliedTag: string | undefined,
): WorkerScriptMigrations | undefined {
  if (appliedTag === "v1") return undefined;
  return {
    newTag: "v1",
    newSqliteClasses: ["PicoWatchdog"],
  };
}
