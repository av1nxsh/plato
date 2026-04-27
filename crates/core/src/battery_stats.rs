use chrono::{NaiveDateTime, Local};
use serde::{Serialize, Deserialize};
use crate::helpers::{load_json, save_json};

const BATTERY_STATS_PATH: &str = "battery-stats.json";
const MAX_DAYS: usize = 30;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BatteryEventKind {
    Sample,
    Suspend,
    Resume,
    PowerOn,
    PowerOff,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct BatteryEvent {
    #[serde(with = "crate::helpers::datetime_format")]
    pub timestamp: NaiveDateTime,
    pub capacity: f32,
    pub kind: BatteryEventKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct DayRecord {
    pub date: String,
    pub events: Vec<BatteryEvent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct BatteryStats {
    pub days: Vec<DayRecord>,
    #[serde(skip)]
    dirty: bool,
}

impl Default for BatteryStats {
    fn default() -> Self {
        BatteryStats { days: Vec::new(), dirty: false }
    }
}

impl BatteryStats {
    pub fn load() -> BatteryStats {
        load_json::<BatteryStats, _>(BATTERY_STATS_PATH).unwrap_or_default()
    }

    pub fn save(&self) {
        save_json(self, BATTERY_STATS_PATH)
            .map_err(|e| eprintln!("Can't save battery stats: {:#}", e))
            .ok();
    }

    pub fn flush(&mut self) {
        if self.dirty {
            self.save();
            self.dirty = false;
        }
    }

    pub fn record(&mut self, capacity: f32, kind: BatteryEventKind) {
        let now = Local::now().naive_local();
        let today = now.date().format("%Y-%m-%d").to_string();

        let event = BatteryEvent {
            timestamp: now,
            capacity,
            kind,
        };

        if let Some(day) = self.days.last_mut().filter(|d| d.date == today) {
            day.events.push(event);
        } else {
            self.days.push(DayRecord {
                date: today,
                events: vec![event],
            });
        }

        self.prune();
        self.dirty = true;
    }

    pub fn today(&self) -> Option<&DayRecord> {
        let today = Local::now().naive_local().date().format("%Y-%m-%d").to_string();
        self.days.last().filter(|d| d.date == today)
    }

    pub fn day_count(&self) -> usize {
        self.days.len()
    }

    pub fn day_at(&self, index: usize) -> Option<&DayRecord> {
        self.days.get(index)
    }

    fn prune(&mut self) {
        if self.days.len() > MAX_DAYS {
            let excess = self.days.len() - MAX_DAYS;
            self.days.drain(..excess);
        }
    }
}
