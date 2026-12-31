//! Community feedback client (1–5 star ratings, likes, comments) for `https://viper-mods.com`
//! plus lightweight local state for Nexus-style "Rate your installed mods" reminders.
//!
//! Authentication reuses the player's `viper-mods.com` Better Auth Bearer session token managed by
//! [`crate::account`] (kept in Windows Credential Manager, never written to disk or logged).

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::account::{json_reply, request_with_headers, url_component, SITE};

const REMINDERS_FILE: &str = "rating-reminders.json";
/// Wait at least 1 hour after installing a mod (unless the player already completed a play session)
/// before gently nudging them to rate it.
pub const REMINDER_MIN_AGE_SECS: u64 = 3600;
const COMMENT_MIN_LEN: usize = 2;
const COMMENT_MAX_LEN: usize = 1500;
const MAX_FEEDBACK_BYTES: u64 = 2 << 20;

fn default_true() -> bool {
    true
}

/// Current UNIX timestamp in seconds.
pub fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeedbackUser {
    #[serde(default)]
    pub id: Value,
    #[serde(default)]
    pub username: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModComment {
    pub id: String,
    #[serde(default)]
    pub mod_id: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub mod_version: String,
    #[serde(default)]
    pub is_creator: bool,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub can_delete: bool,
}

/// Response of `GET /api/mods/:id/feedback`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModFeedback {
    pub mod_id: String,
    #[serde(default)]
    pub rating_avg: Option<f64>,
    #[serde(default)]
    pub rating_count: u64,
    #[serde(default)]
    pub my_rating: Option<u8>,
    #[serde(default)]
    pub likes_count: u64,
    #[serde(default)]
    pub my_liked: bool,
    #[serde(default)]
    pub downloads: u64,
    #[serde(default)]
    pub like_rate_pct: Option<f64>,
    #[serde(default)]
    pub comments_count: u64,
    #[serde(default)]
    pub authenticated: bool,
    #[serde(default)]
    pub current_user: Option<FeedbackUser>,
    #[serde(default)]
    pub comments: Vec<ModComment>,
}

/// Response of `POST /api/mods/:id/rating` (or `DELETE /api/mods/:id/rating`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RatingReply {
    #[serde(default)]
    pub ok: bool,
    pub mod_id: String,
    #[serde(default)]
    pub rating_avg: Option<f64>,
    #[serde(default)]
    pub rating_count: u64,
    #[serde(default)]
    pub my_rating: Option<u8>,
}

/// Response of `POST /api/mods/:id/like`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LikeReply {
    #[serde(default)]
    pub ok: bool,
    pub mod_id: String,
    #[serde(default)]
    pub liked: bool,
    #[serde(default)]
    pub likes_count: u64,
    #[serde(default)]
    pub downloads: u64,
    #[serde(default)]
    pub like_rate_pct: Option<f64>,
}

/// Response of `POST /api/mods/:id/comments`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommentReply {
    #[serde(default)]
    pub ok: bool,
    pub comment: ModComment,
    #[serde(default)]
    pub comments_count: u64,
}

/// Response of `DELETE /api/mods/:id/comments/:commentId`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteCommentReply {
    #[serde(default)]
    pub ok: bool,
    #[serde(default)]
    pub deleted: String,
    #[serde(default)]
    pub mod_id: String,
    #[serde(default)]
    pub comments_count: u64,
}

fn validate_mod_id(mod_id: &str) -> Result<&str, String> {
    let trimmed = mod_id.trim();
    if trimmed.is_empty()
        || trimmed.len() > 64
        || !trimmed
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        return Err("Invalid mod id.".into());
    }
    Ok(trimmed)
}

fn validate_comment_id(comment_id: &str) -> Result<&str, String> {
    let trimmed = comment_id.trim();
    if trimmed.len() < 10
        || trimmed.len() > 64
        || !trimmed.starts_with("cmt_")
        || !trimmed.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return Err("Invalid comment id.".into());
    }
    Ok(trimmed)
}

