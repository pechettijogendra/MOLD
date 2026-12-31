//! mold-gui — Spatial desktop workspace for Mold.
//!
//! Renders running applications as editable tiles in an egui workspace.
//! Built on eframe (egui's desktop framework) for cross-platform windowing
//! and GPU rendering.

use eframe::egui;
use mold_core::{Address, Edit, ElementKind, Tissue, Value};
use mold_host::Introspector;
use std::collections::HashMap;

/// The spatial workspace containing app tiles.
#[derive(Default)]
pub struct Workspace {
    /// App tiles arranged in the workspace
    tiles: HashMap<String, AppTile>,
    /// Canvas offset (pan)
    offset: egui::Vec2,
    /// Canvas zoom level
    zoom: f32,
}

/// One app tile in the workspace.
#[derive(Clone, Debug)]
pub struct AppTile {
    pub app_id: String,
    pub position: egui::Vec2,
    pub size: egui::Vec2,
    pub tissue: Option<Tissue>,
}

/// Main GUI application state.
pub struct MoldGui {
    workspace: Workspace,
    selected_app: Option<String>,
    selected_element: Option<Address>,
    pending_edits: Vec<Edit>,
    host: Box<dyn mold_host::Introspector + Send>,
}

impl MoldGui {
    pub fn new(host: Box<dyn mold_host::Introspector + Send>) -> Self {
        let mut workspace = Workspace::default();

        // Discover apps and create tiles
        if let Ok(apps) = host.enumerate_apps() {
            let mut x = 50.0;
            let mut y = 50.0;
            for app_id in apps {
                let tile = AppTile {
                    app_id: app_id.clone(),
                    position: egui::vec2(x, y),
                    size: egui::vec2(260.0, 320.0),
                    tissue: None,
                };
                workspace.tiles.insert(app_id, tile);
                x += 300.0;
                if x > 800.0 {
                    x = 50.0;
                    y += 360.0;
                }
            }
        }

        Self {
            workspace,
            selected_app: None,
            selected_element: None,
            pending_edits: Vec::new(),
            host,
        }
    }

    /// Refresh all app tissues from the host.
    fn refresh_tissues(&mut self) {
        if let Ok(apps) = self.host.enumerate_apps() {
            for app_id in apps {
                if let Ok(tissue) = self.host.read_tissue(&app_id) {
                    if let Some(tile) = self.workspace.tiles.get_mut(&app_id) {
                        tile.tissue = Some(tissue);
                    }
                }
            }
        }
    }

    /// Apply all pending edits to the host.
    fn apply_pending_edits(&mut self) {
        for edit in self.pending_edits.drain(..) {
            if let Err(e) = self.host.apply_edit(&edit) {
                eprintln!("mold-gui: edit failed: {e}");
            }
        }
        self.refresh_tissues();
    }
}

impl eframe::App for MoldGui {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.top_panel(ctx);
        self.left_panel(ctx);
        self.center_canvas(ctx);
        self.right_panel(ctx);
        self.bottom_panel(ctx);

        self.apply_pending_edits();
        ctx.request_repaint();
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        // Cleanup
    }
}

