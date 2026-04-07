use crate::device::CURRENT_DEVICE;
use crate::geom::{Rectangle, CornerSpec, CycleDir};
use crate::view::icon::Icon;
use crate::view::{View, Event, Hub, Bus, RenderQueue, RenderData};
use crate::view::{Id, ID_FEEDER, SMALL_BAR_HEIGHT, ViewId};
use crate::framebuffer::{Framebuffer, UpdateMode};
use crate::font::{Fonts, font_from_style, NORMAL_STYLE, MD_SIZE};
use crate::unit::scale_by_dpi;
use crate::color::{BLACK, WHITE, GRAY04, GRAY07, GRAY12, GRAY13};
use crate::context::Context;
use crate::reading_stats::BookSummary;

pub struct ReadingStatsView {
    id: Id,
    rect: Rectangle,
    children: Vec<Box<dyn View>>,
    summaries: Vec<BookSummary>,
    week_data: Vec<f32>,
    week_label: String,
    week_total_label: String,
    overall_wpm: f32,
    week_offset: usize,
    book_page: usize,
    book_pages_count: usize,
    books_per_page: usize,
}

impl ReadingStatsView {
    pub fn new(rect: Rectangle, rq: &mut RenderQueue, context: &mut Context) -> ReadingStatsView {
        let id = ID_FEEDER.next();
        let mut children = Vec::new();
        let dpi = CURRENT_DEVICE.dpi;
        let icon_height = scale_by_dpi(2.0 * SMALL_BAR_HEIGHT / 3.0, dpi) as i32;
        let dy = icon_height / 4;

        // Back button (centered at top).
        let dx = (rect.width() as i32 - icon_height) / 2;
        let icon_rect = rect![rect.min.x + dx, rect.min.y + dy,
                              rect.min.x + dx + icon_height, rect.min.y + dy + icon_height];
        let icon = Icon::new("back", icon_rect, Event::Back)
                       .corners(Some(CornerSpec::Uniform(icon_height / 2)));
        children.push(Box::new(icon) as Box<dyn View>);

        // Week nav arrows (left/right in chart area).
        let chart_nav_y = rect.min.y + (rect.height() as f32 * 0.33) as i32;
        let arrow_size = icon_height * 3 / 4;

        let arrow_rect = rect![rect.min.x + dy, chart_nav_y,
                               rect.min.x + dy + arrow_size, chart_nav_y + arrow_size];
        let left_week = Icon::new("arrow-left", arrow_rect, Event::Select(crate::view::EntryId::GoTo(usize::MAX)))
                            .corners(Some(CornerSpec::Uniform(arrow_size / 2)));
        children.push(Box::new(left_week) as Box<dyn View>);

        let arrow_rect = rect![rect.max.x - dy - arrow_size, chart_nav_y,
                               rect.max.x - dy, chart_nav_y + arrow_size];
        let right_week = Icon::new("arrow-right", arrow_rect, Event::Select(crate::view::EntryId::GoTo(usize::MAX - 1)))
                             .corners(Some(CornerSpec::Uniform(arrow_size / 2)));
        children.push(Box::new(right_week) as Box<dyn View>);

        // Book list page arrows (bottom).
        let bottom_y = rect.max.y - dy - arrow_size;
        let list_nav_x = rect.width() as i32 / 4;

        let arrow_rect = rect![rect.min.x + list_nav_x - arrow_size, bottom_y,
                               rect.min.x + list_nav_x, bottom_y + arrow_size];
        let left_page = Icon::new("arrow-left", arrow_rect, Event::Page(CycleDir::Previous))
                            .corners(Some(CornerSpec::Uniform(arrow_size / 2)));
        children.push(Box::new(left_page) as Box<dyn View>);

        let arrow_rect = rect![rect.max.x - list_nav_x, bottom_y,
                               rect.max.x - list_nav_x + arrow_size, bottom_y + arrow_size];
        let right_page = Icon::new("arrow-right", arrow_rect, Event::Page(CycleDir::Next))
                             .corners(Some(CornerSpec::Uniform(arrow_size / 2)));
        children.push(Box::new(right_page) as Box<dyn View>);

        let week_offset = 0;
        let (week_data, week_label) = context.reading_stats.week_reading_times(week_offset);
        let week_total_secs = context.reading_stats.week_total_seconds(week_offset);
        let week_total_label = format_duration(week_total_secs);
        let overall_wpm = context.reading_stats.overall_wpm();
        let summaries = context.reading_stats.book_summaries();

        // Compute books per page from available height.
        let font = font_from_style(&mut context.fonts, &NORMAL_STYLE, dpi);
        let line_height = font.x_heights.1 as i32 - font.x_heights.0 as i32;
        let small_font = font_from_style(&mut context.fonts, &MD_SIZE, dpi);
        let small_line_height = small_font.x_heights.1 as i32 - small_font.x_heights.0 as i32;
        // Each book card: title line + progress bar + stats line + separator padding.
        let progress_bar_h = scale_by_dpi(8.0, dpi) as i32;
        let card_padding = scale_by_dpi(8.0, dpi) as i32;
        let card_height = line_height + card_padding + progress_bar_h + card_padding + small_line_height + card_padding * 2;

        // Book list area starts at ~42% of height, ends at ~96%.
        let h = rect.height() as i32;
        let list_top = (h as f32 * 0.42) as i32;
        let list_bottom = (h as f32 * 0.96) as i32;
        let list_height = list_bottom - list_top;
        let books_per_page = (list_height / card_height).max(1) as usize;
        let book_pages_count = if summaries.is_empty() { 1 } else {
            (summaries.len() + books_per_page - 1) / books_per_page
        };

        rq.add(RenderData::new(id, rect, UpdateMode::Full));

        ReadingStatsView {
            id,
            rect,
            children,
            summaries,
            week_data,
            week_label,
            week_total_label,
            overall_wpm,
            week_offset,
            book_page: 0,
            book_pages_count,
            books_per_page,
        }
    }