pub fn validate_comment_body(raw: &str) -> Result<String, String> {
    if raw
        .bytes()
        .any(|b| (b <= 0x08) || b == 0x0B || b == 0x0C || (0x0E..=0x1F).contains(&b) || b == 0x7F)
    {
        return Err("Comment contains invalid control characters.".into());
    }
    let normalized = raw.replace("\r\n", "\n").replace('\r', "\n");
    let trimmed = normalized.trim();
    let len = trimmed.chars().count();
    if len < COMMENT_MIN_LEN || len > COMMENT_MAX_LEN {
        return Err(format!(
            "Comment must be between {COMMENT_MIN_LEN} and {COMMENT_MAX_LEN} characters."
        ));
    }
    Ok(trimmed.to_string())
}

/// Fetches live star ratings, likes, and community comments for `mod_id`.
pub fn fetch_feedback(mod_id: &str, token: Option<&str>) -> Result<ModFeedback, String> {
    let id = validate_mod_id(mod_id)?;
    let url = format!("{SITE}/api/mods/{}/feedback", url_component(id));
    let (status, body) = request_with_headers("GET", &url, token, &[], None, MAX_FEEDBACK_BYTES)?;
    let v = json_reply(status, &body)?;
    serde_json::from_value(v).map_err(|_| tr!("native.account.badReply"))
}

/// Submits a 1–5 star rating for `mod_id`, or `0` to clear the player's rating.
pub fn set_rating(mod_id: &str, rating: u8, token: &str) -> Result<RatingReply, String> {
    let id = validate_mod_id(mod_id)?;
    if rating > 5 {
        return Err("Rating must be between 1 and 5 (or 0 to clear).".into());
    }
    let url = format!("{SITE}/api/mods/{}/rating", url_component(id));
    let payload = serde_json::json!({ "rating": rating });
    let (status, body) =
        request_with_headers("POST", &url, Some(token), &[], Some(&payload), 1 << 20)?;
    let v = json_reply(status, &body)?;
    serde_json::from_value(v).map_err(|_| tr!("native.account.badReply"))
}

/// Toggles the player's heart/like on `mod_id`.
pub fn toggle_like(mod_id: &str, token: &str) -> Result<LikeReply, String> {
    let id = validate_mod_id(mod_id)?;
    let url = format!("{SITE}/api/mods/{}/like", url_component(id));
    let (status, body) = request_with_headers("POST", &url, Some(token), &[], None, 1 << 20)?;
    let v = json_reply(status, &body)?;
    serde_json::from_value(v).map_err(|_| tr!("native.account.badReply"))
}

/// Posts a community comment on `mod_id`. Optionally forwards `dev_token` as `X-Viper-Dev-Token`
/// so verified mod authors get the `Creator` badge automatically.
pub fn post_comment(
    mod_id: &str,
    body_text: &str,
    mod_version: Option<&str>,
    token: &str,
    dev_token: Option<&str>,
) -> Result<CommentReply, String> {
    let id = validate_mod_id(mod_id)?;
    let clean = validate_comment_body(body_text)?;
    let url = format!("{SITE}/api/mods/{}/comments", url_component(id));
    let mut payload = serde_json::json!({ "body": clean });
    if let Some(ver) = mod_version.map(str::trim).filter(|v| !v.is_empty()) {
        payload["modVersion"] = Value::String(ver.chars().take(32).collect());
    }
    let mut headers: Vec<(&str, &str)> = Vec::new();
    if let Some(dt) = dev_token.map(str::trim).filter(|s| !s.is_empty()) {
        headers.push(("X-Viper-Dev-Token", dt));
    }
    let (status, reply) =
        request_with_headers("POST", &url, Some(token), &headers, Some(&payload), 1 << 20)?;
    let v = json_reply(status, &reply)?;
    serde_json::from_value(v).map_err(|_| tr!("native.account.badReply"))
}

/// Deletes a comment authored by the signed-in account.
pub fn delete_comment(
    mod_id: &str,
    comment_id: &str,
    token: &str,
) -> Result<DeleteCommentReply, String> {
    let id = validate_mod_id(mod_id)?;
    let cid = validate_comment_id(comment_id)?;
    let url = format!(
        "{SITE}/api/mods/{}/comments/{}",
        url_component(id),
        url_component(cid)
    );
    let (status, reply) = request_with_headers("DELETE", &url, Some(token), &[], None, 1 << 20)?;
    let v = json_reply(status, &reply)?;
    serde_json::from_value(v).map_err(|_| tr!("native.account.badReply"))
}