/// Top menu bar.
impl MoldGui {
    fn top_panel(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🧊 Mold");
                ui.separator();
                if ui.button("🔄 Refresh").clicked() {
                    self.refresh_tissues();
                }
                if ui.button("✨ Apply Pending").clicked() {
                    self.apply_pending_edits();
                }
                ui.separator();
                ui.label(format!("Apps: {}", self.workspace.tiles.len()));
                ui.label(format!("Edits queued: {}", self.pending_edits.len()));
            });
        });
    }

    /// Left panel: app list.
    fn left_panel(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("app_list").show(ctx, |ui| {
            ui.heading("Apps");
            ui.separator();

            let mut app_ids: Vec<_> = self.workspace.tiles.keys().cloned().collect();
            app_ids.sort();

            for app_id in app_ids {
                let is_selected = self.selected_app.as_ref() == Some(&app_id);
                let tile = self.workspace.tiles.get(&app_id).unwrap();

                let response = ui.selectable_label(is_selected, &app_id);
                if response.clicked() {
                    self.selected_app = Some(app_id.clone());
                    self.selected_element = None;
                }

                if let Some(tissue) = &tile.tissue {
                    ui.label(format!("  Elements: {}", tissue.nodes.len()));
                } else {
                    ui.label("  (loading...)");
                }
            }

            ui.separator();
            ui.label("Demo app is always available.");
        });
    }

    /// Center canvas: spatial workspace with app tiles.
    fn center_canvas(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            let canvas_rect = ui.available_rect_before_wrap();

            // Draw canvas background
            ui.painter().rect_filled(canvas_rect, 0.0, egui::Color32::from_rgb(15, 23, 42));

            // Draw grid
            let grid_size = 40.0 * self.workspace.zoom;
            let offset = self.workspace.offset;
            let mut x = (offset.x % grid_size) - grid_size;
            while x < canvas_rect.max.x {
                ui.painter().line_segment(
                    [egui::pos2(x, canvas_rect.min.y), egui::pos2(x, canvas_rect.max.y)],
                    egui::Stroke::new(1.0, egui::Color32::from_rgb(30, 41, 59)),
                );
                x += grid_size;
            }
            let mut y = (offset.y % grid_size) - grid_size;
            while y < canvas_rect.max.y {
                ui.painter().line_segment(
                    [egui::pos2(canvas_rect.min.x, y), egui::pos2(canvas_rect.max.x, y)],
                    egui::Stroke::new(1.0, egui::Color32::from_rgb(30, 41, 59)),
                );
                y += grid_size;
            }

            // Draw app tiles - collect data first to avoid borrow issues
            let tiles: Vec<(String, AppTile, bool)> = self
                .workspace
                .tiles
                .iter()
                .map(|(app_id, tile)| {
                    let is_selected = self.selected_app.as_ref() == Some(app_id);
                    (app_id.clone(), tile.clone(), is_selected)
                })
                .collect();

            for (app_id, tile, is_selected) in tiles {
                self.draw_app_tile(ui, &app_id, &tile, is_selected);
            }

            // Handle canvas drag to pan
            if ui.response().dragged() {
                let delta = ui.response().drag_delta();
                self.workspace.offset += delta;
            }

            // Zoom with scroll
            if ui.response().hovered() {
                let mut scroll_delta = 0.0;
                ui.input(|i| {
                    for e in &i.events {
                        if let egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta, .. } = e {
                            scroll_delta = -delta.y * 0.001;
                        }
                    }
                });
                if scroll_delta != 0.0 {
                    self.workspace.zoom = (self.workspace.zoom + scroll_delta).clamp(0.5, 2.0);
                }
            }
        });
    }

    /// Draw a single app tile.
    fn draw_app_tile(&mut self, ui: &mut egui::Ui, app_id: &str, tile: &AppTile, is_selected: bool) {
        let pos = tile.position + self.workspace.offset;
        let size = tile.size * self.workspace.zoom;

        let rect = egui::Rect::from_min_size(egui::pos2(pos.x, pos.y), size);

        // Tile background
        let bg_color = if is_selected {
            egui::Color32::from_rgb(30, 58, 95)
        } else {
            egui::Color32::from_rgb(15, 23, 42)
        };
        ui.painter().rect_filled(rect, 8.0, bg_color);
        ui.painter().rect_stroke(rect, 8.0, egui::Stroke::new(1.0, egui::Color32::from_rgb(56, 189, 248)));

        // Tile header (app name)
        let header_rect = egui::Rect::from_min_size(
            egui::pos2(rect.min.x, rect.min.y),
            egui::vec2(rect.width(), 30.0),
        );
        ui.painter().rect_filled(header_rect, 8.0, egui::Color32::from_rgb(30, 41, 59));
        ui.painter().text(
            header_rect.center_top() + egui::vec2(0.0, 8.0),
            egui::Align2::CENTER_TOP,
            app_id.to_string(),
            egui::FontId::proportional(12.0),
            egui::Color32::WHITE,
        );

        // Draw tissue tree as nested boxes
        if let Some(tissue) = &tile.tissue {
            self.draw_tissue_tree(ui, app_id, tissue, rect.min + egui::vec2(10.0, 40.0), self.workspace.zoom);
        }

        // Click to select app
        let response = ui.interact(rect, ui.id().with(app_id), egui::Sense::click());
        if response.clicked() {
            self.selected_app = Some(app_id.to_string());
            self.selected_element = None;
        }
    }

    /// Draw the tissue tree recursively as nested boxes.
    fn draw_tissue_tree(
        &mut self,
        ui: &mut egui::Ui,
        app_id: &str,
        tissue: &Tissue,
        pos: egui::Pos2,
        zoom: f32,
    ) {
        for root_addr in &tissue.roots {
            self.draw_element_node(ui, app_id, tissue, root_addr, pos, zoom, 0);
        }
    }

    /// Draw a single element node and its children.
    fn draw_element_node(
        &mut self,
        ui: &mut egui::Ui,
        app_id: &str,
        tissue: &Tissue,
        addr: &Address,
        pos: egui::Pos2,
        zoom: f32,
        depth: u32,
    ) {
        let el = match tissue.nodes.get(addr) {
            Some(e) => e,
            None => return,
        };

        let node_size = egui::vec2(100.0 * zoom, 22.0 * zoom);
        let indent = depth as f32 * 20.0 * zoom;
        let node_rect = egui::Rect::from_min_size(
            egui::pos2(pos.x + indent, pos.y),
            node_size,
        );

        // Element color by kind
        let color = match el.kind {
            ElementKind::Window => egui::Color32::from_rgb(99, 102, 241),
            ElementKind::Panel => egui::Color32::from_rgb(16, 185, 129),
            ElementKind::Canvas => egui::Color32::from_rgb(236, 72, 153),
            ElementKind::Button => egui::Color32::from_rgb(59, 130, 246),
            ElementKind::Field => egui::Color32::from_rgb(234, 179, 8),
            ElementKind::Checkbox => egui::Color32::from_rgb(168, 85, 247),
            ElementKind::Dropdown => egui::Color32::from_rgb(236, 72, 153),
            ElementKind::Layer => egui::Color32::from_rgb(6, 182, 212),
            ElementKind::Group => egui::Color32::from_rgb(74, 222, 128),
            ElementKind::Mesh => egui::Color32::from_rgb(249, 115, 22),
            ElementKind::Texture => egui::Color32::from_rgb(239, 68, 68),
            ElementKind::Material => egui::Color32::from_rgb(192, 132, 252),
            ElementKind::Keyframe => egui::Color32::from_rgb(14, 165, 233),
            ElementKind::Custom(_) => egui::Color32::from_rgb(156, 163, 175),
        };

        let is_selected = self.selected_element.as_ref() == Some(addr);

        // Draw node box
        ui.painter().rect_filled(node_rect, 4.0, if is_selected {
            color.linear_multiply(1.3)
        } else {
            color
        });
        ui.painter().rect_stroke(node_rect, 4.0, egui::Stroke::new(1.0, egui::Color32::WHITE));

        // Truncate label
        let label_str = el.label.as_deref().unwrap_or(&format!("{:?}", el.kind)).to_string();
        let label = if label_str.len() > 12 { &label_str[..12] } else { &label_str };

        ui.painter().text(
            node_rect.center(),
            egui::Align2::CENTER_CENTER,
            label.to_string(),
            egui::FontId::proportional(10.0),
            egui::Color32::WHITE,
        );

        // Draw children
        let mut child_y = pos.y + 26.0 * zoom;
        for child_addr in &el.children {
            self.draw_element_node(ui, app_id, tissue, child_addr, egui::pos2(pos.x, child_y), zoom, depth + 1);
            child_y += 26.0 * zoom;
        }

        // Click to select element
        let response = ui.interact(node_rect, ui.id().with(addr), egui::Sense::click());
        if response.clicked() {
            self.selected_element = Some(addr.clone());
            self.selected_app = Some(app_id.to_string());
        }

        // Hover tooltip
        if response.hovered() {
            ui.painter().text(
                node_rect.right_bottom() + egui::vec2(8.0, 0.0),
                egui::Align2::LEFT_TOP,
                format!("{} ({:?})", el.label.as_deref().unwrap_or("?"), el.kind),
                egui::FontId::proportional(10.0),
                egui::Color32::WHITE,
            );
        }
    }

    /// Right panel: element inspector.
    fn right_panel(&mut self, ctx: &egui::Context) {
        egui::SidePanel::right("inspector").default_width(300.0).show(ctx, |ui| {
            ui.heading("Inspector");
            ui.separator();

            match (&self.selected_app, &self.selected_element) {
                (Some(app_id), Some(addr)) => {
                    if let Some(tile) = self.workspace.tiles.get(app_id) {
                        if let Some(tissue) = &tile.tissue {
                            if let Some(el) = tissue.nodes.get(addr) {
                                ui.label(format!("Address: {}", addr));
                                ui.label(format!("Kind: {:?}", el.kind));
                                ui.label(format!("Editable: {}", el.editable));
                                ui.separator();

                                ui.heading("Properties");
                                egui::Grid::new("props").show(ui, |ui| {
                                    for (key, value) in &el.properties {
                                        ui.label(key);
                                        ui.label(format!("{value:?}"));
                                        ui.end_row();

                                        // Edit input for this property
                                        if el.editable {
                                            let current = match value {
                                                Value::Str(s) => s.clone(),
                                                Value::Num(n) => n.to_string(),
                                                Value::Bool(b) => b.to_string(),
                                                Value::Color(c) => format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]),
                                                Value::Rect { x, y, w, h } => format!("{x},{y},{w},{h}"),
                                                _ => format!("{value:?}"),
                                            };
                                            let mut input = current.clone();
                                            let response = ui.text_edit_singleline(&mut input);
                                            if response.changed() || response.lost_focus() {
                                                let new_value = parse_value_from_str(&input);
                                                if new_value != *value {
                                                    self.pending_edits.push(Edit::Set {
                                                        addr: addr.clone(),
                                                        key: key.clone(),
                                                        value: new_value,
                                                    });
                                                }
                                            }
                                        }
                                    }
                                });

                                ui.separator();
                                ui.heading("Quick Edits");
                                if ui.button("Set fill to red").clicked() {
                                    self.pending_edits.push(Edit::Set {
                                        addr: addr.clone(),
                                        key: "fill".into(),
                                        value: Value::Color([255, 0, 0, 255]),
                                    });
                                }
                                if ui.button("Set fill to blue").clicked() {
                                    self.pending_edits.push(Edit::Set {
                                        addr: addr.clone(),
                                        key: "fill".into(),
                                        value: Value::Color([0, 128, 255, 255]),
                                    });
                                }
                                if ui.button("Set fill to green").clicked() {
                                    self.pending_edits.push(Edit::Set {
                                        addr: addr.clone(),
                                        key: "fill".into(),
                                        value: Value::Color([0, 255, 0, 255]),
                                    });
                                }

                                if !self.pending_edits.is_empty() {
                                    ui.separator();
                                    if ui.button(format!("Apply {} pending edit(s)", self.pending_edits.len())).clicked() {
                                        self.apply_pending_edits();
                                    }
                                }
                            }
                        }
                    }
                }
                _ => {
                    ui.label("Select an element to inspect.");
                    ui.label("Click any element in an app tile.");
                }
            }
        });
    }

    /// Bottom panel: agent chat.
    fn bottom_panel(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("agent_chat").default_height(120.0).show(ctx, |ui| {
            ui.heading("Agent");
            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Goal:");
                let mut goal_input = String::new();
                let response = ui.text_edit_singleline(&mut goal_input);
                if ui.button("Run").clicked() || (response.lost_focus() && !goal_input.is_empty()) {
                    if !goal_input.is_empty() {
                        self.run_agent_goal(&goal_input);
                    }
                }
            });

            if !self.pending_edits.is_empty() {
                ui.colored_label(egui::Color32::from_rgb(234, 179, 8), format!("{} edit(s) queued — click Apply", self.pending_edits.len()));
            }
        });
    }

    /// Run the AI agent with a goal.
    fn run_agent_goal(&mut self, goal: &str) {
        use mold_agent::{Agent, MockAgent};

        let agent = MockAgent;

        if let Some(app_id) = &self.selected_app {
            if let Ok(tissue) = self.host.read_tissue(app_id) {
                if let Ok(step) = agent.plan(goal, &tissue) {
                    for edit in step.edits {
                        self.pending_edits.push(edit);
                    }
                    eprintln!("Agent: {}", step.reasoning);
                }
            }
        }
    }
}

/// Parse a value from a string input.
fn parse_value_from_str(s: &str) -> Value {
    if let Some(rest) = s.strip_prefix('#') {
        let b = u32::from_str_radix(rest, 16).unwrap_or(0);
        Value::Color([((b >> 16) & 0xff) as u8, ((b >> 8) & 0xff) as u8, (b & 0xff) as u8, 255])
    } else if let Ok(n) = s.parse::<f64>() {
        Value::Num(n)
    } else if s == "true" || s == "false" {
        Value::Bool(s == "true")
    } else {
        Value::Str(s.into())
    }
}
