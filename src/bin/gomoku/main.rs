mod args;

use std::ops;

use clap::Parser as _;
use eframe::egui;
use gomoku::{
    board::{Goban, Stone},
    vec2::Vec2,
};

use crate::args::Args;

enum AnyGoban {
    Goban9(Box<Goban<9>>),
    Goban13(Box<Goban<13>>),
    Goban15(Box<Goban<15>>),
    Goban19(Box<Goban<19>>),
}

impl ops::Index<usize> for AnyGoban {
    type Output = Stone;
    fn index(&self, i: usize) -> &Self::Output {
        match self {
            AnyGoban::Goban9(goban) => &goban[i],
            AnyGoban::Goban13(goban) => &goban[i],
            AnyGoban::Goban15(goban) => &goban[i],
            AnyGoban::Goban19(goban) => &goban[i],
        }
    }
}

impl ops::IndexMut<usize> for AnyGoban {
    fn index_mut(&mut self, i: usize) -> &mut Self::Output {
        match self {
            AnyGoban::Goban9(goban) => &mut goban[i],
            AnyGoban::Goban13(goban) => &mut goban[i],
            AnyGoban::Goban15(goban) => &mut goban[i],
            AnyGoban::Goban19(goban) => &mut goban[i],
        }
    }
}

impl ops::Index<Vec2> for AnyGoban {
    type Output = Stone;
    fn index(&self, i: Vec2) -> &Self::Output {
        match self {
            AnyGoban::Goban9(goban) => &goban[i],
            AnyGoban::Goban13(goban) => &goban[i],
            AnyGoban::Goban15(goban) => &goban[i],
            AnyGoban::Goban19(goban) => &goban[i],
        }
    }
}

impl ops::IndexMut<Vec2> for AnyGoban {
    fn index_mut(&mut self, i: Vec2) -> &mut Self::Output {
        match self {
            AnyGoban::Goban9(goban) => &mut goban[i],
            AnyGoban::Goban13(goban) => &mut goban[i],
            AnyGoban::Goban15(goban) => &mut goban[i],
            AnyGoban::Goban19(goban) => &mut goban[i],
        }
    }
}

impl AnyGoban {
    fn size(&self) -> usize {
        match self {
            Self::Goban9(_) => 9,
            Self::Goban13(_) => 13,
            Self::Goban15(_) => 15,
            Self::Goban19(_) => 19,
        }
    }

    fn iter(&self) -> impl Iterator<Item = (Vec2, Stone)> {
        match self {
            AnyGoban::Goban9(goban) => {
                Box::new(goban.iter()) as Box<dyn Iterator<Item = (Vec2, Stone)>>
            }
            AnyGoban::Goban13(goban) => Box::new(goban.iter()),
            AnyGoban::Goban15(goban) => Box::new(goban.iter()),
            AnyGoban::Goban19(goban) => Box::new(goban.iter()),
        }
    }
}

struct GomokuApp {
    goban: AnyGoban,
}

impl eframe::App for GomokuApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(egui::Color32::from_rgb(0xDC, 0xB3, 0x5C)))
            .show(ui, |ui| {
                let side = ui.available_size().min_elem();
                let (response, painter) =
                    ui.allocate_painter(egui::Vec2::splat(side), egui::Sense::click_and_drag());
                let (release_primary, release_secondary, release_pos) = ui.input(|i| {
                    (
                        i.pointer.button_released(egui::PointerButton::Primary),
                        i.pointer.button_released(egui::PointerButton::Secondary),
                        i.pointer.interact_pos(),
                    )
                });

                let board = response.rect.shrink(side * 0.05);
                let step = board.width() / (self.goban.size() - 1) as f32;
                let at = |col: usize, row: usize| {
                    board.min + egui::vec2(col as f32 * step, row as f32 * step)
                };
                let line = egui::Stroke::new(1.0, egui::Color32::BLACK);
                for i in 0..self.goban.size() {
                    painter.line_segment([at(i, 0), at(i, self.goban.size() - 1)], line);
                    painter.line_segment([at(0, i), at(self.goban.size() - 1, i)], line);
                }

                if (release_primary || release_secondary)
                    && response.contains_pointer()
                    && let Some(p) = release_pos
                {
                    let n = self.goban.size();
                    let max = (n - 1) as f32;

                    let col = ((p.x - board.min.x) / step).round();
                    let row = ((p.y - board.min.y) / step).round();

                    if (0.0..=max).contains(&col) && (0.0..=max).contains(&row) {
                        let stone = if release_primary {
                            gomoku::board::Stone::White
                        } else {
                            gomoku::board::Stone::Black
                        };
                        self.goban[Vec2::new(col as usize, row as usize)] = stone;
                    }
                }
                if let Some(p) = response.hover_pos() {
                    let n = self.goban.size();
                    let max = (n - 1) as f32;

                    let col = ((p.x - board.min.x) / step).round();
                    let row = ((p.y - board.min.y) / step).round();

                    // only preview on a valid, empty intersection
                    if (0.0..=max).contains(&col)
                        && (0.0..=max).contains(&row)
                        && self.goban[Vec2::new(col as usize, row as usize)]
                            == gomoku::board::Stone::Empty
                    {
                        painter.circle_filled(
                            at(col as usize, row as usize),
                            step * 0.47,
                            egui::Color32::from_gray(0x88), // semi-transparent grey
                        );
                    }
                }

                for (pos, stone) in self.goban.iter() {
                    match stone {
                        Stone::Empty => {}
                        Stone::White => {
                            painter.circle_filled(
                                at(pos.x, pos.y),
                                step * 0.47,
                                egui::Color32::WHITE,
                            );
                        }
                        Stone::Black => {
                            painter.circle_filled(
                                at(pos.x, pos.y),
                                step * 0.47,
                                egui::Color32::BLACK,
                            );
                        }
                    }
                }
            });
    }
}

fn main() -> Result<(), eframe::Error> {
    let args = Args::parse();
    let mut goban = match args.goban_size {
        args::GobanSize::Goban9 => AnyGoban::Goban9(Box::new(Goban::empty())),
        args::GobanSize::Goban13 => AnyGoban::Goban13(Box::new(Goban::empty())),
        args::GobanSize::Goban15 => AnyGoban::Goban15(Box::new(Goban::empty())),
        args::GobanSize::Goban19 => AnyGoban::Goban19(Box::new(Goban::empty())),
    };
    goban[Vec2::new(3, 3)] = Stone::Black;
    goban[Vec2::new(6, 6)] = Stone::White;
    eframe::run_native(
        env!("CARGO_BIN_NAME"),
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(GomokuApp { goban }))),
    )
}
