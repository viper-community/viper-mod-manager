export type ModFramework = "viper" | "vise" | "external";
export type ModSourceBucket = "viper" | "community" | "vise" | "external";
export type ModSourceFilter = "all" | ModSourceBucket;
export type MarketplaceStatusFilter = "all" | "favorites" | "installed" | "updates" | "not_installed";
export type MarketplaceSort =
  | "default"
  | "downloads"
  | "date"
  | "rating"
  | "name"
  | "size"
  | "favorites"
  | "installed";
export type SortDirection = "desc" | "asc";

export const VALID_MARKETPLACE_SORTS: readonly MarketplaceSort[] = [
  "default",
  "downloads",
  "date",
  "rating",
  "name",
  "size",
  "favorites",
  "installed",
];

export function isValidMarketplaceSort(value: unknown): value is MarketplaceSort {
  return typeof value === "string" && (VALID_MARKETPLACE_SORTS as readonly string[]).includes(value);
}

export function isValidSortDirection(value: unknown): value is SortDirection {
  return value === "desc" || value === "asc";
}

export function defaultSortDir(sortBy: MarketplaceSort): SortDirection {
  return sortBy === "name" ? "asc" : "desc";
}

export const INSTALLED_SORTS = ["name", "date", "size"] as const;
export type InstalledSort = (typeof INSTALLED_SORTS)[number];

export function loadSort<K extends MarketplaceSort>(
  key: string, choices: readonly K[], fallback: K,
  storage: () => Pick<Storage, "getItem"> = () => window.localStorage
): { sortBy: K; sortDir: SortDirection } {
  try {
    const saved = storage();
    const raw = saved.getItem(key + "_by");
    const sortBy = choices.find((choice) => choice === raw);
    if (sortBy) {
      const dir = saved.getItem(key + "_dir");
      return { sortBy, sortDir: isValidSortDirection(dir) ? dir : defaultSortDir(sortBy) };
    }
  } catch {
    // Storage may be disabled.
  }
  return { sortBy: fallback, sortDir: defaultSortDir(fallback) };
}

export interface FilterableAuthor {
  name: string;
}

export interface FilterableStoreMod {
  id: string;
  name: string;
  version: string;
  author: FilterableAuthor | string;
  authors?: (FilterableAuthor | string)[];
  framework?: string | null;
  uiUrl?: string | null;
  size?: number;
  downloads?: number;
  addedAt?: string | null;
  updatedAt?: string | null;
  publishedAt?: string | null;
  releasedAt?: string | null;
  rating?: number | null;
  ratingCount?: number | null;
  tags?: string[];
  installed: string | null;
  compatible: boolean;
  beta?: { version: string } | null;
  onBeta?: boolean;
}

export interface FilterableInstalledMod {
  hasUpdate: boolean;
  replacedBy?: unknown | null;
  customUiHtml?: string | null;
  pinned?: string | null;
  betaOptIn?: boolean;
}

const OFFICIAL_VIPER_AUTHORS = new Set([
  "viper",
  "viper team",
  "viper community",
  "official viper",
  "viper official",
]);

/** SemVer precedence of `a` against `b` (-1, 0, 1), or null when either isn't SemVer. */
export function semverCompare(a: string, b: string): number | null {
  const re = /^v?(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z.-]+))?(?:\+[0-9A-Za-z.-]+)?$/;
  const ma = re.exec(a.trim());
  const mb = re.exec(b.trim());
  if (!ma || !mb) return null;
  for (let i = 1; i <= 3; i++) {
    const d = Number(ma[i]) - Number(mb[i]);
    if (d !== 0) return d < 0 ? -1 : 1;
  }
  const pa = ma[4];
  const pb = mb[4];
  if (!pa && !pb) return 0;
  if (!pa) return 1; // a release is newer than its pre-releases
  if (!pb) return -1;
  const xa = pa.split(".");
  const xb = pb.split(".");
  for (let i = 0; i < Math.max(xa.length, xb.length); i++) {
    if (xa[i] === undefined) return -1;
    if (xb[i] === undefined) return 1;
    const na = /^\d+$/.test(xa[i]);
    const nb = /^\d+$/.test(xb[i]);
    if (na && nb) {
      const d = Number(xa[i]) - Number(xb[i]);
      if (d !== 0) return d < 0 ? -1 : 1;
    } else if (na !== nb) {
      return na ? -1 : 1;
    } else if (xa[i] !== xb[i]) {
      return xa[i] < xb[i] ? -1 : 1;
    }
  }
  return 0;
}

