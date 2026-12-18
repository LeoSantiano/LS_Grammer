const repository = 'LeoSantiano/LS_Grammer';
const versionPattern = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/;

export type UpdateStatus = 'idle' | 'checking' | 'current' | 'failed' | { version: string };

export function newerWindowsRelease(installed: string, release: unknown): string | null {
  if (!release || typeof release !== 'object') return null;
  const { tag_name, draft, prerelease, assets } = release as Record<string, unknown>;
  if (draft !== false || prerelease !== false || typeof tag_name !== 'string' || !tag_name.startsWith('v')) return null;

  const offered = tag_name.slice(1);
  if (!versionPattern.test(offered) || !versionPattern.test(installed)) return null;
  const current = installed.split('.').map(BigInt);
  const candidate = offered.split('.').map(BigInt);
  const difference = candidate.findIndex((part, index) => part !== current[index]);
  if (difference === -1 || candidate[difference] < current[difference]) return null;

  const installer = `Writiq_${offered}_x64-setup.exe`;
  return Array.isArray(assets) && assets.some((asset) => asset?.state === 'uploaded' && asset.name === installer)
    ? offered : null;
}

export function windowsReleasePage(version: string) {
  return `https://github.com/${repository}/releases/tag/v${version}`;
}

export async function checkWindowsUpdate(installed: string): Promise<string | null> {
  const response = await fetch(`https://api.github.com/repos/${repository}/releases/latest`, {
    credentials: 'omit',
    redirect: 'error',
    headers: { Accept: 'application/vnd.github+json' },
    signal: AbortSignal.timeout(8000),
  });
  if (response.status === 404) return null;
  if (!response.ok) throw new Error(`Update check failed (${response.status})`);
  return newerWindowsRelease(installed, await response.json());
}
