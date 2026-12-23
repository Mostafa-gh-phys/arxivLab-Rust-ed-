import { buildReleasePlan } from '../utils/releaseHelpers';

export { buildReleasePlan } from '../utils/releaseHelpers';
export type { ReleasePlan } from '../utils/releaseHelpers';

export interface ReleaseMetaSummary {
  tag: string;
  displayVersion: string;
  safeVersion: string;
  appImageFileName: string;
  isSemVer: boolean;
}

export function summarizeReleaseMeta(rawInput: string): ReleaseMetaSummary {
  const plan = buildReleasePlan(rawInput);
  return {
    tag: plan.rawTag,
    displayVersion: plan.displayVersion,
    safeVersion: plan.safeFilenameVersion,
    appImageFileName: plan.appImageFilename,
    isSemVer: plan.isStrictSemver,
  };
}

export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return '0 B';
  const units = ['B', 'KB', 'MB', 'GB'];
  let idx = 0;
  let val = bytes;
  while (val >= 1024 && idx < units.length - 1) {
    val /= 1024;
    idx += 1;
  }
  return `${val >= 10 || idx === 0 ? val.toFixed(0) : val.toFixed(1)} ${units[idx]}`;
}
