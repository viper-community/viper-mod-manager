import { describe, it } from "node:test";
import assert from "node:assert/strict";
import {
  defaultSortDir,
  isValidMarketplaceSort,
  isValidSortDirection,
  modRatingValue,
  parseModTimestamp,
  sortStoreMods,
  type FilterableStoreMod,
} from "../src/modFilters.ts";

const SAMPLE_MODS: FilterableStoreMod[] = [
  {
    id: "trainer",
    name: "F4 Trainer",
    version: "0.2.43",
    author: "VIper Community",
    downloads: 12000,
    size: 850_000,
    updatedAt: "2026-12-10T10:00:00Z",
    rating: 4.9,
    ratingCount: 120,
    installed: "0.2.40",
    compatible: true,
  },
  {
    id: "vr",
    name: "VR Mod",
    version: "1.0.0",
    author: "VR Dev",
    downloads: 4500,
    size: 4_200_000,
    addedAt: "2026-12-18T12:00:00Z",
    rating: 4.9,
    ratingCount: 30,
    installed: "1.0.0",
    compatible: true,
  },
  {
    id: "alpha",
    name: "Alpha Camera 2",
    version: "1.0.0",
    author: "Cam Dev",
    downloads: 900,
    size: 120_000,
    publishedAt: "2026-11-01T00:00:00Z",
    rating: 3.4,
    ratingCount: 8,
    installed: null,
    compatible: true,
  },
  {
    id: "alpha10",
    name: "Alpha Camera 10",
    version: "1.0.0",
    author: "Cam Dev",
    downloads: 3200,
    size: 500_000,
    releasedAt: "2026-12-01T00:00:00Z",
    rating: null,
    ratingCount: 0,
    installed: null,
    compatible: true,
  },
  {
    id: "undated",
    name: "Zero Date Mod",
    version: "0.1.0",
    author: "Someone",
    downloads: 250,
    size: 40_000,
    updatedAt: "not-a-date",
    rating: 5.0,
    ratingCount: 0,
    installed: null,
    compatible: true,
  },
];

const emptyFavs = new Set<string>();
const ids = (list: FilterableStoreMod[]) => list.map((m) => m.id);

describe("storeSort helpers in modFilters", () => {
  it("validates sort keys and directions", () => {
    assert.equal(isValidMarketplaceSort("date"), true);
    assert.equal(isValidMarketplaceSort("rating"), true);
    assert.equal(isValidMarketplaceSort("downloads"), true);
    assert.equal(isValidMarketplaceSort("size"), true);
    assert.equal(isValidMarketplaceSort("bogus"), false);
    assert.equal(isValidSortDirection("desc"), true);
    assert.equal(isValidSortDirection("asc"), true);
    assert.equal(isValidSortDirection("up"), false);
  });

  it("picks smart default direction per sort key", () => {
    assert.equal(defaultSortDir("name"), "asc");
    assert.equal(defaultSortDir("default"), "desc");
    assert.equal(defaultSortDir("downloads"), "desc");
    assert.equal(defaultSortDir("date"), "desc");
    assert.equal(defaultSortDir("rating"), "desc");
    assert.equal(defaultSortDir("size"), "desc");
    assert.equal(defaultSortDir("favorites"), "desc");
    assert.equal(defaultSortDir("installed"), "desc");
  });

  it("parses timestamps across fallback fields and ignores invalid values", () => {
    assert.equal(parseModTimestamp({ updatedAt: "2026-12-10T00:00:00Z" }), Date.parse("2026-12-10T00:00:00Z"));
    assert.equal(parseModTimestamp({ updatedAt: "bad", addedAt: "2026-12-05T00:00:00Z" }), Date.parse("2026-12-05T00:00:00Z"));
    assert.equal(parseModTimestamp({ publishedAt: "1765000000" }), 1765000000 * 1000);
    assert.equal(parseModTimestamp({ releasedAt: "2026-12-01T00:00:00Z" }), Date.parse("2026-12-01T00:00:00Z"));
    assert.equal(parseModTimestamp({ updatedAt: "", addedAt: null }), null);
  });

  it("treats missing or zero-count ratings as unrated", () => {
    assert.equal(modRatingValue({ rating: 4.5, ratingCount: 10 }), 4.5);
    assert.equal(modRatingValue({ rating: 4.5 }), 4.5);
    assert.equal(modRatingValue({ rating: 5.0, ratingCount: 0 }), null);
    assert.equal(modRatingValue({ rating: null }), null);
  });
});

