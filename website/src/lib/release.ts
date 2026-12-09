export type UserOs = 'windows' | 'macos' | 'linux' | 'unknown';
export type UserArch = 'x64' | 'arm64' | 'unknown';

export interface ReleaseAsset {
  name: string;
  downloadUrl: string;
  size?: number;
  os: 'windows' | 'macos' | 'linux';
  kind: 'installer' | 'portable' | 'deb' | 'dmg';
  arch: 'x64' | 'arm64';
  labelEn: string;
  labelRu: string;
  badge: string;
  recommended?: boolean;
}

export interface ReleaseData {
  tagName: string;
  version: string;
  publishedAt?: string;
  htmlUrl: string;
  assets: ReleaseAsset[];
}

export const GITHUB_REPO = 'kobaltgit/StatCraft';
export const DEFAULT_VERSION = '0.4.12';
export const DEFAULT_TAG = `v${DEFAULT_VERSION}`;

/**
 * Constructs direct GitHub asset download URL based on release tag and filename
 */
export function getAssetDownloadUrl(tagName: string, assetName: string): string {
  return `https://github.com/${GITHUB_REPO}/releases/download/${tagName}/${assetName}`;
}

type AssetTuple = [
  name: string,
  os: ReleaseAsset['os'],
  kind: ReleaseAsset['kind'],
  arch: ReleaseAsset['arch'],
  labelEn: string,
  labelRu: string,
  badge: string,
  recommended?: boolean,
];

const STANDARD_ASSET_SPECS: AssetTuple[] = [
  ['statcraft-windows-x64-installer.exe', 'windows', 'installer', 'x64', 'Windows x64 Installer (Setup .exe)', 'Установщик Windows x64 (Setup .exe)', '.exe', true],
  ['statcraft-windows-x64.zip', 'windows', 'portable', 'x64', 'Windows x64 Portable (.zip)', 'Портативная сборка Windows x64 (.zip)', '.zip'],
  ['statcraft-windows-arm64-installer.exe', 'windows', 'installer', 'arm64', 'Windows ARM64 Installer (Setup .exe)', 'Установщик Windows ARM64 (Setup .exe)', '.exe', true],
  ['statcraft-windows-arm64.zip', 'windows', 'portable', 'arm64', 'Windows ARM64 Portable (.zip)', 'Портативная сборка Windows ARM64 (.zip)', '.zip'],
  ['statcraft-macos-arm64.dmg', 'macos', 'dmg', 'arm64', 'macOS Apple Silicon (M1/M2/M3/M4 .dmg)', 'macOS Apple Silicon (M1/M2/M3/M4 .dmg)', '.dmg', true],
  ['statcraft-macos-arm64.tar.gz', 'macos', 'portable', 'arm64', 'macOS Apple Silicon Portable (.tar.gz)', 'macOS Apple Silicon Portable (.tar.gz)', '.tar.gz'],
  ['statcraft-macos-x64.dmg', 'macos', 'dmg', 'x64', 'macOS Intel (.dmg)', 'macOS Intel (.dmg)', '.dmg'],
  ['statcraft-macos-x64.tar.gz', 'macos', 'portable', 'x64', 'macOS Intel Portable (.tar.gz)', 'macOS Intel Portable (.tar.gz)', '.tar.gz'],
  ['statcraft-linux-x64.deb', 'linux', 'deb', 'x64', 'Linux Debian / Ubuntu (.deb)', 'Linux Debian / Ubuntu (.deb)', '.deb', true],
  ['statcraft-linux-x64.AppImage', 'linux', 'portable', 'x64', 'Linux Universal (.AppImage)', 'Linux Универсальный (.AppImage)', '.AppImage'],
  ['statcraft-linux-x64.tar.gz', 'linux', 'portable', 'x64', 'Linux Portable (.tar.gz)', 'Linux Портативный архив (.tar.gz)', '.tar.gz'],
];

/**
 * Builds the standard matrix of release assets conforming to .github/workflows/release.yml
 */
export function buildStandardAssets(tagName: string): ReleaseAsset[] {
  return STANDARD_ASSET_SPECS.map(([name, os, kind, arch, labelEn, labelRu, badge, recommended]) => ({
    name,
    downloadUrl: getAssetDownloadUrl(tagName, name),
    os,
    kind,
    arch,
    labelEn,
    labelRu,
    badge,
    ...(recommended ? { recommended } : {}),
  }));
}

export const FALLBACK_RELEASE: ReleaseData = {
  tagName: DEFAULT_TAG,
  version: DEFAULT_VERSION,
  publishedAt: '2026-12-02T09:00:00Z',
  htmlUrl: `https://github.com/${GITHUB_REPO}/releases/tag/${DEFAULT_TAG}`,
  assets: buildStandardAssets(DEFAULT_TAG),
};

