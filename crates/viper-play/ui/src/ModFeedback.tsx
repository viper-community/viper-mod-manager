import { useEffect, useState, type FormEvent } from "react";
import type { AccountState } from "./Account";

export interface ModFeedbackUser {
  id?: string | number;
  username: string;
}

export interface ModFeedbackComment {
  id: string;
  modId: string;
  username: string;
  body: string;
  modVersion?: string;
  isCreator?: boolean;
  createdAt: string;
  canDelete?: boolean;
}

export interface ModFeedbackData {
  modId: string;
  ratingAvg: number | null;
  ratingCount: number;
  myRating: number | null;
  likesCount: number;
  myLiked: boolean;
  downloads: number;
  likeRatePct: number | null;
  commentsCount: number;
  authenticated: boolean;
  currentUser?: ModFeedbackUser | null;
  comments: ModFeedbackComment[];
}

export interface RatingReminderItem {
  modId: string;
  modName: string;
  modVersion?: string;
  thumbnailUrl?: string | null;
  installedAt: number;
  sessionsPlayed: number;
}

/** Formats a compact rating string like `"4.8 (12)"` or returns `null` when unrated. */
export function formatRatingBadge(
  rating: number | null | undefined,
  ratingCount: number | null | undefined
): string | null {
  if (typeof rating !== "number" || !Number.isFinite(rating) || rating <= 0) return null;
  const count = typeof ratingCount === "number" && Number.isFinite(ratingCount) ? Math.max(0, Math.floor(ratingCount)) : 0;
  if (count <= 0) return null;
  const formatted = Number.isInteger(rating) ? rating.toFixed(1) : rating.toFixed(1);
  return `${formatted} (${count})`;
}

/** Formats a like-to-download rate pill like `"15.0% of downloads"` or returns `null`. */
export function formatLikeRate(likeRatePct: number | null | undefined): string | null {
  if (typeof likeRatePct !== "number" || !Number.isFinite(likeRatePct) || likeRatePct <= 0) return null;
  return `${likeRatePct.toFixed(1)}% of downloads`;
}

/** Formats an ISO timestamp into a short relative string (`"just now"`, `"5m ago"`, `"2h ago"`, `"3d ago"`, or date). */
export function formatRelativeTime(iso: string, nowMs: number = Date.now()): string {
  const parsed = Date.parse(iso);
  if (!Number.isFinite(parsed)) return "";
  const diffSec = Math.max(0, Math.floor((nowMs - parsed) / 1000));
  if (diffSec < 60) return "just now";
  const diffMin = Math.floor(diffSec / 60);
  if (diffMin < 60) return `${diffMin}m ago`;
  const diffHr = Math.floor(diffMin / 60);
  if (diffHr < 24) return `${diffHr}h ago`;
  const diffDay = Math.floor(diffHr / 24);
  if (diffDay < 30) return `${diffDay}d ago`;
  try {
    return new Date(parsed).toLocaleDateString();
  } catch {
    return iso.slice(0, 10);
  }
}

/** Picks the highest-priority eligible rating reminder (first item from the Rust-sorted queue). */
export function pickTopRatingReminder(
  reminders: RatingReminderItem[] | undefined | null
): RatingReminderItem | null {
  if (!Array.isArray(reminders) || reminders.length === 0) return null;
  return reminders[0] ?? null;
}

interface InlineAuthProps {
  account?: AccountState;
  prompt?: string;
  onSignIn: (username: string, password: string) => void;
  onSignUp: (username: string, password: string, repeatPassword: string) => void;
  onCancel?: () => void;
}

