mod args;

use clap::Parser as _;
use eframe::egui;
use gomoku::{
    board::{Color, Game, Snapshot},
    vec2::Vec2,
};

use crate::args::Args;

struct GomokuApp {
    game: Game,
    snapshot: Snapshot,
    gps_input: String,
    gps_error: Option<String>,
}

impl GomokuApp {
    /// Replace the game with the position in `gps_input`.
    fn load_gps(&mut self) {
        match Game::from_gps(&self.gps_input) {
            Ok(game) => {
                // the loaded game can have another board size
                self.snapshot = Snapshot::new(game.size());
                self.game = game;
                self.sync_gps();
            }
            Err(err) => self.gps_error = Some(err),
        }
    }

    /// Show the current position in the GPS field.
    fn sync_gps(&mut self) {
        self.gps_input = self.game.to_gps();
        self.gps_error = None;
    }
}

const BOARD_FILL: egui::Color32 = egui::Color32::from_rgb(0xDC, 0xB3, 0x5C);

fn board_frame() -> egui::Frame {
    egui::Frame::default().fill(BOARD_FILL)
}

fn stone_color(color: Color) -> egui::Color32 {
    match color {
        Color::Black => egui::Color32::BLACK,
        Color::White => egui::Color32::WHITE,
    }
}

impl eframe::App for GomokuApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.snapshot.clear();
        self.game.fill_snapshot(&mut self.snapshot);
        egui::Panel::right("toolbar")
            .frame(board_frame())
            .show(ui, |ui| {
                if ui
                    .add_enabled(self.game.can_undo(), egui::Button::new("Undo"))
                    .clicked()
                {
                    self.game.undo();
                    self.sync_gps();
                }

                ui.separator();

                let field = ui.add(
                    egui::TextEdit::singleline(&mut self.gps_input)
                        .hint_text("GPS")
                        .desired_width(140.0),
                );
                let entered = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)); // check if we pressed ENTER in the text field -> will trigger load_gps

                ui.horizontal(|ui| {
                    if ui.button("Load").clicked() || entered {
                        self.load_gps();
                    }
                    if ui.button("Paste").clicked() {
                        ui.ctx()
                            .send_viewport_cmd(egui::ViewportCommand::RequestPaste);
                        ui.ctx().request_repaint(); // redraw
                    }
                    if ui.button("Copy").clicked() {
                        ui.ctx().copy_text(self.game.to_gps());
                    }
                });

                // a paste anywhere in the window (Cmd+V or the Paste button) loads it
                let pasted = ui.input(|i| {
                    i.events.iter().find_map(|event| match event {
                        egui::Event::Paste(text) => Some(text.clone()),
                        _ => None,
                    })
                });
                if let Some(text) = pasted {
                    self.gps_input = text.trim().to_string();
                    self.load_gps();
                }

                // Cmd+C anywhere in the window copies the position,
                // unless the GPS field has focus: then it copies the selected text as usual
                let copied = ui.input(|i| {
                    i.events
                        .iter()
                        .any(|event| matches!(event, egui::Event::Copy))
                });
                if copied && !ui.ctx().text_edit_focused() {
                    ui.ctx().copy_text(self.game.to_gps());
                }

                if let Some(err) = &self.gps_error {
                    ui.colored_label(egui::Color32::DARK_RED, err);
                }

                ui.separator();

                // the list of moves
                egui::ScrollArea::vertical()
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        for (i, played) in self.game.moves().iter().enumerate() {
                            let text = egui::RichText::new(format!(
                                "{:>3}. ({}, {})",
                                i + 1,
                                played.x,
                                played.y
                            ))
                            .monospace()
                            .color(stone_color(if i % 2 == 0 {
                                Color::Black
                            } else {
                                Color::White
                            }));
                            ui.label(text);
                        }
                    });
            });

        egui::Panel::top("score")
            .frame(board_frame().inner_margin(6.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for color in [Color::Black, Color::White] {
                        let (rect, _) =
                            ui.allocate_exact_size(egui::Vec2::splat(18.0), egui::Sense::hover());
                        ui.painter()
                            .circle_filled(rect.center(), 8.0, stone_color(color));
                        ui.label(
                            egui::RichText::new(self.snapshot.captured(color).to_string())
                                .monospace()
                                .size(18.0)
                                .color(stone_color(color)),
                        );
                        ui.add_space(16.0);
                    }
                });
            });

        egui::CentralPanel::default()
            .frame(board_frame())
            .show(ui, |ui| {
                let side = ui.available_size().min_elem();
                let (response, painter) =
                    ui.allocate_painter(egui::Vec2::splat(side), egui::Sense::click_and_drag());
                let (release_primary, release_pos) = ui.input(|i| {
                    (
                        i.pointer.button_released(egui::PointerButton::Primary),
                        i.pointer.interact_pos(),
                    )
                });

                let n = self.game.size();
                let board = response.rect.shrink(side * 0.05);
                let step = board.width() / (n - 1) as f32;
                let radius = step * 0.47;
                let at = |col: usize, row: usize| {
                    board.min + egui::vec2(col as f32 * step, row as f32 * step)
                };
                let line = egui::Stroke::new(1.0, egui::Color32::BLACK);
                for i in 0..n {
                    painter.line_segment([at(i, 0), at(i, n - 1)], line);
                    painter.line_segment([at(0, i), at(n - 1, i)], line);
                }

                if release_primary
                    && response.contains_pointer()
                    && let Some(p) = release_pos
                {
                    let max = (n - 1) as f32;

                    let col = ((p.x - board.min.x) / step).round();
                    let row = ((p.y - board.min.y) / step).round();

                    if (0.0..=max).contains(&col) && (0.0..=max).contains(&row) {
                        let pos = Vec2::new(col as usize, row as usize);
                        if self.snapshot.is_move_legal(pos, self.game.turn()) {
                            self.game.play(pos);
                            self.sync_gps();
                        }
                    }
                }

                let legal_moves = self.snapshot.legal_moves(self.game.turn());

                // draw a small dot for every legal move
                let dot = stone_color(self.game.turn()).gamma_multiply(0x88 as f32 / 255.0);
                for &pos in &legal_moves {
                    painter.circle_filled(at(pos.x, pos.y), radius * 0.2, dot);
                }

                if let Some(p) = response.hover_pos() {
                    let max = (n - 1) as f32;

                    let col = ((p.x - board.min.x) / step).round();
                    let row = ((p.y - board.min.y) / step).round();

                    // only preview on a valid, empty intersection
                    if (0.0..=max).contains(&col)
                        && (0.0..=max).contains(&row)
                        && legal_moves.contains(&Vec2::new(col as usize, row as usize))
                    {
                        painter.circle_filled(
                            at(col as usize, row as usize),
                            radius,
                            stone_color(self.game.turn()).gamma_multiply(0x88 as f32 / 255.0),
                        );
                    }
                }

                for (pos, stone) in self.snapshot.iter() {
                    if let Some(color) = stone {
                        painter.circle_filled(at(pos.x, pos.y), radius, stone_color(color));
                    }
                }
            });
    }
}

fn main() -> Result<(), eframe::Error> {
    let args = Args::parse();
    let game = Game::new(args.goban_size.size());
    eframe::run_native(
        env!("CARGO_BIN_NAME"),
        eframe::NativeOptions::default(),
        Box::new(|_cc| {
            Ok(Box::new(GomokuApp {
                gps_input: game.to_gps(),
                game,
                snapshot: Snapshot::new(args.goban_size.size()),
                gps_error: None,
            }))
        }),
    )
}