/**
 * Whether the catalog's `version` is an update for an installed copy at `installed`: strictly newer
 * when both are SemVer (a copy ahead of the store, like a launcher's bundled build, is never offered
 * a "downgrade update"); any difference for a label that isn't SemVer ("outdated").
 */
export function wantsUpdate(installed: string, version: string): boolean {
  const c = semverCompare(version, installed);
  return c === null ? installed !== version : c > 0;
}

export interface ModUpdateOptions {
  pinned?: boolean;
  betaOptIn?: boolean;
}

export function isModUpdateAvailable(
  m: Pick<FilterableStoreMod, "installed" | "version" | "compatible" | "beta">,
  options: ModUpdateOptions = {}
): boolean {
  if (options.pinned || !m.installed || !m.compatible) return false;
  if (wantsUpdate(m.installed, m.version)) return true;
  if (options.betaOptIn && m.beta?.version && wantsUpdate(m.installed, m.beta.version)) {
    return true;
  }
  return false;
}

export function modFramework(m: Pick<FilterableStoreMod, "framework">): ModFramework {
  const fw = (m.framework || "viper").trim().toLowerCase();
  if (fw === "vise") return "vise";
  if (fw === "external") return "external";
  return "viper";
}

function primaryAuthorName(author: FilterableAuthor | string): string {
  return typeof author === "string" ? author : author?.name || "";
}

export function isOfficialViperMod(mod: Pick<FilterableStoreMod, "author">): boolean {
  const normalized = primaryAuthorName(mod.author).trim().toLowerCase().replace(/\s+/g, " ");
  return OFFICIAL_VIPER_AUTHORS.has(normalized);
}

/**
 * Disjoint source bucket so `viper + community + vise + external === all`:
 * - `"vise"`: VISE framework mods
 * - `"external"`: external (developer-hosted) mods
 * - `"viper"`: official VIper mods
 * - `"community"`: community VIper mods
 */
export function modSourceBucket(mod: Pick<FilterableStoreMod, "author" | "framework">): ModSourceBucket {
  const fw = modFramework(mod);
  if (fw === "vise") return "vise";
  if (fw === "external") return "external";
  return isOfficialViperMod(mod) ? "viper" : "community";
}

export function matchesModSource(
  mod: Pick<FilterableStoreMod, "author" | "framework">,
  filter: ModSourceFilter
): boolean {
  return filter === "all" || modSourceBucket(mod) === filter;
}

export interface ModSourceCounts {
  all: number;
  viper: number;
  community: number;
  vise: number;
  external: number;
}

export function countModSources<T extends Pick<FilterableStoreMod, "author" | "framework">>(
  mods: readonly T[]
): ModSourceCounts {
  let viper = 0;
  let community = 0;
  let vise = 0;
  let external = 0;
  for (const m of mods) {
    const bucket = modSourceBucket(m);
    if (bucket === "viper") viper++;
    else if (bucket === "community") community++;
    else if (bucket === "vise") vise++;
    else external++;
  }
  return { all: mods.length, viper, community, vise, external };
}

export function matchesModStatus<
  T extends Pick<FilterableStoreMod, "id" | "installed" | "version" | "compatible" | "beta">,
>(
  mod: T,
  filter: MarketplaceStatusFilter,
  favoriteIds: ReadonlySet<string>,
  hasPendingUpdate: (m: T) => boolean = (m) => isModUpdateAvailable(m)
): boolean {
  if (filter === "all") return true;
  if (filter === "favorites") return favoriteIds.has(mod.id);
  if (filter === "installed") return Boolean(mod.installed);
  if (filter === "updates") return hasPendingUpdate(mod);
  return !mod.installed;
}

export interface ModStatusCounts {
  all: number;
  installed: number;
  not_installed: number;
  updates: number;
  favorites: number;
}

export function countModStatuses<
  T extends Pick<FilterableStoreMod, "id" | "installed" | "version" | "compatible" | "beta">,
