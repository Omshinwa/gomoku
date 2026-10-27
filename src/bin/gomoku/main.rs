mod args;

use clap::Parser as _;
use eframe::egui;
use gomoku::{
    board::{AnyGoban, Color, Game, Goban, Square},
    vec2::Vec2,
};

use crate::args::Args;

struct GomokuApp {
    game: Game,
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
        egui::Panel::right("toolbar")
            .frame(board_frame())
            .show(ui, |ui| {
                if ui
                    .add_enabled(self.game.can_undo(), egui::Button::new("Undo"))
                    .clicked()
                {
                    self.game.undo();
                }

                ui.separator();

                // the list of moves
                egui::ScrollArea::vertical()
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        for (i, played) in self.game.history().enumerate() {
                            let mut text = egui::RichText::new(format!(
                                "{:>3}. ({}, {})",
                                i + 1,
                                played.pos.x,
                                played.pos.y
                            ))
                            .monospace()
                            .color(stone_color(played.color));
                            if played.captured {
                                text = text.underline();
                            }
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
                            egui::RichText::new(self.game.captured(color).to_string())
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

                let mut legal_moves = self.game.legal_moves();

                if release_primary
                    && response.contains_pointer()
                    && let Some(p) = release_pos
                {
                    let max = (n - 1) as f32;

                    let col = ((p.x - board.min.x) / step).round();
                    let row = ((p.y - board.min.y) / step).round();

                    if (0.0..=max).contains(&col) && (0.0..=max).contains(&row) {
                        let pos = Vec2::new(col as usize, row as usize);
                        if legal_moves.contains(&pos) {
                            self.game.play(pos);
                            legal_moves = self.game.legal_moves();
                        }
                    }
                }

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

                for (pos, stone) in self.game.iter() {
                    if let Square::Stone(color) = stone {
                        painter.circle_filled(at(pos.x, pos.y), radius, stone_color(color));
                    }
                }
            });
    }
}

fn main() -> Result<(), eframe::Error> {
    let args = Args::parse();
    let goban = match args.goban_size {
        args::GobanSize::Goban9 => AnyGoban::Goban9(Box::new(Goban::empty())),
        args::GobanSize::Goban13 => AnyGoban::Goban13(Box::new(Goban::empty())),
        args::GobanSize::Goban15 => AnyGoban::Goban15(Box::new(Goban::empty())),
        args::GobanSize::Goban19 => AnyGoban::Goban19(Box::new(Goban::empty())),
    };
    let mut game = Game::new(goban);
    game.play(Vec2::new(3, 3));
    game.play(Vec2::new(6, 6));
    eframe::run_native(
        env!("CARGO_BIN_NAME"),
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(GomokuApp { game }))),
    )
}