function InlineAccountAuth({ account, prompt, onSignIn, onSignUp, onCancel }: InlineAuthProps) {
  const [mode, setMode] = useState<"signIn" | "signUp">("signIn");
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [repeat, setRepeat] = useState("");
  const [localErr, setLocalErr] = useState<string | null>(null);
  const busy = Boolean(account?.busy);

  const handleSubmit = (e: FormEvent) => {
    e.preventDefault();
    if (busy) return;
    if (!username.trim() || !password) {
      setLocalErr("Enter your username and password.");
      return;
    }
    if (mode === "signUp" && password !== repeat) {
      setLocalErr("Passwords do not match.");
      return;
    }
    setLocalErr(null);
    if (mode === "signUp") {
      onSignUp(username.trim(), password, repeat);
    } else {
      onSignIn(username.trim(), password);
    }
  };

  const err = localErr || account?.error || null;
  return (
    <form className="feedback-inline-auth" onSubmit={handleSubmit}>
      <div className="feedback-inline-auth-head">
        <strong>{mode === "signUp" ? "Create a viper-mods.com account" : "Sign in to viper-mods.com"}</strong>
        <button
          type="button"
          className="btn-link feedback-auth-switch"
          onClick={() => {
            setMode(mode === "signUp" ? "signIn" : "signUp");
            setLocalErr(null);
          }}
        >
          {mode === "signUp" ? "Have an account? Sign in" : "New here? Sign up"}
        </button>
      </div>
      {prompt && <p className="feedback-inline-auth-hint">{prompt}</p>}
      <div className="feedback-inline-auth-fields">
        <input
          type="text"
          className="modal-input"
          placeholder="Username"
          autoComplete="username"
          value={username}
          onChange={(e) => setUsername(e.target.value)}
          disabled={busy}
        />
        <input
          type="password"
          className="modal-input"
          placeholder="Password"
          autoComplete={mode === "signUp" ? "new-password" : "current-password"}
          value={password}
          onChange={(e) => setPassword(e.target.value)}
          disabled={busy}
        />
        {mode === "signUp" && (
          <input
            type="password"
            className="modal-input"
            placeholder="Repeat password"
            autoComplete="new-password"
            value={repeat}
            onChange={(e) => setRepeat(e.target.value)}
            disabled={busy}
          />
        )}
      </div>
      {err && (
        <p className="field-error" role="alert">
          {err}
        </p>
      )}
      <div className="feedback-inline-auth-actions">
        {onCancel && (
          <button type="button" className="btn-ghost btn-xs" onClick={onCancel} disabled={busy}>
            Cancel
          </button>
        )}
        <button type="submit" className="btn-play btn-xs" disabled={busy}>
          {busy ? "Working…" : mode === "signUp" ? "Create account" : "Sign in"}
        </button>
      </div>
    </form>
  );
}

export interface ModFeedbackSectionProps {
  modId: string;
  modVersion: string;
  initialRating?: number | null;
  initialRatingCount?: number | null;
  initialLikesCount?: number | null;
  initialCommentsCount?: number | null;
  feedback?: ModFeedbackData | null;
  loading?: boolean;
  busy?: boolean;
  error?: string | null;
  account?: AccountState;
  onRate: (modId: string, rating: number) => void;
  onLike: (modId: string) => void;
  onComment: (modId: string, body: string, modVersion: string) => void;
  onDeleteComment: (modId: string, commentId: string) => void;
  onSignIn: (username: string, password: string) => void;
  onSignUp: (username: string, password: string, repeatPassword: string) => void;
}