describe("sortStoreMods (desc and asc)", () => {
  it("sorts featured (default) desc and asc without pinning updates", () => {
    assert.deepEqual(
      ids(sortStoreMods(SAMPLE_MODS, { sortBy: "default", sortDir: "desc", favoriteIds: emptyFavs, pinUpdatesFirst: false })),
      ["trainer", "vr", "alpha", "alpha10", "undated"],
    );
    assert.deepEqual(
      ids(sortStoreMods(SAMPLE_MODS, { sortBy: "default", sortDir: "asc", favoriteIds: emptyFavs, pinUpdatesFirst: false })),
      ["undated", "alpha10", "alpha", "vr", "trainer"],
    );
  });

  it("sorts downloads desc and asc", () => {
    assert.deepEqual(
      ids(sortStoreMods(SAMPLE_MODS, { sortBy: "downloads", sortDir: "desc", favoriteIds: emptyFavs, pinUpdatesFirst: false })),
      ["trainer", "vr", "alpha10", "alpha", "undated"],
    );
    assert.deepEqual(
      ids(sortStoreMods(SAMPLE_MODS, { sortBy: "downloads", sortDir: "asc", favoriteIds: emptyFavs, pinUpdatesFirst: false })),
      ["undated", "alpha", "alpha10", "vr", "trainer"],
    );
  });

  it("sorts date desc (newest first) and asc (oldest first), keeping undated last", () => {
    assert.deepEqual(
      ids(sortStoreMods(SAMPLE_MODS, { sortBy: "date", sortDir: "desc", favoriteIds: emptyFavs, pinUpdatesFirst: false })),
      ["vr", "trainer", "alpha10", "alpha", "undated"],
    );
    assert.deepEqual(
      ids(sortStoreMods(SAMPLE_MODS, { sortBy: "date", sortDir: "asc", favoriteIds: emptyFavs, pinUpdatesFirst: false })),
      ["alpha", "alpha10", "trainer", "vr", "undated"],
    );
  });

  it("sorts rating desc and asc with ratingCount tie-break and downloads fallback for unrated", () => {
    assert.deepEqual(
      ids(sortStoreMods(SAMPLE_MODS, { sortBy: "rating", sortDir: "desc", favoriteIds: emptyFavs, pinUpdatesFirst: false })),
      ["trainer", "vr", "alpha", "alpha10", "undated"],
    );
    assert.deepEqual(
      ids(sortStoreMods(SAMPLE_MODS, { sortBy: "rating", sortDir: "asc", favoriteIds: emptyFavs, pinUpdatesFirst: false })),
      ["alpha", "vr", "trainer", "undated", "alpha10"],
    );
  });

  it("sorts name asc (A-Z numeric) and desc (Z-A numeric)", () => {
    assert.deepEqual(
      ids(sortStoreMods(SAMPLE_MODS, { sortBy: "name", sortDir: "asc", favoriteIds: emptyFavs, pinUpdatesFirst: false })),
      ["alpha", "alpha10", "trainer", "vr", "undated"],
    );
    assert.deepEqual(
      ids(sortStoreMods(SAMPLE_MODS, { sortBy: "name", sortDir: "desc", favoriteIds: emptyFavs, pinUpdatesFirst: false })),
      ["undated", "vr", "trainer", "alpha10", "alpha"],
    );
  });

  it("sorts file size desc and asc", () => {
    assert.deepEqual(
      ids(sortStoreMods(SAMPLE_MODS, { sortBy: "size", sortDir: "desc", favoriteIds: emptyFavs, pinUpdatesFirst: false })),
      ["vr", "trainer", "alpha10", "alpha", "undated"],
    );
    assert.deepEqual(
      ids(sortStoreMods(SAMPLE_MODS, { sortBy: "size", sortDir: "asc", favoriteIds: emptyFavs, pinUpdatesFirst: false })),
      ["undated", "alpha", "alpha10", "trainer", "vr"],
    );
  });

  it("sorts favorites desc (favorites first) and asc (non-favorites first)", () => {
    const favs = new Set(["alpha", "vr"]);
    assert.deepEqual(
      ids(sortStoreMods(SAMPLE_MODS, { sortBy: "favorites", sortDir: "desc", favoriteIds: favs, pinUpdatesFirst: false })),
      ["vr", "alpha", "trainer", "alpha10", "undated"],
    );
    assert.deepEqual(
      ids(sortStoreMods(SAMPLE_MODS, { sortBy: "favorites", sortDir: "asc", favoriteIds: favs, pinUpdatesFirst: false })),
      ["undated", "alpha10", "trainer", "alpha", "vr"],
    );
  });

  it("sorts installed desc (installed first) and asc (not installed first), while still pinning updates when enabled", () => {
    assert.deepEqual(
      ids(sortStoreMods(SAMPLE_MODS, { sortBy: "installed", sortDir: "desc", favoriteIds: emptyFavs, pinUpdatesFirst: false })),
      ["trainer", "vr", "alpha10", "alpha", "undated"],
    );
    assert.deepEqual(
      ids(sortStoreMods(SAMPLE_MODS, { sortBy: "installed", sortDir: "asc", favoriteIds: emptyFavs, pinUpdatesFirst: false })),
      ["undated", "alpha", "alpha10", "vr", "trainer"],
    );
    // With pinUpdatesFirst: true (default), trainer (has update) floats to top even on installed asc
    assert.equal(
      sortStoreMods(SAMPLE_MODS, { sortBy: "installed", sortDir: "asc", favoriteIds: emptyFavs })[0].id,
      "trainer",
    );
  });
});