interface NavigatorUAData {
  platform?: string;
  getHighEntropyValues?: (hints: string[]) => Promise<{ architecture?: string }>;
}

/**
 * Client-side user OS and architecture detector
 */
export function detectUserOs(): { os: UserOs; arch: UserArch; labelEn: string; labelRu: string } {
  if (typeof window === 'undefined') {
    return { os: 'windows', arch: 'x64', labelEn: 'Windows (x64)', labelRu: 'Windows (x64)' };
  }

  const ua = window.navigator.userAgent.toLowerCase();
  const uaData = (window.navigator as unknown as { userAgentData?: NavigatorUAData }).userAgentData;
  const platform = (uaData?.platform || window.navigator.platform || '').toLowerCase();

  // 1. Windows detection
  if (platform.includes('win') || ua.includes('windows') || ua.includes('win32') || ua.includes('win64')) {
    const isArm = ua.includes('arm64') || ua.includes('aarch64') || ua.includes('win64; arm');
    const arch: UserArch = isArm ? 'arm64' : 'x64';
    return {
      os: 'windows',
      arch,
      labelEn: isArm ? 'Windows (ARM64)' : 'Windows',
      labelRu: isArm ? 'Windows (ARM64)' : 'Windows',
    };
  }

  // 2. macOS detection
  if (platform.includes('mac') || ua.includes('macintosh') || ua.includes('mac os x')) {
    // Distinguish Apple Silicon (ARM64) vs Intel (x64)
    // In modern macOS, Apple Silicon is standard. If ua explicitly indicates Intel x86_64 and not arm:
    const isIntel = ua.includes('intel') && !ua.includes('arm');
    const arch: UserArch = isIntel ? 'x64' : 'arm64';
    const archLabel = arch === 'arm64' ? 'Apple Silicon' : 'Intel';
    return {
      os: 'macos',
      arch,
      labelEn: `macOS (${archLabel})`,
      labelRu: `macOS (${archLabel})`,
    };
  }

  // 3. Linux detection
  if (platform.includes('linux') || (ua.includes('linux') && !ua.includes('android'))) {
    return { os: 'linux', arch: 'x64', labelEn: 'Linux', labelRu: 'Linux' };
  }

  return { os: 'unknown', arch: 'x64', labelEn: 'Other OS', labelRu: 'Другие ОС' };
}

/**
 * Queries Chromium User-Agent Client Hints high-entropy architecture to detect Windows on ARM64
 */
export async function detectUserArchAsync(os: UserOs, fallbackArch: UserArch): Promise<UserArch> {
  if (typeof window === 'undefined' || os !== 'windows') {
    return fallbackArch;
  }
  const uaData = (window.navigator as unknown as { userAgentData?: NavigatorUAData }).userAgentData;
  if (!uaData?.getHighEntropyValues) {
    return fallbackArch;
  }
  try {
    const values = await uaData.getHighEntropyValues(['architecture']);
    if (values.architecture && values.architecture.toLowerCase().includes('arm')) {
      return 'arm64';
    }
  } catch {
    // Ignore permission or unsupported UA-CH failures
  }
  return fallbackArch;
}

/**
 * Returns primary recommended asset for the given user OS and architecture
 */
export function getPrimaryAsset(release: ReleaseData, os: UserOs, arch?: UserArch): ReleaseAsset {
  const assets = release.assets && release.assets.length > 0 ? release.assets : FALLBACK_RELEASE.assets;

  if (os === 'windows') {
    const targetArch = arch === 'arm64' ? 'arm64' : 'x64';
    return (
      assets.find((a) => a.os === 'windows' && a.kind === 'installer' && a.arch === targetArch) ||
      assets.find((a) => a.os === 'windows' && a.kind === 'installer') ||
      assets[0]
    );
  }

  if (os === 'macos') {
    const targetArch = arch === 'x64' ? 'x64' : 'arm64';
    // Match dmg with matching arch, fallback to arm64 dmg
    return (
      assets.find((a) => a.os === 'macos' && a.kind === 'dmg' && a.arch === targetArch) ||
      assets.find((a) => a.os === 'macos' && a.kind === 'dmg') ||
      assets[0]
    );
  }

  if (os === 'linux') {
    // Prefer .deb installer
    return (
      assets.find((a) => a.os === 'linux' && a.kind === 'deb') ||
      assets.find((a) => a.os === 'linux') ||
      assets[0]
    );
  }

  // Default fallback to Windows installer
  return assets.find((a) => a.os === 'windows' && a.kind === 'installer') || assets[0];
}