export function ModFeedbackSection({
  modId,
  modVersion,
  initialRating,
  initialRatingCount,
  initialLikesCount,
  initialCommentsCount,
  feedback,
  loading,
  busy,
  error,
  account,
  onRate,
  onLike,
  onComment,
  onDeleteComment,
  onSignIn,
  onSignUp,
}: ModFeedbackSectionProps) {
  const [hoverStar, setHoverStar] = useState<number>(0);
  const [commentBody, setCommentBody] = useState("");
  const [showAuth, setShowAuth] = useState(false);
  const [authReason, setAuthReason] = useState<string | null>(null);
  const [localError, setLocalError] = useState<string | null>(null);

  const activeFeedback = feedback && feedback.modId === modId ? feedback : null;
  const signedIn = Boolean(account?.signedIn || activeFeedback?.authenticated);
  const ratingAvg = activeFeedback ? activeFeedback.ratingAvg : (initialRating ?? null);
  const ratingCount = activeFeedback ? activeFeedback.ratingCount : (initialRatingCount ?? 0);
  const myRating = activeFeedback?.myRating ?? null;
  const likesCount = activeFeedback ? activeFeedback.likesCount : (initialLikesCount ?? 0);
  const myLiked = Boolean(activeFeedback?.myLiked);
  const likeRateLabel = formatLikeRate(activeFeedback?.likeRatePct);
  const commentsCount = activeFeedback ? activeFeedback.commentsCount : (initialCommentsCount ?? 0);
  const comments = activeFeedback?.comments ?? [];

  useEffect(() => {
    setHoverStar(0);
    setCommentBody("");
    setShowAuth(false);
    setAuthReason(null);
    setLocalError(null);
  }, [modId]);

  useEffect(() => {
    if (signedIn && showAuth) {
      setShowAuth(false);
      setAuthReason(null);
    }
  }, [signedIn, showAuth]);

  const promptSignIn = (reason: string) => {
    setAuthReason(reason);
    setShowAuth(true);
  };

  const handleStarClick = (star: number) => {
    if (busy) return;
    if (!signedIn) {
      promptSignIn("Sign in to rate this mod on viper-mods.com.");
      return;
    }
    setLocalError(null);
    // Clicking the currently selected star clears the rating.
    onRate(modId, myRating === star ? 0 : star);
  };

  const handleLikeClick = () => {
    if (busy) return;
    if (!signedIn) {
      promptSignIn("Sign in to like this mod.");
      return;
    }
    setLocalError(null);
    onLike(modId);
  };

  const handleCommentSubmit = (e: FormEvent) => {
    e.preventDefault();
    if (busy) return;
    if (!signedIn) {
      promptSignIn("Sign in to post a comment.");
      return;
    }
    const trimmed = commentBody.trim();
    if (trimmed.length < 2) {
      setLocalError("Comment must be at least 2 characters.");
      return;
    }
    if (trimmed.length > 1500) {
      setLocalError("Comment must be 1500 characters or fewer.");
      return;
    }
    setLocalError(null);
    onComment(modId, trimmed, modVersion);
    setCommentBody("");
  };

  const displayStars = hoverStar || myRating || 0;
  const ratingText = formatRatingBadge(ratingAvg, ratingCount);

  return (
    <section className="mod-feedback-section" aria-label="Community Ratings & Feedback">
      <div className="mod-feedback-bar">
        <div className="mod-feedback-stars-wrap">
          <div
            className="mod-star-picker"
            role="radiogroup"
            aria-label="Rate this mod from 1 to 5 stars"
            onMouseLeave={() => setHoverStar(0)}
          >
            {[1, 2, 3, 4, 5].map((star) => {
              const filled = star <= displayStars;
              return (
                <button
                  key={star}
                  type="button"
                  role="radio"
                  aria-checked={myRating === star}
                  aria-label={`Rate ${star} out of 5 stars`}
                  className={`mod-star-btn ${filled ? "filled" : ""} ${myRating === star ? "selected" : ""}`}
                  disabled={Boolean(busy)}
                  onMouseEnter={() => setHoverStar(star)}
                  onClick={() => handleStarClick(star)}
                  title={myRating === star ? `Your rating: ${star}/5 (click to clear)` : `Rate ${star}/5`}
                >
                  ★
                </button>
              );
            })}
          </div>
          <span className="mod-feedback-rating-summary">
            {ratingText ? `★ ${ratingText}` : "No ratings yet"}
          </span>
          {myRating && signedIn && (
            <button
              type="button"
              className="btn-link mod-feedback-clear-rating"
              disabled={Boolean(busy)}
              onClick={() => onRate(modId, 0)}
            >
              Clear
            </button>
          )}
        </div>

        <div className="mod-feedback-actions">
          <button
            type="button"
            className={`mod-like-btn ${myLiked ? "liked" : ""}`}
            aria-pressed={myLiked}
            disabled={Boolean(busy)}
            onClick={handleLikeClick}
            title={myLiked ? "Unlike mod" : "Like mod"}
          >
            <span className="mod-like-heart" aria-hidden="true">
              {myLiked ? "♥" : "♡"}
            </span>
            <span>{likesCount}</span>
          </button>
          {likeRateLabel && <span className="mod-like-rate-pill">{likeRateLabel}</span>}
          <span className="mod-comments-count-pill">
            {commentsCount} {commentsCount === 1 ? "comment" : "comments"}
          </span>
        </div>
      </div>

      {!signedIn && !showAuth && (
        <div className="mod-feedback-signin-row">
          <span>Sign in to rate, like, or comment directly from VIper.</span>
          <button
            type="button"
            className="btn-secondary btn-xs"
            onClick={() => promptSignIn("Use your viper-mods.com username (no email needed).")}
          >
            Sign in / Sign up
          </button>
        </div>
      )}

      {!signedIn && showAuth && (
        <InlineAccountAuth
          account={account}
          prompt={authReason ?? undefined}
          onSignIn={onSignIn}
          onSignUp={onSignUp}
          onCancel={() => setShowAuth(false)}
        />
      )}

      {(localError || error) && (
        <p className="field-error mod-feedback-error" role="alert">
          {localError || error}
        </p>
      )}

      {signedIn && (
        <form className="mod-comment-composer" onSubmit={handleCommentSubmit}>
          <textarea
            className="mod-comment-input"
            rows={2}
            maxLength={1500}
            placeholder="Share feedback, tips, or compatibility notes…"
            value={commentBody}
            onChange={(e) => setCommentBody(e.target.value)}
            disabled={Boolean(busy)}
          />
          <div className="mod-comment-composer-foot">
            <span className="mod-comment-char-count">{commentBody.trim().length}/1500</span>
            <button
              type="submit"
              className="btn-play btn-xs"
              disabled={Boolean(busy) || commentBody.trim().length < 2}
            >
              {busy ? "Posting…" : "Post Comment"}
            </button>
          </div>
        </form>
      )}

      <div className="mod-comments-list">
        {loading && !activeFeedback ? (
          <p className="mod-comments-empty">Loading community feedback…</p>
        ) : comments.length === 0 ? (
          <p className="mod-comments-empty">No comments yet. Be the first to share feedback!</p>
        ) : (
          comments.map((c) => (
            <div key={c.id} className="mod-comment-item">
              <div className="mod-comment-head">
                <div className="mod-comment-author-wrap">
                  <strong className="mod-comment-author">@{c.username}</strong>
                  {c.isCreator && <span className="mod-comment-creator-badge">Creator</span>}
                  {c.modVersion && <span className="mod-comment-ver-pill">v{c.modVersion}</span>}
                </div>
                <div className="mod-comment-meta">
                  <span className="mod-comment-time">{formatRelativeTime(c.createdAt)}</span>
                  {c.canDelete && (
                    <button
                      type="button"
                      className="btn-link mod-comment-delete"
                      disabled={Boolean(busy)}
                      onClick={() => onDeleteComment(modId, c.id)}
                    >
                      Delete
                    </button>
                  )}
                </div>
              </div>
              <p className="mod-comment-body">{c.body}</p>
            </div>
          ))
        )}
      </div>
    </section>
  );
}

