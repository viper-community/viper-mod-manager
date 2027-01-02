import { useState } from "react";
import { t } from "./i18n";
import { defaultSortDir, loadSort, type MarketplaceSort, type SortDirection } from "./modFilters";

export function useModSort<K extends MarketplaceSort>(key: string, choices: readonly K[], fallback: K) {
  const [sort, setSort] = useState(() => loadSort(key, choices, fallback));
  function change(sortBy: K, sortDir = defaultSortDir(sortBy)) {
    setSort({ sortBy, sortDir });
    try {
      window.localStorage.setItem(key + "_by", sortBy);
      window.localStorage.setItem(key + "_dir", sortDir);
    } catch {
      // Keep the session choice even when storage is unavailable.
    }
  }
  return { ...sort, choices, change };
}

export function ModSortControls<K extends MarketplaceSort>({ id, choices, sortBy, sortDir, change }: {
  id: string;
  choices: readonly K[];
  sortBy: K;
  sortDir: SortDirection;
  change: (sortBy: K, sortDir?: SortDirection) => void;
}) {
  const direction = t(`app.marketplace.sort.dir.${sortDir}`);
  return (
    <div className="marketplace-sort-wrap">
      <label className="sr-only" htmlFor={id}>{t("app.marketplace.sort.label")}</label>
      <select
        id={id}
        className="marketplace-sort-select"
        value={sortBy}
        onChange={(e) => change(choices[e.currentTarget.selectedIndex])}
      >
        {choices.map((key) => (
          <option key={key} value={key}>{t(`app.marketplace.sort.${key === "default" ? "featured" : key}`)}</option>
        ))}
      </select>
      <button
        type="button"
        className={`marketplace-sort-dir-btn ${sortDir}`}
        onClick={() => change(sortBy, sortDir === "desc" ? "asc" : "desc")}
        aria-label={direction}
        title={direction}
        aria-pressed={sortDir === "asc"}
      >
        <span className="marketplace-sort-dir-icon" aria-hidden="true">
          {sortDir === "desc" ? "↓" : "↑"}
        </span>
      </button>
    </div>
  );
}