// ---------------------------------------------------------------- Rating Reminders

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModReminderRecord {
    #[serde(default)]
    pub installed_at: u64,
    #[serde(default)]
    pub sessions_played: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rated_at: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub my_rating: Option<u8>,
    #[serde(default)]
    pub reminder_dismissed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RatingReminderStore {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub mods: BTreeMap<String, ModReminderRecord>,
}

impl Default for RatingReminderStore {
    fn default() -> Self {
        Self {
            enabled: true,
            mods: BTreeMap::new(),
        }
    }
}

impl RatingReminderStore {
    pub fn path(home: &Path) -> PathBuf {
        home.join(REMINDERS_FILE)
    }

    pub fn load(home: &Path) -> Self {
        std::fs::read(Self::path(home))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, home: &Path) -> Result<(), String> {
        let bytes = serde_json::to_vec_pretty(self)
            .map_err(|e| format!("failed to serialize rating reminders: {e}"))?;
        viper_patch::fetch::write_atomic(&Self::path(home), &bytes)
    }

    /// Registers newly installed store mods with `installed_at = now_secs` without clobbering
    /// existing timestamps, ratings, play-session counts, or dismissal flags.
    pub fn sync_installed(&mut self, installed_mod_ids: &[String], now_secs: u64) -> bool {
        let mut changed = false;
        for id in installed_mod_ids {
            let trimmed = id.trim();
            if trimmed.is_empty() {
                continue;
            }
            let entry = self.mods.entry(trimmed.to_string()).or_insert_with(|| {
                changed = true;
                ModReminderRecord {
                    installed_at: now_secs,
                    sessions_played: 0,
                    rated_at: None,
                    my_rating: None,
                    reminder_dismissed: false,
                }
            });
            if entry.installed_at == 0 {
                entry.installed_at = now_secs;
                changed = true;
            }
        }
        changed
    }

    /// Increments `sessions_played` for every currently installed store mod after a game session.
    pub fn record_play_session(&mut self, installed_mod_ids: &[String], now_secs: u64) -> bool {
        let mut changed = self.sync_installed(installed_mod_ids, now_secs);
        let mut seen = HashSet::new();
        for id in installed_mod_ids {
            let trimmed = id.trim();
            if trimmed.is_empty() || !seen.insert(trimmed.to_string()) {
                continue;
            }
            if let Some(rec) = self.mods.get_mut(trimmed) {
                rec.sessions_played = rec.sessions_played.saturating_add(1);
                changed = true;
            }
        }
        changed
    }

    /// Records the player's star rating (`Some(1..=5)`) or clears it (`None`).
    pub fn mark_rated(&mut self, mod_id: &str, rating: Option<u8>, now_secs: u64) {
        let trimmed = mod_id.trim();
        if trimmed.is_empty() {
            return;
        }
        let rec = self
            .mods
            .entry(trimmed.to_string())
            .or_insert_with(|| ModReminderRecord {
                installed_at: now_secs,
                ..Default::default()
            });
        match rating.filter(|&r| (1..=5).contains(&r)) {
            Some(r) => {
                rec.my_rating = Some(r);
                rec.rated_at = Some(now_secs);
            }
            None => {
                rec.my_rating = None;
                rec.rated_at = None;
            }
        }
    }

    /// Permanently dismisses the rating reminder for `mod_id`.
    pub fn dismiss(&mut self, mod_id: &str, now_secs: u64) {
        let trimmed = mod_id.trim();
        if trimmed.is_empty() {
            return;
        }
        let rec = self
            .mods
            .entry(trimmed.to_string())
            .or_insert_with(|| ModReminderRecord {
                installed_at: now_secs,
                ..Default::default()
            });
        rec.reminder_dismissed = true;
    }

    /// Returns a map of `mod_id -> rating (1..=5)` cached locally for rated mods.
    pub fn cached_ratings(&self) -> BTreeMap<String, u8> {
        self.mods
            .iter()
            .filter_map(|(id, rec)| rec.my_rating.filter(|&r| (1..=5).contains(&r)).map(|r| (id.clone(), r)))
            .collect()
    }

    /// Returns currently installed store mod IDs eligible for a gentle rating reminder, ordered by
    /// most play sessions first, then oldest installed first.
    pub fn eligible_reminders(&self, installed_mod_ids: &[String], now_secs: u64) -> Vec<String> {
        if !self.enabled {
            return Vec::new();
        }
        let installed_set: HashSet<&str> = installed_mod_ids
            .iter()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();
        let mut eligible: Vec<(&String, &ModReminderRecord)> = self
            .mods
            .iter()
            .filter(|(id, rec)| {
                installed_set.contains(id.as_str())
                    && rec.rated_at.is_none()
                    && !rec.reminder_dismissed
                    && (rec.sessions_played >= 1
                        || (rec.installed_at > 0
                            && now_secs.saturating_sub(rec.installed_at) >= REMINDER_MIN_AGE_SECS))
            })
            .collect();
        eligible.sort_by(|(id_a, a), (id_b, b)| {
            b.sessions_played
                .cmp(&a.sessions_played)
                .then_with(|| a.installed_at.cmp(&b.installed_at))
                .then_with(|| id_a.cmp(id_b))
        });
        eligible.into_iter().map(|(id, _)| id.clone()).collect()
    }
}

/// Reads currently installed store mod IDs from `<home>\mods\.viper-marketplace.json` and
/// `<home>\vise\.viper-vise-store.toml` and records one completed play session for them.
pub fn record_game_session_for_home(home: &Path) {
    let mut ids: Vec<String> = Vec::new();
    // 1. VIper store mods tracked in `.viper-marketplace.json`
    let mp_path = viper_patch::mods::dir(home).join(".viper-marketplace.json");
    if let Ok(bytes) = std::fs::read(&mp_path) {
        if let Ok(v) = serde_json::from_slice::<Value>(&bytes) {
            if let Some(obj) = v.get("installed").and_then(Value::as_object) {
                for id in obj.keys() {
                    if !id.trim().is_empty() {
                        ids.push(id.clone());
                    }
                }
            }
        }
    }
    // 2. Signed-index store installs tracked in `viper_patch::store`
    for id in viper_patch::store::State::load(home)
        .unwrap_or_default()
        .installed
        .keys()
    {
        if !id.trim().is_empty() && !ids.iter().any(|x| x == id) {
            ids.push(id.clone());
        }
    }
    // 3. VISE store mods tracked in `.viper-vise-store.toml`
    let vise_state = viper_patch::vise::StoreState::load(home);
    for (id, m) in &vise_state.installed {
        if m.enabled && !id.trim().is_empty() && !ids.iter().any(|x| x == id) {
            ids.push(id.clone());
        }
    }
    if ids.is_empty() {
        return;
    }
    let now = now_unix_secs();
    let mut store = RatingReminderStore::load(home);
    if store.record_play_session(&ids, now) {
        let _ = store.save(home);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn tmp_dir(tag: &str) -> PathBuf {
        static N: AtomicU64 = AtomicU64::new(0);
        let id = N.fetch_add(1, Ordering::Relaxed);
        let d = std::env::temp_dir().join(format!("viper-feedback-{tag}-{}-{id}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn parses_live_feedback_api_payloads() {
        let raw = r#"{
          "modId": "kerosene",
          "ratingAvg": 4.75,
          "ratingCount": 12,
          "myRating": 5,
          "likesCount": 18,
          "myLiked": true,
          "downloads": 120,
          "likeRatePct": 15.0,
          "commentsCount": 2,
          "authenticated": true,
          "currentUser": { "id": "usr_1", "username": "deidarazika" },
          "comments": [
            {
              "id": "cmt_abc1234567",
              "modId": "kerosene",
              "username": "author_dev",
              "body": "Thanks for trying it!",
              "modVersion": "1.2.0",
              "isCreator": true,
              "createdAt": "2026-12-31T20:00:00.000Z",
              "canDelete": false
            }
          ]
        }"#;
        let fb: ModFeedback = serde_json::from_str(raw).unwrap();
        assert_eq!(fb.mod_id, "kerosene");
        assert_eq!(fb.rating_avg, Some(4.75));
        assert_eq!(fb.rating_count, 12);
        assert_eq!(fb.my_rating, Some(5));
        assert_eq!(fb.likes_count, 18);
        assert!(fb.my_liked);
        assert_eq!(fb.like_rate_pct, Some(15.0));
        assert_eq!(fb.comments.len(), 1);
        assert!(fb.comments[0].is_creator);
        assert!(!fb.comments[0].can_delete);

        let r: RatingReply = serde_json::from_str(
            r#"{"ok":true,"modId":"kerosene","ratingAvg":4.8,"ratingCount":13,"myRating":5}"#,
        )
        .unwrap();
        assert!(r.ok && r.my_rating == Some(5) && r.rating_count == 13);

        let l: LikeReply = serde_json::from_str(
            r#"{"ok":true,"modId":"kerosene","liked":true,"likesCount":19,"downloads":120,"likeRatePct":15.8}"#,
        )
        .unwrap();
        assert!(l.ok && l.liked && l.likes_count == 19);

        let c: CommentReply = serde_json::from_str(
            r#"{"ok":true,"comment":{"id":"cmt_xyz9876543","modId":"kerosene","username":"deidarazika","body":"Awesome mod","modVersion":"1.2.0","isCreator":false,"createdAt":"2026-12-31T21:00:00.000Z","canDelete":true},"commentsCount":3}"#,
        )
        .unwrap();
        assert!(c.ok && c.comment.can_delete && c.comments_count == 3);

        let d: DeleteCommentReply = serde_json::from_str(
            r#"{"ok":true,"deleted":"cmt_xyz9876543","modId":"kerosene","commentsCount":2}"#,
        )
        .unwrap();
        assert!(d.ok && d.deleted == "cmt_xyz9876543" && d.comments_count == 2);
    }

    #[test]
    fn validates_ids_and_comment_body() {
        assert!(validate_mod_id("kerosene").is_ok());
        assert!(validate_mod_id("../bad").is_err());
        assert!(validate_mod_id("").is_err());
        assert!(validate_comment_id("cmt_abc1234567").is_ok());
        assert!(validate_comment_id("bad_id").is_err());
        assert_eq!(validate_comment_body("  nice mod!\r\nworks great  ").unwrap(), "nice mod!\nworks great");
        assert!(validate_comment_body("a").is_err());
        assert!(validate_comment_body("ok\x07bell").is_err());
    }

    #[test]
    fn reminder_lifecycle_age_sessions_rating_dismiss_and_toggle() {
        let dir = tmp_dir("reminders");
        let t0 = 1_700_000_000u64;
        let installed = vec!["mod-a".to_string(), "mod-b".to_string(), "mod-c".to_string()];

        let mut store = RatingReminderStore::load(&dir);
        assert!(store.enabled);
        assert!(store.sync_installed(&installed, t0));
        // Freshly installed with 0 play sessions: NOT eligible yet!
        assert!(store.eligible_reminders(&installed, t0 + 300).is_empty());

        // After 1 hour (3600s): eligible even without a tracked session.
        let after_hour = store.eligible_reminders(&installed, t0 + REMINDER_MIN_AGE_SECS);
        assert_eq!(after_hour, vec!["mod-a", "mod-b", "mod-c"]);

        // Recording a play session for mod-b makes it eligible immediately AND prioritizes it first!
        assert!(store.record_play_session(&["mod-b".to_string()], t0 + 10));
        assert_eq!(store.eligible_reminders(&installed, t0 + 10), vec!["mod-b"]);
        assert_eq!(
            store.eligible_reminders(&installed, t0 + REMINDER_MIN_AGE_SECS),
            vec!["mod-b", "mod-a", "mod-c"]
        );

        // Rating mod-b removes it from reminders and caches its rating.
        store.mark_rated("mod-b", Some(5), t0 + 20);
        assert_eq!(store.cached_ratings().get("mod-b"), Some(&5));
        assert_eq!(
            store.eligible_reminders(&installed, t0 + REMINDER_MIN_AGE_SECS),
            vec!["mod-a", "mod-c"]
        );

        // Dismissing mod-a removes it permanently.
        store.dismiss("mod-a", t0 + 30);
        assert_eq!(
            store.eligible_reminders(&installed, t0 + REMINDER_MIN_AGE_SECS),
            vec!["mod-c"]
        );

        // Uninstalling mod-c removes it from eligible list even though record remains.
        let remaining = vec!["mod-a".to_string(), "mod-b".to_string()];
        assert!(store.eligible_reminders(&remaining, t0 + REMINDER_MIN_AGE_SECS).is_empty());

        // Persists cleanly to disk and reloads identically.
        store.save(&dir).unwrap();
        let reloaded = RatingReminderStore::load(&dir);
        assert_eq!(reloaded, store);

        // Global disable suppresses all reminders.
        let mut disabled = reloaded;
        disabled.enabled = false;
        assert!(disabled.eligible_reminders(&installed, t0 + REMINDER_MIN_AGE_SECS).is_empty());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