>(
  mods: readonly T[],
  favoriteIds: ReadonlySet<string>,
  hasPendingUpdate: (m: T) => boolean = (m) => isModUpdateAvailable(m)
): ModStatusCounts {
  let installed = 0;
  let not_installed = 0;
  let updates = 0;
  let favorites = 0;
  for (const m of mods) {
    if (favoriteIds.has(m.id)) favorites++;
    if (m.installed) {
      installed++;
      if (hasPendingUpdate(m)) updates++;
    } else {
      not_installed++;
    }
  }
  return {
    all: mods.length,
    installed,
    not_installed,
    updates,
    favorites,
  };
}

export function hasStoreModSettingsUi(
  m: Pick<FilterableStoreMod, "uiUrl">,
  local?: Pick<FilterableInstalledMod, "customUiHtml"> | null
): boolean {
  return Boolean((m.uiUrl && m.uiUrl.trim().length > 0) || (local?.customUiHtml && local.customUiHtml.trim().length > 0));
}

export function hasInstalledModSettingsUi(
  m: Pick<FilterableInstalledMod, "customUiHtml">,
  store?: Pick<FilterableStoreMod, "uiUrl"> | null
): boolean {
  return Boolean((m.customUiHtml && m.customUiHtml.trim().length > 0) || (store?.uiUrl && store.uiUrl.trim().length > 0));
}

export function parseModTimestamp(
  mod: Pick<FilterableStoreMod, "updatedAt" | "addedAt" | "publishedAt" | "releasedAt">,
): number | null {
  const candidates = [mod.updatedAt, mod.addedAt, mod.publishedAt, mod.releasedAt];
  for (const raw of candidates) {
    if (typeof raw === "number" && Number.isFinite(raw) && raw > 0) {
      return raw;
    }
    if (typeof raw !== "string") continue;
    const trimmed = raw.trim();
    if (!trimmed) continue;
    if (/^\d+(\.\d+)?$/.test(trimmed)) {
      const n = Number(trimmed);
      if (Number.isFinite(n) && n > 0) {
        return n < 1e12 ? n * 1000 : n;
      }
    }
    const parsed = Date.parse(trimmed);
    if (Number.isFinite(parsed)) {
      return parsed;
    }
  }
  return null;
}

export function modRatingValue(
  mod: Pick<FilterableStoreMod, "rating" | "ratingCount">,
): number | null {
  if (typeof mod.rating !== "number" || !Number.isFinite(mod.rating)) return null;
  if (typeof mod.ratingCount === "number" && Number.isFinite(mod.ratingCount) && mod.ratingCount <= 0) {
    return null;
  }
  return mod.rating;
}

function compareNames(a: string, b: string): number {
  return a.localeCompare(b, undefined, { sensitivity: "base", numeric: true });
}

function compareDates(a: number | null, b: number | null, dir: number): number {
  if (a === null) return b === null ? 0 : 1;
  if (b === null) return -1;
  return (a - b) * dir;
}

function compareSizes(a?: number, b?: number): number {
  return (Number(a) || 0) - (Number(b) || 0);
}

export interface SortStoreModsOptions<T> {
  sortBy: MarketplaceSort;
  sortDir?: SortDirection;
  favoriteIds: ReadonlySet<string>;
  hasPendingUpdate?: (m: T) => boolean;
  isUpcoming?: (m: T) => boolean;
  /** Float mods with pending updates to the top while updates are available (default: true). */
  pinUpdatesFirst?: boolean;
}

export function sortStoreMods<
  T extends Pick<
    FilterableStoreMod,
    | "id"
    | "name"
    | "installed"
    | "version"
    | "compatible"
    | "downloads"
    | "beta"
    | "size"
    | "addedAt"
    | "updatedAt"
    | "publishedAt"
    | "releasedAt"
    | "rating"
    | "ratingCount"
  >,