export interface RatingReminderBannerProps {
  reminders: RatingReminderItem[];
  busy?: boolean;
  onRate: (modId: string, rating: number) => void;
  onInspect: (modId: string) => void;
  onDismiss: (modId: string) => void;
  onDisableAll: () => void;
}

export function RatingReminderBanner({
  reminders,
  busy,
  onRate,
  onInspect,
  onDismiss,
  onDisableAll,
}: RatingReminderBannerProps) {
  const [hoverStar, setHoverStar] = useState(0);
  const top = pickTopRatingReminder(reminders);
  if (!top) return null;

  return (
    <div className="rating-reminder-banner" role="region" aria-label="Rate installed mod reminder">
      <div className="rating-reminder-main">
        <div className="rating-reminder-copy">
          <div className="rating-reminder-title-row">
            <span className="rating-reminder-star-icon" aria-hidden="true">★</span>
            <span className="rating-reminder-text">
              Enjoying <strong>{top.modName}</strong>? Drop a quick rating!
            </span>
            {reminders.length > 1 && (
              <span className="rating-reminder-count-pill">1 of {reminders.length}</span>
            )}
          </div>
          <span className="rating-reminder-sub">
            Your rating helps other players discover great mods on viper-mods.com.
          </span>
        </div>

        <div className="rating-reminder-controls">
          <div
            className="mod-star-picker reminder-star-picker"
            role="radiogroup"
            aria-label={`Rate ${top.modName} from 1 to 5 stars`}
            onMouseLeave={() => setHoverStar(0)}
          >
            {[1, 2, 3, 4, 5].map((star) => (
              <button
                key={star}
                type="button"
                className={`mod-star-btn ${star <= hoverStar ? "filled" : ""}`}
                disabled={Boolean(busy)}
                aria-label={`Rate ${top.modName} ${star} out of 5 stars`}
                onMouseEnter={() => setHoverStar(star)}
                onClick={() => onRate(top.modId, star)}
              >
                ★
              </button>
            ))}
          </div>
          <button
            type="button"
            className="btn-ghost btn-xs"
            onClick={() => onInspect(top.modId)}
          >
            Comment
          </button>
          <button
            type="button"
            className="btn-ghost btn-xs"
            onClick={() => onDismiss(top.modId)}
          >
            Dismiss
          </button>
        </div>
      </div>

      <div className="rating-reminder-foot">
        <button
          type="button"
          className="btn-link rating-reminder-disable"
          onClick={onDisableAll}
        >
          Turn off rating reminders
        </button>
      </div>
    </div>
  );
}
