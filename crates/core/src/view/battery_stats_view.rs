use chrono::Timelike;
use crate::battery_stats::{BatteryEvent, BatteryEventKind};
use crate::device::CURRENT_DEVICE;
use crate::geom::{Point, Rectangle, CornerSpec, CycleDir};
use crate::view::icon::Icon;
use crate::view::{View, Event, Hub, Bus, RenderQueue, RenderData};
use crate::view::{Id, ID_FEEDER, SMALL_BAR_HEIGHT};
use crate::framebuffer::{Framebuffer, UpdateMode};
use crate::font::{Fonts, font_from_style, NORMAL_STYLE, MD_SIZE};
use crate::unit::scale_by_dpi;
use crate::color::{BLACK, WHITE, GRAY07, GRAY12, GRAY13};
use crate::context::Context;

const GRAPH_MARGIN_LEFT: f32 = 48.0;
const GRAPH_MARGIN_RIGHT: f32 = 20.0;
const GRAPH_MARGIN_TOP: f32 = 52.0;
const GRAPH_MARGIN_BOTTOM: f32 = 36.0;
const DATA_POINT_RADIUS: i32 = 3;
const LINE_RADIUS: f32 = 1.5;

fn format_date_label(date_str: &str) -> String {
    chrono::NaiveDate::parse_from_str(date_str, "%Y-%m-%d")
        .map(|d| d.format("Battery \u{2014} %B %-d, %Y").to_string())
        .unwrap_or_else(|_| format!("Battery \u{2014} {}", date_str))
}

pub struct BatteryStatsView {
    id: Id,
    rect: Rectangle,
    children: Vec<Box<dyn View>>,
    events: Vec<BatteryEvent>,
    date_label: String,
    day_index: usize,
}

impl BatteryStatsView {
    pub fn new(rect: Rectangle, rq: &mut RenderQueue, context: &mut Context) -> BatteryStatsView {
        let id = ID_FEEDER.next();
        let mut children = Vec::new();
        let dpi = CURRENT_DEVICE.dpi;
        let icon_height = scale_by_dpi(2.0 * SMALL_BAR_HEIGHT / 3.0, dpi) as i32;

        // Back button (centered).
        let dx = (rect.width() as i32 - icon_height) / 2;
        let dy = icon_height / 4;
        let icon_rect = rect![rect.min.x + dx, rect.min.y + dy,
                              rect.min.x + dx + icon_height, rect.min.y + dy + icon_height];
        let icon = Icon::new("back", icon_rect, Event::Back)
                       .corners(Some(CornerSpec::Uniform(icon_height / 2)));
        children.push(Box::new(icon) as Box<dyn View>);

        // Left arrow.
        let arrow_rect = rect![rect.min.x + dy, rect.min.y + dy,
                               rect.min.x + dy + icon_height, rect.min.y + dy + icon_height];
        let left_arrow = Icon::new("arrow-left", arrow_rect, Event::Page(CycleDir::Previous))
                             .corners(Some(CornerSpec::Uniform(icon_height / 2)));
        children.push(Box::new(left_arrow) as Box<dyn View>);

        // Right arrow.
        let arrow_rect = rect![rect.max.x - dy - icon_height, rect.min.y + dy,
                               rect.max.x - dy, rect.min.y + dy + icon_height];
        let right_arrow = Icon::new("arrow-right", arrow_rect, Event::Page(CycleDir::Next))
                              .corners(Some(CornerSpec::Uniform(icon_height / 2)));
        children.push(Box::new(right_arrow) as Box<dyn View>);

        let day_count = context.battery_stats.day_count();
        let day_index = day_count.saturating_sub(1);

        let (events, date_label) = if let Some(day) = context.battery_stats.day_at(day_index) {
            (day.events.clone(), format_date_label(&day.date))
        } else {
            (Vec::new(), "Battery \u{2014} No Data".to_string())
        };

        rq.add(RenderData::new(id, rect, UpdateMode::Full));

        BatteryStatsView {
            id,
            rect,
            children,
            events,
            date_label,
            day_index,
        }
    }
}

fn time_to_x(timestamp: &chrono::NaiveDateTime, graph_rect: &Rectangle) -> i32 {
    let secs = timestamp.time().num_seconds_from_midnight() as f32;
    let fraction = secs / 86400.0;
    graph_rect.min.x + (fraction * graph_rect.width() as f32) as i32
}

