use std::path::PathBuf;
use std::collections::BTreeMap;
use chrono::{NaiveDateTime, Local, Datelike};
use serde::{Serialize, Deserialize};
use crate::helpers::{load_json, save_json};

const READING_STATS_PATH: &str = "reading-stats.json";
const MAX_SESSIONS: usize = 500;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ReadingSession {
    #[serde(with = "crate::helpers::datetime_format")]
    pub start: NaiveDateTime,
    #[serde(with = "crate::helpers::datetime_format")]
    pub end: NaiveDateTime,
    pub book_title: String,
    pub book_path: PathBuf,
    pub start_page: usize,
    pub end_page: usize,
    pub pages_count: usize,
    pub page_turns: usize,
    pub words_per_page: f32,
}

impl ReadingSession {
    pub fn duration_secs(&self) -> i64 {
        (self.end - self.start).num_seconds().max(0)
    }
}

#[derive(Debug, Clone)]
pub struct BookSummary {
    pub title: String,
    pub path: PathBuf,
    pub total_seconds: i64,
    pub total_page_turns: usize,
    pub total_words: f32,
    pub session_count: usize,
    pub last_page: usize,
    pub pages_count: usize,
    pub finished: bool,
    pub last_read: NaiveDateTime,
}

impl BookSummary {
    pub fn words_per_minute(&self) -> f32 {
        let minutes = self.total_seconds as f32 / 60.0;
        if minutes > 0.0 { self.total_words / minutes } else { 0.0 }
    }

    pub fn progress_fraction(&self) -> f32 {
        if self.pages_count > 0 {
            (self.last_page as f32 / self.pages_count as f32).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    pub fn format_time(&self) -> String {
        let hours = self.total_seconds / 3600;
        let minutes = (self.total_seconds % 3600) / 60;
        if hours > 0 {
            format!("{}h {}m", hours, minutes)
        } else {
            format!("{}m", minutes.max(1))
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct ReadingStats {
    pub sessions: Vec<ReadingSession>,
    #[serde(skip)]
    dirty: bool,
}

impl Default for ReadingStats {
    fn default() -> Self {
        ReadingStats { sessions: Vec::new(), dirty: false }
    }
}

impl ReadingStats {
    pub fn load() -> ReadingStats {
        load_json::<ReadingStats, _>(READING_STATS_PATH).unwrap_or_default()
    }

    pub fn save(&self) {
        save_json(self, READING_STATS_PATH)
            .map_err(|e| eprintln!("Can't save reading stats: {:#}", e))
            .ok();
    }

    pub fn record_session(&mut self, session: ReadingSession) {
        // Skip very short sessions (< 10 seconds) which are likely accidental opens.
        if session.duration_secs() < 10 {
            return;
        }
        self.sessions.push(session);
        self.prune();
        self.dirty = true;
    }

    pub fn flush(&mut self) {
        if self.dirty {
            self.save();
            self.dirty = false;
        }
    }

    fn prune(&mut self) {
        if self.sessions.len() > MAX_SESSIONS {
            let excess = self.sessions.len() - MAX_SESSIONS;
            self.sessions.drain(..excess);
        }
    }

    pub fn book_summaries(&self) -> Vec<BookSummary> {
        let mut map: BTreeMap<PathBuf, BookSummary> = BTreeMap::new();
        for s in &self.sessions {
            let entry = map.entry(s.book_path.clone()).or_insert_with(|| BookSummary {
                title: s.book_title.clone(),
                path: s.book_path.clone(),
                total_seconds: 0,
                total_page_turns: 0,
                total_words: 0.0,
                session_count: 0,
                last_page: s.end_page,
                pages_count: s.pages_count,
                finished: false,
                last_read: s.end,
            });
            entry.total_seconds += s.duration_secs();
            entry.total_page_turns += s.page_turns;
            entry.total_words += s.page_turns as f32 * s.words_per_page;
            entry.session_count += 1;
            if s.end > entry.last_read {
                entry.last_read = s.end;
                entry.last_page = s.end_page;
                entry.pages_count = s.pages_count;
                // Update title in case it changed.
                if !s.book_title.is_empty() {
                    entry.title = s.book_title.clone();
                }
            }
            if s.end_page + 1 >= s.pages_count && s.pages_count > 0 {
                entry.finished = true;
            }
        }
        let mut summaries: Vec<BookSummary> = map.into_values().collect();
        summaries.sort_by(|a, b| b.last_read.cmp(&a.last_read));
        summaries
    }

    /// Returns daily reading hours grouped by date string ("YYYY-MM-DD").
    /// Sorted chronologically.
    pub fn daily_reading_times(&self) -> Vec<(String, f32)> {
        let mut map: BTreeMap<String, f32> = BTreeMap::new();
        for s in &self.sessions {
            let date = s.start.date().format("%Y-%m-%d").to_string();
            let hours = s.duration_secs() as f32 / 3600.0;
            *map.entry(date).or_insert(0.0) += hours;
        }
        map.into_iter().collect()
    }

    /// Returns daily reading hours for a specific week (0 = current week, 1 = last week, etc.)
    /// Returns 7 entries (Mon-Sun) with hours per day, plus the week label.
    pub fn week_reading_times(&self, week_offset: usize) -> (Vec<f32>, String) {
        let today = Local::now().naive_local().date();
        // Find the Monday of the target week.
        let days_since_monday = today.weekday().num_days_from_monday();
        let this_monday = today - chrono::Duration::days(days_since_monday as i64);
        let target_monday = this_monday - chrono::Duration::weeks(week_offset as i64);

        let mut daily = vec![0.0f32; 7];
        for s in &self.sessions {
            let session_date = s.start.date();
            let offset = (session_date - target_monday).num_days();
            if offset >= 0 && offset < 7 {
                let hours = s.duration_secs() as f32 / 3600.0;
                daily[offset as usize] += hours;
            }
        }

        let target_sunday = target_monday + chrono::Duration::days(6);
        let label = if target_monday.month() == target_sunday.month() {
            format!("{} {}\u{2013}{}",
                    target_monday.format("%b"),
                    target_monday.day(),
                    target_sunday.day())
        } else {
            format!("{} {}\u{2013}{} {}",
                    target_monday.format("%b"),
                    target_monday.day(),
                    target_sunday.format("%b"),
                    target_sunday.day())
        };

        (daily, label)
    }

    /// Total reading seconds for a given week.
    pub fn week_total_seconds(&self, week_offset: usize) -> i64 {
        let today = Local::now().naive_local().date();
        let days_since_monday = today.weekday().num_days_from_monday();
        let this_monday = today - chrono::Duration::days(days_since_monday as i64);
        let target_monday = this_monday - chrono::Duration::weeks(week_offset as i64);
        let target_sunday = target_monday + chrono::Duration::days(6);

        self.sessions.iter()
            .filter(|s| {
                let d = s.start.date();
                d >= target_monday && d <= target_sunday
            })
            .map(|s| s.duration_secs())
            .sum()
    }

    /// Average WPM across all sessions.
    pub fn overall_wpm(&self) -> f32 {
        let total_words: f32 = self.sessions.iter()
            .map(|s| s.page_turns as f32 * s.words_per_page)
            .sum();
        let total_minutes: f32 = self.sessions.iter()
            .map(|s| s.duration_secs() as f32 / 60.0)
            .sum();
        if total_minutes > 0.0 { total_words / total_minutes } else { 0.0 }
    }
}