    fn reload_week(&mut self, context: &mut Context) {
        let (week_data, week_label) = context.reading_stats.week_reading_times(self.week_offset);
        let week_total_secs = context.reading_stats.week_total_seconds(self.week_offset);
        self.week_data = week_data;
        self.week_label = week_label;
        self.week_total_label = format_duration(week_total_secs);
    }
}

fn format_duration(secs: i64) -> String {
    let hours = secs / 3600;
    let minutes = (secs % 3600) / 60;
    if hours > 0 {
        format!("{}h {}m", hours, minutes)
    } else {
        format!("{}m", minutes.max(1))
    }
}

const DAY_LABELS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

impl View for ReadingStatsView {
    fn handle_event(&mut self, evt: &Event, _hub: &Hub, _bus: &mut Bus, rq: &mut RenderQueue, context: &mut Context) -> bool {
        match *evt {
            // Week navigation (using GoTo with sentinel values).
            Event::Select(crate::view::EntryId::GoTo(v)) if v == usize::MAX => {
                // Previous week.
                self.week_offset += 1;
                self.reload_week(context);
                rq.add(RenderData::new(self.id, self.rect, UpdateMode::Gui));
                true
            },
            Event::Select(crate::view::EntryId::GoTo(v)) if v == usize::MAX - 1 => {
                // Next week.
                if self.week_offset > 0 {
                    self.week_offset -= 1;
                    self.reload_week(context);
                    rq.add(RenderData::new(self.id, self.rect, UpdateMode::Gui));
                }
                true
            },
            // Book list pagination.
            Event::Page(dir) => {
                match dir {
                    CycleDir::Previous => {
                        if self.book_page > 0 {
                            self.book_page -= 1;
                        }
                    },
                    CycleDir::Next => {
                        if self.book_page + 1 < self.book_pages_count {
                            self.book_page += 1;
                        }
                    },
                }
                rq.add(RenderData::new(self.id, self.rect, UpdateMode::Gui));
                true
            },
            _ => false,
        }
    }