>(mods: readonly T[], options: SortStoreModsOptions<T>): T[] {
  const {
    sortBy,
    sortDir = defaultSortDir(sortBy),
    favoriteIds,
    hasPendingUpdate = (m) => isModUpdateAvailable(m),
    isUpcoming = () => false,
    pinUpdatesFirst = true,
  } = options;
  const dir = sortDir === "asc" ? 1 : -1;

  return mods
    .map((m, i) => ({
      m,
      i,
      upd: pinUpdatesFirst && hasPendingUpdate(m) ? 0 : 1,
      upcoming: isUpcoming(m) ? 1 : 0,
    }))
    .sort((a, b) => {
      if (a.upd !== b.upd) return a.upd - b.upd;
      const dlA = Number(a.m.downloads) || 0;
      const dlB = Number(b.m.downloads) || 0;

      if (sortBy === "downloads") {
        const diff = (dlA - dlB) * dir;
        return diff !== 0 ? diff : a.i - b.i;
      }

      if (sortBy === "date") {
        return compareDates(parseModTimestamp(a.m), parseModTimestamp(b.m), dir) || (dlB - dlA) || (a.i - b.i);
      }

      if (sortBy === "rating") {
        const ra = modRatingValue(a.m);
        const rb = modRatingValue(b.m);
        if (ra !== null && rb !== null) {
          const diff = (ra - rb) * dir;
          if (diff !== 0) return diff;
          const ca = Number(a.m.ratingCount) || 0;
          const cb = Number(b.m.ratingCount) || 0;
          const countDiff = (ca - cb) * dir;
          if (countDiff !== 0) return countDiff;
          const dlDiff = (dlA - dlB) * dir;
          return dlDiff !== 0 ? dlDiff : a.i - b.i;
        }
        if (ra !== null) return -1;
        if (rb !== null) return 1;
        // Gracefully fall back to downloads when unrated.
        const dlDiff = (dlA - dlB) * dir;
        return dlDiff !== 0 ? dlDiff : a.i - b.i;
      }

      if (sortBy === "name") {
        return compareNames(a.m.name, b.m.name) * dir || a.i - b.i;
      }

      if (sortBy === "size") {
        return compareSizes(a.m.size, b.m.size) * dir || a.i - b.i;
      }

      if (sortBy === "favorites") {
        const fa = favoriteIds.has(a.m.id) ? 1 : 0;
        const fb = favoriteIds.has(b.m.id) ? 1 : 0;
        if (fa !== fb) return (fa - fb) * dir;
        const dlDiff = (dlA - dlB) * dir;
        return dlDiff !== 0 ? dlDiff : a.i - b.i;
      }

      if (sortBy === "installed") {
        const ra = a.m.installed ? 1 : 0;
        const rb = b.m.installed ? 1 : 0;
        if (ra !== rb) return (ra - rb) * dir;
        const dlDiff = (dlA - dlB) * dir;
        return dlDiff !== 0 ? dlDiff : a.i - b.i;
      }

      // "default": keep installable mods ahead of upcoming (unreleased minViperVersion) entries.
      if (a.upcoming !== b.upcoming) return a.upcoming - b.upcoming;
      return sortDir === "asc" ? b.i - a.i : a.i - b.i;
    })
    .map(({ m }) => m);
}

export function hasInstalledPendingUpdate(m: Pick<FilterableInstalledMod, "hasUpdate" | "replacedBy">): boolean {
  return Boolean(m.hasUpdate || m.replacedBy);
}

interface InstalledRow {
  m: { enabled: boolean; displayName: string; name: string; size: number; modifiedAt?: number | null };
  store?: { name: string };
}

export function installedTitle({ m, store }: InstalledRow): string {
  return m.displayName || store?.name || m.name;
}

export function sortInstalledRows<T extends InstalledRow>(
  rows: readonly T[], sortBy: InstalledSort = "name", sortDir = defaultSortDir(sortBy)
): T[] {
  const dir = sortDir === "asc" ? 1 : -1;
  return [...rows].sort((a, b) => {
    if (a.m.enabled !== b.m.enabled) return a.m.enabled ? -1 : 1;
    if (sortBy === "date") {
      const diff = compareDates(a.m.modifiedAt ?? null, b.m.modifiedAt ?? null, dir);
      if (diff) return diff;
    }
    if (sortBy === "size") {
      const diff = compareSizes(a.m.size, b.m.size);
      if (diff) return diff * dir;
    }
    return compareNames(installedTitle(a), installedTitle(b)) * (sortBy === "name" ? dir : 1);
  });
}

export function partitionPendingUpdates<T>(
  items: readonly T[],
  isPending: (item: T) => boolean
): { updates: T[]; rest: T[] } {
  const updates: T[] = [];
  const rest: T[] = [];
  for (const item of items) {
    if (isPending(item)) updates.push(item);
    else rest.push(item);
  }
  return { updates, rest };
}