fn capacity_to_y(capacity: f32, graph_rect: &Rectangle) -> i32 {
    let fraction = capacity.clamp(0.0, 100.0) / 100.0;
    graph_rect.max.y - (fraction * graph_rect.height() as f32) as i32
}

impl View for BatteryStatsView {
    fn handle_event(&mut self, evt: &Event, _hub: &Hub, _bus: &mut Bus, rq: &mut RenderQueue, context: &mut Context) -> bool {
        match *evt {
            Event::Page(dir) => {
                let day_count = context.battery_stats.day_count();
                if day_count == 0 {
                    return true;
                }
                match dir {
                    CycleDir::Previous => {
                        if self.day_index > 0 {
                            self.day_index -= 1;
                        }
                    },
                    CycleDir::Next => {
                        if self.day_index < day_count - 1 {
                            self.day_index += 1;
                        }
                    },
                }
                if let Some(day) = context.battery_stats.day_at(self.day_index) {
                    self.events = day.events.clone();
                    self.date_label = format_date_label(&day.date);
                } else {
                    self.events.clear();
                    self.date_label = "Battery \u{2014} No Data".to_string();
                }
                rq.add(RenderData::new(self.id, self.rect, UpdateMode::Gui));
                true
            },
            _ => false,
        }
    }

    fn render(&self, fb: &mut dyn Framebuffer, _rect: Rectangle, fonts: &mut Fonts) {
        let dpi = CURRENT_DEVICE.dpi;

        // Clear background.
        fb.draw_rectangle(&self.rect, WHITE);

        // Draw title.
        let font = font_from_style(fonts, &NORMAL_STYLE, dpi);
        let plan = font.plan(&self.date_label, None, None);
        let title_dx = (self.rect.width() as i32 - plan.width) / 2;
        let title_dy = scale_by_dpi(GRAPH_MARGIN_TOP / 2.0, dpi) as i32;
        font.render(fb, BLACK, &plan, self.rect.min + pt!(title_dx, title_dy));

        // Compute graph area.
        let ml = scale_by_dpi(GRAPH_MARGIN_LEFT, dpi) as i32;
        let mr = scale_by_dpi(GRAPH_MARGIN_RIGHT, dpi) as i32;
        let mt = scale_by_dpi(GRAPH_MARGIN_TOP, dpi) as i32;
        let mb = scale_by_dpi(GRAPH_MARGIN_BOTTOM, dpi) as i32;
        let graph = rect![self.rect.min.x + ml, self.rect.min.y + mt,
                          self.rect.max.x - mr, self.rect.max.y - mb];

        // Draw horizontal grid lines and Y-axis labels (0%, 25%, 50%, 75%, 100%).
        let font = font_from_style(fonts, &MD_SIZE, dpi);
        for i in 0..=4 {
            let pct = i as f32 * 25.0;
            let y = capacity_to_y(pct, &graph);
            // Grid line.
            let line_rect = rect![graph.min.x, y, graph.max.x, y + 1];
            fb.draw_rectangle(&line_rect, if i == 0 { BLACK } else { GRAY12 });
            // Label.
            let label = format!("{}%", pct as i32);
            let plan = font.plan(&label, None, None);
            let lx = graph.min.x - plan.width - scale_by_dpi(4.0, dpi) as i32;
            let ly = y - font.x_heights.0 as i32 / 2;
            font.render(fb, BLACK, &plan, pt!(lx, ly));
        }

        // Draw Y-axis line.
        let axis_rect = rect![graph.min.x, graph.min.y, graph.min.x + 1, graph.max.y + 1];
        fb.draw_rectangle(&axis_rect, BLACK);

        // Draw X-axis line.
        let axis_rect = rect![graph.min.x, graph.max.y, graph.max.x, graph.max.y + 1];
        fb.draw_rectangle(&axis_rect, BLACK);

        // Draw vertical grid lines and X-axis labels (0:00, 6:00, 12:00, 18:00, 24:00).
        let font = font_from_style(fonts, &MD_SIZE, dpi);
        for i in 0..=4 {
            let hour = i * 6;
            let x = graph.min.x + (hour as f32 / 24.0 * graph.width() as f32) as i32;
            // Grid line.
            if i > 0 {
                let line_rect = rect![x, graph.min.y, x + 1, graph.max.y];
                fb.draw_rectangle(&line_rect, GRAY12);
            }
            // Label.
            let label = format!("{}:00", hour);
            let plan = font.plan(&label, None, None);
            let lx = x - plan.width / 2;
            let ly = graph.max.y + scale_by_dpi(4.0, dpi) as i32;
            font.render(fb, BLACK, &plan, pt!(lx, ly));
        }

        // Shade suspend periods.
        let mut suspend_x: Option<i32> = None;
        for event in &self.events {
            match event.kind {
                BatteryEventKind::Suspend => {
                    suspend_x = Some(time_to_x(&event.timestamp, &graph));
                },
                BatteryEventKind::Resume => {
                    if let Some(sx) = suspend_x.take() {
                        let rx = time_to_x(&event.timestamp, &graph);
                        let shade = rect![sx, graph.min.y, rx, graph.max.y];
                        fb.draw_rectangle(&shade, GRAY13);
                    }
                },
                _ => {},
            }
        }
        // If still suspended (no resume after last suspend), shade to current time.
        if let Some(sx) = suspend_x {
            let now_x = {
                let now = chrono::Local::now().naive_local();
                time_to_x(&now, &graph)
            };
            let shade = rect![sx, graph.min.y, now_x, graph.max.y];
            fb.draw_rectangle(&shade, GRAY13);
        }

        // Draw data line connecting all events.
        let points: Vec<Point> = self.events.iter().map(|e| {
            pt!(time_to_x(&e.timestamp, &graph),
                capacity_to_y(e.capacity, &graph))
        }).collect();

        for pair in points.windows(2) {
            fb.draw_segment(pair[0], pair[1], LINE_RADIUS, LINE_RADIUS, BLACK);
        }

        // Draw data point dots.
        for pt in &points {
            fb.draw_disk(*pt, DATA_POINT_RADIUS, BLACK);
        }

        // Draw lifecycle markers (triangles at top for PowerOn/PowerOff).
        let marker_size = scale_by_dpi(8.0, dpi) as i32;
        for event in &self.events {
            match event.kind {
                BatteryEventKind::PowerOn | BatteryEventKind::PowerOff => {
                    let x = time_to_x(&event.timestamp, &graph);
                    let y = graph.min.y;
                    let color = match event.kind {
                        BatteryEventKind::PowerOn => GRAY07,
                        _ => BLACK,
                    };
                    fb.draw_triangle(&[
                        pt!(x, y),
                        pt!(x - marker_size / 2, y - marker_size),
                        pt!(x + marker_size / 2, y - marker_size),
                    ], color);
                },
                _ => {},
            }
        }

        // If no data, show a message.
        if self.events.is_empty() {
            let font = font_from_style(fonts, &NORMAL_STYLE, dpi);
            let msg = "No battery data recorded yet.";
            let plan = font.plan(msg, None, None);
            let dx = (self.rect.width() as i32 - plan.width) / 2;
            let dy = (self.rect.height() as i32) / 2;
            font.render(fb, GRAY07, &plan, self.rect.min + pt!(dx, dy));
        }
    }