    fn render(&self, fb: &mut dyn Framebuffer, _rect: Rectangle, fonts: &mut Fonts) {
        let dpi = CURRENT_DEVICE.dpi;
        let h = self.rect.height() as f32;
        let w = self.rect.width() as f32;
        let pad_x = (w * 0.04) as i32;

        // Clear background.
        fb.draw_rectangle(&self.rect, WHITE);

        // === Title ===
        let font = font_from_style(fonts, &NORMAL_STYLE, dpi);
        let title = "Reading Stats";
        let plan = font.plan(title, None, None);
        let title_dx = (self.rect.width() as i32 - plan.width) / 2;
        let title_dy = (h * 0.025) as i32;
        font.render(fb, BLACK, &plan, self.rect.min + pt!(title_dx, title_dy));

        // === Bar Chart Area (4% to 32% of height) ===
        let chart_top = self.rect.min.y + (h * 0.055) as i32;
        let chart_bottom = self.rect.min.y + (h * 0.30) as i32;
        let chart_left = self.rect.min.x + pad_x + (w * 0.06) as i32; // space for Y labels
        let chart_right = self.rect.max.x - pad_x;
        let chart_height = chart_bottom - chart_top;
        let chart_width = chart_right - chart_left;

        // Auto-scale Y axis.
        let max_hours = self.week_data.iter().cloned().fold(0.0f32, f32::max);
        let y_max = if max_hours <= 0.5 { 0.5 }
                    else if max_hours <= 1.0 { 1.0 }
                    else if max_hours <= 2.0 { 2.0 }
                    else if max_hours <= 3.0 { 3.0 }
                    else if max_hours <= 5.0 { 5.0 }
                    else { (max_hours.ceil() as f32).max(1.0) };

        // Draw Y-axis grid and labels.
        let font = font_from_style(fonts, &MD_SIZE, dpi);
        let grid_steps = if y_max <= 1.0 { 2 } else if y_max <= 3.0 { 3 } else { 4 };
        for i in 0..=grid_steps {
            let frac = i as f32 / grid_steps as f32;
            let y = chart_bottom - (frac * chart_height as f32) as i32;
            let val = y_max * frac;

            // Grid line.
            let line_rect = rect![chart_left, y, chart_right, y + 1];
            fb.draw_rectangle(&line_rect, if i == 0 { BLACK } else { GRAY12 });

            // Label.
            let label = if val == 0.0 {
                "0".to_string()
            } else if val < 1.0 {
                format!("{}m", (val * 60.0) as i32)
            } else if val == val.floor() {
                format!("{}h", val as i32)
            } else {
                format!("{:.1}h", val)
            };
            let plan = font.plan(&label, None, None);
            let lx = chart_left - plan.width - scale_by_dpi(4.0, dpi) as i32;
            let ly = y - font.x_heights.0 as i32 / 2;
            font.render(fb, BLACK, &plan, pt!(lx, ly));
        }

        // Y-axis and X-axis lines.
        fb.draw_rectangle(&rect![chart_left, chart_top, chart_left + 1, chart_bottom + 1], BLACK);
        fb.draw_rectangle(&rect![chart_left, chart_bottom, chart_right, chart_bottom + 1], BLACK);

        // Draw bars.
        let gap = (chart_width as f32 / 28.0) as i32; // small gap between bars
        let bar_width = (chart_width - 8 * gap) / 7;
        for (i, &hours) in self.week_data.iter().enumerate() {
            let x = chart_left + gap + i as i32 * (bar_width + gap);
            if hours > 0.0 {
                let bar_height = ((hours / y_max) * chart_height as f32) as i32;
                let bar_top = chart_bottom - bar_height;
                fb.draw_rectangle(&rect![x, bar_top, x + bar_width, chart_bottom], BLACK);
            }
        }

        // Day labels below chart.
        let font = font_from_style(fonts, &MD_SIZE, dpi);
        for (i, label) in DAY_LABELS.iter().enumerate() {
            let x = chart_left + gap + i as i32 * (bar_width + gap) + bar_width / 2;
            let plan = font.plan(label, None, None);
            let lx = x - plan.width / 2;
            let ly = chart_bottom + scale_by_dpi(3.0, dpi) as i32;
            font.render(fb, BLACK, &plan, pt!(lx, ly));
        }

        // === Week Navigation Label (32% to 36%) ===
        let nav_y = self.rect.min.y + (h * 0.335) as i32;
        let font = font_from_style(fonts, &MD_SIZE, dpi);
        let plan = font.plan(&self.week_label, None, None);
        let lx = self.rect.min.x + (self.rect.width() as i32 - plan.width) / 2;
        font.render(fb, BLACK, &plan, pt!(lx, nav_y));

        // === Summary Line (37% to 41%) ===
        let summary_y = self.rect.min.y + (h * 0.38) as i32;
        // Divider line above.
        let div_y = summary_y - scale_by_dpi(6.0, dpi) as i32;
        fb.draw_rectangle(&rect![self.rect.min.x + pad_x, div_y,
                                  self.rect.max.x - pad_x, div_y + 1], GRAY12);

        let font = font_from_style(fonts, &NORMAL_STYLE, dpi);
        let summary = if self.overall_wpm > 0.0 {
            format!("{} this week \u{00b7} {} wpm avg", self.week_total_label, self.overall_wpm as i32)
        } else {
            format!("{} this week", self.week_total_label)
        };
        let plan = font.plan(&summary, None, None);
        let sx = self.rect.min.x + (self.rect.width() as i32 - plan.width) / 2;
        font.render(fb, BLACK, &plan, pt!(sx, summary_y));

        // Divider line below.
        let line_height = font.x_heights.1 as i32 - font.x_heights.0 as i32;
        let div_y2 = summary_y + line_height + scale_by_dpi(6.0, dpi) as i32;
        fb.draw_rectangle(&rect![self.rect.min.x + pad_x, div_y2,
                                  self.rect.max.x - pad_x, div_y2 + 1], GRAY12);

        // === Book List (42% to 96%) ===
        let list_top = self.rect.min.y + (h * 0.42) as i32;
        let content_left = self.rect.min.x + pad_x;
        let content_right = self.rect.max.x - pad_x;
        let content_width = content_right - content_left;

        if self.summaries.is_empty() {
            let font = font_from_style(fonts, &NORMAL_STYLE, dpi);
            let msg = "No reading data recorded yet.";
            let plan = font.plan(msg, None, None);
            let dx = (self.rect.width() as i32 - plan.width) / 2;
            let dy = (self.rect.height() as i32) / 2;
            font.render(fb, GRAY07, &plan, self.rect.min + pt!(dx, dy));
            return;
        }

        let start = self.book_page * self.books_per_page;
        let end = (start + self.books_per_page).min(self.summaries.len());
        let progress_bar_h = scale_by_dpi(8.0, dpi) as i32;
        let card_padding = scale_by_dpi(8.0, dpi) as i32;

        let mut y = list_top + card_padding;
        for summary in &self.summaries[start..end] {
            // Book title.
            let font = font_from_style(fonts, &NORMAL_STYLE, dpi);
            let title_max_w = content_width - scale_by_dpi(60.0, dpi) as i32;
            let title = truncate_title(&summary.title, font, title_max_w);
            let plan = font.plan(&title, None, None);
            font.render(fb, BLACK, &plan, pt!(content_left, y));
            let title_line_h = font.x_heights.1 as i32 - font.x_heights.0 as i32;
            y += title_line_h + card_padding;

            // Progress bar.
            let pct_font = font_from_style(fonts, &MD_SIZE, dpi);
            let pct_text = if summary.finished {
                "Done".to_string()
            } else {
                format!("{}%", (summary.progress_fraction() * 100.0) as i32)
            };
            let pct_plan = pct_font.plan(&pct_text, None, None);
            let pct_w = pct_plan.width + scale_by_dpi(8.0, dpi) as i32;
            let bar_width = content_width - pct_w;
            let bar_y = y;

            // Background (unfilled).
            fb.draw_rectangle(&rect![content_left, bar_y, content_left + bar_width, bar_y + progress_bar_h], GRAY13);
            // Fill.
            let fill_w = (summary.progress_fraction() * bar_width as f32) as i32;
            if fill_w > 0 {
                fb.draw_rectangle(&rect![content_left, bar_y, content_left + fill_w, bar_y + progress_bar_h], GRAY04);
            }
            // Percentage label.
            let pct_x = content_left + bar_width + scale_by_dpi(4.0, dpi) as i32;
            let pct_y = bar_y - pct_font.x_heights.0 as i32 / 2;
            pct_font.render(fb, BLACK, &pct_plan, pt!(pct_x, pct_y));

            y += progress_bar_h + card_padding;

            // Stats line.
            let font = font_from_style(fonts, &MD_SIZE, dpi);
            let stats = if summary.words_per_minute() > 0.0 {
                format!("{} \u{00b7} {} wpm \u{00b7} {} sessions",
                        summary.format_time(),
                        summary.words_per_minute() as i32,
                        summary.session_count)
            } else {
                format!("{} \u{00b7} {} sessions",
                        summary.format_time(),
                        summary.session_count)
            };
            let plan = font.plan(&stats, None, None);
            font.render(fb, GRAY07, &plan, pt!(content_left, y));
            let stats_line_h = font.x_heights.1 as i32 - font.x_heights.0 as i32;
            y += stats_line_h + card_padding * 2;

            // Separator.
            fb.draw_rectangle(&rect![content_left, y - card_padding,
                                      content_right, y - card_padding + 1], GRAY12);
        }

        // === Page Navigation (bottom) ===
        if self.book_pages_count > 1 {
            let nav_y = self.rect.max.y - (h * 0.03) as i32;
            let font = font_from_style(fonts, &MD_SIZE, dpi);
            let label = format!("{} / {}", self.book_page + 1, self.book_pages_count);
            let plan = font.plan(&label, None, None);
            let lx = self.rect.min.x + (self.rect.width() as i32 - plan.width) / 2;
            font.render(fb, BLACK, &plan, pt!(lx, nav_y));
        }
    }

