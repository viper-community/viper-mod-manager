import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import {
  formatLikeRate,
  formatRatingBadge,
  formatRelativeTime,
  pickTopRatingReminder,
  type RatingReminderItem,
} from "../src/ModFeedback";

describe("in-launcher ratings, likes, comments & reminder helpers", () => {
  test("formatRatingBadge formats valid averages and hides unrated mods", () => {
    expect(formatRatingBadge(null, 0)).toBeNull();
    expect(formatRatingBadge(4.5, 0)).toBeNull();
    expect(formatRatingBadge(0, 5)).toBeNull();
    expect(formatRatingBadge(4.75, 12)).toBe("4.8 (12)");
    expect(formatRatingBadge(5, 1)).toBe("5.0 (1)");
  });

  test("formatLikeRate formats positive percentages and omits zero/null", () => {
    expect(formatLikeRate(null)).toBeNull();
    expect(formatLikeRate(0)).toBeNull();
    expect(formatLikeRate(14.2)).toBe("14.2% of downloads");
  });

  test("formatRelativeTime formats seconds, minutes, hours, and days cleanly", () => {
    const now = Date.parse("2026-12-31T23:00:00.000Z");
    expect(formatRelativeTime("2026-12-31T22:59:30.000Z", now)).toBe("just now");
    expect(formatRelativeTime("2026-12-31T22:45:00.000Z", now)).toBe("15m ago");
    expect(formatRelativeTime("2026-12-31T20:00:00.000Z", now)).toBe("3h ago");
    expect(formatRelativeTime("2026-12-26T23:00:00.000Z", now)).toBe("5d ago");
    expect(formatRelativeTime("not-a-date", now)).toBe("");
  });

  test("pickTopRatingReminder returns the first eligible reminder or null", () => {
    expect(pickTopRatingReminder([])).toBeNull();
    expect(pickTopRatingReminder(undefined)).toBeNull();
    const list: RatingReminderItem[] = [
      {
        modId: "kerosene",
        modName: "Kerosene Trainer",
        modVersion: "1.2.0",
        installedAt: 1700000000,
        sessionsPlayed: 2,
      },
      {
        modId: "kbm",
        modName: "Native KBM",
        modVersion: "0.3.0",
        installedAt: 1700001000,
        sessionsPlayed: 0,
      },
    ];
    expect(pickTopRatingReminder(list)?.modId).toBe("kerosene");
  });

  test("App.tsx and ModFeedback.tsx wire all feedback and reminder IPC actions", () => {
    const appSrc = readFileSync(join(import.meta.dir, "../src/App.tsx"), "utf8");
    const fbSrc = readFileSync(join(import.meta.dir, "../src/ModFeedback.tsx"), "utf8");

    expect(appSrc).toContain('type: "mod_feedback_get"');
    expect(appSrc).toContain('type: "mod_feedback_rate"');
    expect(appSrc).toContain('type: "mod_feedback_like"');
    expect(appSrc).toContain('type: "mod_feedback_comment"');
    expect(appSrc).toContain('type: "mod_feedback_delete_comment"');
    expect(appSrc).toContain('type: "dismiss_rating_reminder"');
    expect(appSrc).toContain('type: "set_rate_reminders"');
    expect(appSrc).toContain("ModFeedbackSection");
    expect(appSrc).toContain("RatingReminderBanner");
    expect(appSrc).toContain("Mod rating reminders");

    expect(fbSrc).toContain("Enjoying");
    expect(fbSrc).toContain("Turn off rating reminders");
    expect(fbSrc).toContain("Creator");
    expect(fbSrc).toContain("Post Comment");
  });
});