    fn render_rect(&self, rect: &Rectangle) -> Rectangle {
        rect.intersection(&self.rect)
            .unwrap_or(self.rect)
    }

    fn is_background(&self) -> bool {
        true
    }

    fn resize(&mut self, rect: Rectangle, hub: &Hub, rq: &mut RenderQueue, context: &mut Context) {
        let dpi = CURRENT_DEVICE.dpi;
        let icon_height = scale_by_dpi(2.0 * SMALL_BAR_HEIGHT / 3.0, dpi) as i32;
        let dy = icon_height / 4;

        // Back button (centered).
        let dx = (rect.width() as i32 - icon_height) / 2;
        let icon_rect = rect![rect.min.x + dx, rect.min.y + dy,
                              rect.min.x + dx + icon_height, rect.min.y + dy + icon_height];
        self.children[0].resize(icon_rect, hub, rq, context);

        // Left arrow.
        let arrow_rect = rect![rect.min.x + dy, rect.min.y + dy,
                               rect.min.x + dy + icon_height, rect.min.y + dy + icon_height];
        self.children[1].resize(arrow_rect, hub, rq, context);

        // Right arrow.
        let arrow_rect = rect![rect.max.x - dy - icon_height, rect.min.y + dy,
                               rect.max.x - dy, rect.min.y + dy + icon_height];
        self.children[2].resize(arrow_rect, hub, rq, context);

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