    fn render_rect(&self, rect: &Rectangle) -> Rectangle {
        rect.intersection(&self.rect)
            .unwrap_or(self.rect)
    }

    fn view_id(&self) -> Option<ViewId> {
        Some(ViewId::ReadingStatsView)
    }

    fn is_background(&self) -> bool {
        true
    }

    fn resize(&mut self, rect: Rectangle, hub: &Hub, rq: &mut RenderQueue, context: &mut Context) {
        let dpi = CURRENT_DEVICE.dpi;
        let icon_height = scale_by_dpi(2.0 * SMALL_BAR_HEIGHT / 3.0, dpi) as i32;
        let dy = icon_height / 4;
        let arrow_size = icon_height * 3 / 4;

        // Back button (centered).
        let dx = (rect.width() as i32 - icon_height) / 2;
        let icon_rect = rect![rect.min.x + dx, rect.min.y + dy,
                              rect.min.x + dx + icon_height, rect.min.y + dy + icon_height];
        self.children[0].resize(icon_rect, hub, rq, context);

        // Week nav arrows.
        let chart_nav_y = rect.min.y + (rect.height() as f32 * 0.33) as i32;
        let arrow_rect = rect![rect.min.x + dy, chart_nav_y,
                               rect.min.x + dy + arrow_size, chart_nav_y + arrow_size];
        self.children[1].resize(arrow_rect, hub, rq, context);
        let arrow_rect = rect![rect.max.x - dy - arrow_size, chart_nav_y,
                               rect.max.x - dy, chart_nav_y + arrow_size];
        self.children[2].resize(arrow_rect, hub, rq, context);

        // Book list page arrows.
        let bottom_y = rect.max.y - dy - arrow_size;
        let list_nav_x = rect.width() as i32 / 4;
        let arrow_rect = rect![rect.min.x + list_nav_x - arrow_size, bottom_y,
                               rect.min.x + list_nav_x, bottom_y + arrow_size];
        self.children[3].resize(arrow_rect, hub, rq, context);
        let arrow_rect = rect![rect.max.x - list_nav_x, bottom_y,
                               rect.max.x - list_nav_x + arrow_size, bottom_y + arrow_size];
        self.children[4].resize(arrow_rect, hub, rq, context);

        self.rect = rect;
        rq.add(RenderData::new(self.id, self.rect, UpdateMode::Full));
    }

    fn rect(&self) -> &Rectangle {
        &self.rect
    }

    fn rect_mut(&mut self) -> &mut Rectangle {
        &mut self.rect
    }

    fn children(&self) -> &Vec<Box<dyn View>> {
        &self.children
    }

    fn children_mut(&mut self) -> &mut Vec<Box<dyn View>> {
        &mut self.children
    }

    fn id(&self) -> Id {
        self.id
    }
}

fn truncate_title(title: &str, font: &mut crate::font::Font, max_width: i32) -> String {
    let plan = font.plan(title, None, None);
    if plan.width <= max_width {
        return title.to_string();
    }
    // Binary search for the right truncation point.
    let chars: Vec<char> = title.chars().collect();
    let mut lo = 0;
    let mut hi = chars.len();
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        let candidate: String = chars[..mid].iter().collect::<String>() + "\u{2026}";
        let plan = font.plan(&candidate, None, None);
        if plan.width <= max_width {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    if lo == 0 {
        "\u{2026}".to_string()
    } else {
        chars[..lo].iter().collect::<String>() + "\u{2026}"
    }
}
