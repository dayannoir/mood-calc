#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod calculator;
mod character;

use calculator::{Calculator, KeyAction, Mood};
use character::CharacterRenderer;
use eframe::egui::{
    self, Align, Color32, FontId, Key, Layout, Pos2, Rect, Sense, Stroke, TextStyle, Vec2,
};
use std::time::Duration;

struct MoodCalc {
    calculator: Calculator,
    renderer: CharacterRenderer,
}

impl Default for MoodCalc {
    fn default() -> Self {
        Self {
            calculator: Calculator::default(),
            renderer: CharacterRenderer::default(),
        }
    }
}

impl eframe::App for MoodCalc {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(egui::Visuals::dark());

        let now = ctx.input(|input| input.time);

        if self
            .calculator
            .dance_until
            .map_or(false, |end| now >= end)
        {
            self.calculator.dance_until = None;
        }

        let dancing = self.calculator.dance_until.is_some();

        self.renderer.update(now, dancing);
        handle_keyboard(ctx, &mut self.calculator, now);

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(Color32::from_rgb(9, 12, 25))
                    .inner_margin(14.0),
            )
            .show(ctx, |ui| {
                let available = ui.available_size();

                ui.vertical_centered(|ui| {
                    draw_header(ui, self.calculator.mood, dancing);

                    ui.add_space(8.0);

                    if available.width < 690.0 {
                        draw_mobile_layout(
                            ui,
                            &mut self.calculator,
                            &self.renderer,
                            dancing,
                            now,
                        );
                    } else {
                        draw_desktop_layout(
                            ui,
                            &mut self.calculator,
                            &self.renderer,
                            dancing,
                            now,
                        );
                    }
                });
            });

        ctx.request_repaint_after(if dancing {
            Duration::from_millis(16)
        } else {
            Duration::from_millis(50)
        });
    }
}

fn draw_header(ui: &mut egui::Ui, mood: Mood, dancing: bool) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new("✦")
                .size(28.0)
                .color(Color32::from_rgb(255, 209, 102)),
        );

        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new("MOOD CALC")
                    .font(FontId::proportional(29.0))
                    .strong()
                    .color(Color32::from_rgb(245, 247, 255)),
            );

            ui.label(
                egui::RichText::new("A calculator with emotional support")
                    .font(FontId::proportional(13.0))
                    .color(Color32::from_rgb(142, 153, 181)),
            );
        });

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let status = if dancing { "DANCING!" } else { mood.label() };

            draw_glow_pill(ui, status, mood.color());
        });
    });
}

fn draw_glow_pill(ui: &mut egui::Ui, text: &str, color: Color32) {
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        FontId::proportional(13.0),
        Color32::WHITE,
    );

    let desired = Vec2::new(galley.size().x + 28.0, 32.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::hover());

    ui.painter().rect_filled(
        rect,
        16.0,
        Color32::from_rgb(22, 28, 48),
    );
    ui.painter().rect_stroke(
        rect,
        16.0,
        Stroke::new(1.0, color.gamma_multiply(0.65)),
    );
    ui.painter().circle_filled(
        rect.left_center() + Vec2::new(13.0, 0.0),
        4.0,
        color,
    );

    ui.painter().galley(
        rect.left_center() + Vec2::new(22.0, 0.0),
        galley,
        Color32::WHITE,
    );

    let _ = response;
}

fn draw_desktop_layout(
    ui: &mut egui::Ui,
    calculator: &mut Calculator,
    renderer: &CharacterRenderer,
    dancing: bool,
    now: f64,
) {
    ui.horizontal_top(|ui| {
        ui.add_space(4.0);

        ui.vertical(|ui| {
            ui.add_space(2.0);
            draw_character_panel(ui, renderer, calculator, dancing, now);
            ui.add_space(10.0);
            draw_message_panel(ui, calculator.mood);
        });

        ui.add_space(12.0);

        ui.vertical(|ui| {
            ui.add_space(2.0);
            draw_display_panel(ui, calculator);
            ui.add_space(12.0);
            draw_keypad(ui, calculator, now);
        });
    });
}

fn draw_mobile_layout(
    ui: &mut egui::Ui,
    calculator: &mut Calculator,
    renderer: &CharacterRenderer,
    dancing: bool,
    now: f64,
) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            draw_display_panel(ui, calculator);
        });

        ui.add_space(9.0);

        ui.vertical(|ui| {
            draw_character_panel(ui, renderer, calculator, dancing, now);
        });
    });

    ui.add_space(9.0);
    draw_message_panel(ui, calculator.mood);
    ui.add_space(9.0);
    draw_keypad(ui, calculator, now);
}

fn draw_character_panel(
    ui: &mut egui::Ui,
    renderer: &CharacterRenderer,
    calculator: &Calculator,
    dancing: bool,
    now: f64,
) {
    let desired = if ui.available_width() > 650.0 {
        Vec2::new(320.0, 420.0)
    } else {
        Vec2::new(245.0, 310.0)
    };

    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());

    draw_neon_frame(ui.painter(), rect, calculator.mood.color());

    let inset = 5.0;

    let stage_rect = Rect::from_min_max(
        rect.left_top() + Vec2::splat(inset),
        rect.right_bottom() - Vec2::splat(inset),
    );

    renderer.draw(
        ui.painter(),
        stage_rect,
        calculator.mood,
        dancing,
        now,
    );
}

fn draw_neon_frame(
    painter: &egui::Painter,
    rect: Rect,
    color: Color32,
) {
    painter.rect_filled(
        rect,
        22.0,
        Color32::from_rgb(15, 20, 37),
    );

    for (offset, alpha) in [(0.0_f32, 0.16_f32), (3.0, 0.07)] {
        painter.rect_stroke(
            rect.expand(offset),
            22.0,
            Stroke::new(2.0, color.gamma_multiply(alpha)),
        );
    }

    painter.rect_stroke(
        rect,
        22.0,
        Stroke::new(1.5, color.gamma_multiply(0.75)),
    );
}

fn draw_message_panel(ui: &mut egui::Ui, mood: Mood) {
    let text = ui.input(|input| input.pointer.press_time());
    let _ = text;

    let message = match mood {
        Mood::Happy => "That was easy. I barely woke up.",
        Mood::Thinking => "Wait... I'm pretending to be a genius.",
        Mood::Tired => "My brain needs a coffee.",
        Mood::Angry => "I want to speak to the math manager.",
        Mood::Sad => "A negative answer. Mood checks out.",
    };

    let height = 52.0;

    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), height),
        Sense::hover(),
    );

    ui.painter().rect_filled(
        rect,
        13.0,
        Color32::from_rgb(20, 26, 46),
    );
    ui.painter().rect_stroke(
        rect,
        13.0,
        Stroke::new(1.0, mood.color().gamma_multiply(0.42)),
    );

    ui.painter().text(
        rect.left_center() + Vec2::new(15.0, 0.0),
        Align2::left_center(),
        message,
        FontId::proportional(13.0),
        Color32::from_rgb(205, 213, 235),
    );
}

fn draw_display_panel(ui: &mut egui::Ui, calculator: &Calculator) {
    let width = ui.available_width().min(430.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 132.0), Sense::hover());

    ui.painter().rect_filled(
        rect,
        20.0,
        Color32::from_rgb(11, 17, 32),
    );

    ui.painter().rect_stroke(
        rect,
        20.0,
        Stroke::new(1.0, Color32::from_rgb(67, 83, 121)),
    );

    // Glass reflection.
    ui.painter().rect_filled(
        Rect::from_min_max(
            rect.left_top() + Vec2::new(7.0, 7.0),
            Pos2::new(rect.left() + rect.width() * 0.45, rect.top() + 45.0),
        ),
        14.0,
        Color32::from_white_alpha(8),
    );

    let expression = if calculator.expression.is_empty() {
        "0".to_owned()
    } else {
        calculator.expression.clone()
    };

    let answer = if calculator.result.is_empty() {
        "—".to_owned()
    } else {
        calculator.result.clone()
    };

    ui.painter().text(
        rect.left_top() + Vec2::new(19.0, 18.0),
        Align2::left_top(),
        expression,
        FontId::proportional(20.0),
        Color32::from_rgb(148, 163, 197),
    );

    ui.painter().text(
        rect.right_bottom() + Vec2::new(-18.0, -15.0),
        Align2::right_bottom(),
        answer,
        FontId::proportional(38.0),
        Color32::from_rgb(255, 214, 104),
    );
}

fn draw_keypad(
    ui: &mut egui::Ui,
    calculator: &mut Calculator,
    now: f64,
) {
    let rows = [
        [
            KeyAction::Clear,
            KeyAction::Backspace,
            KeyAction::OpenParen,
            KeyAction::CloseParen,
            KeyAction::Power,
        ],
        [
            KeyAction::Digit('7'),
            KeyAction::Digit('8'),
            KeyAction::Digit('9'),
            KeyAction::Divide,
            KeyAction::Percent,
        ],
        [
            KeyAction::Digit('4'),
            KeyAction::Digit('5'),
            KeyAction::Digit('6'),
            KeyAction::Multiply,
            KeyAction::Decimal,
        ],
        [
            KeyAction::Digit('1'),
            KeyAction::Digit('2'),
            KeyAction::Digit('3'),
            KeyAction::Subtract,
            KeyAction::Equals,
        ],
        [
            KeyAction::Digit('0'),
            KeyAction::Digit('0'),
            KeyAction::Digit('0'),
            KeyAction::Add,
            KeyAction::Equals,
        ],
    ];

    // Remove percent until it is implemented safely.
    let rows = [
        [
            KeyAction::Clear,
            KeyAction::Backspace,
            KeyAction::OpenParen,
            KeyAction::CloseParen,
            KeyAction::Power,
        ],
        [
            KeyAction::Digit('7'),
            KeyAction::Digit('8'),
            KeyAction::Digit('9'),
            KeyAction::Divide,
            KeyAction::Digit('0'),
        ],
        [
            KeyAction::Digit('4'),
            KeyAction::Digit('5'),
            KeyAction::Digit('6'),
            KeyAction::Multiply,
            KeyAction::Decimal,
        ],
        [
            KeyAction::Digit('1'),
            KeyAction::Digit('2'),
            KeyAction::Digit('3'),
            KeyAction::Subtract,
            KeyAction::Equals,
        ],
        [
            KeyAction::Digit('0'),
            KeyAction::Digit('0'),
            KeyAction::Digit('0'),
            KeyAction::Add,
            KeyAction::Equals,
        ],
    ];

    egui::Grid::new("keypad")
        .spacing(Vec2::new(7.0, 7.0))
        .show(ui, |ui| {
            for row in rows.iter() {
                for action in row.iter().copied() {
                    if draw_3d_button(ui, action) {
                        calculator.press(action, now);
                    }
                }
                ui.end_row();
            }
        });
}

fn draw_3d_button(ui: &mut egui::Ui, action: KeyAction) -> bool {
    let label = action.label();
    let color = match action {
        KeyAction::Clear => Color32::from_rgb(137, 77, 187),
        KeyAction::Backspace => Color32::from_rgb(92, 91, 174),
        KeyAction::Equals => Color32::from_rgb(238, 135, 56),
        KeyAction::Add
        | KeyAction::Subtract
        | KeyAction::Multiply
        | KeyAction::Divide
        | KeyAction::Power
        | KeyAction::OpenParen
        | KeyAction::CloseParen => Color32::from_rgb(53, 125, 184),
        _ => Color32::from_rgb(53, 64, 94),
    };

    let size = Vec2::new(61.0, 48.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    let pressed = response.is_pointer_button_down_on();
    let hovered = response.hovered();
    let depth = if pressed { 2.0 } else { 5.0 };

    // 3D bottom shadow.
    ui.painter().rect_filled(
        Rect::from_min_max(
            rect.left_bottom() - Vec2::new(0.0, depth),
            rect.right_bottom() + Vec2::new(0.0, depth),
        ),
        10.0,
        color.gamma_multiply(0.38),
    );

    // Button face.
    let face_color = if pressed {
        color.gamma_multiply(0.78)
    } else if hovered {
        color.gamma_multiply(1.12)
    } else {
        color
    };

    ui.painter().rect_filled(rect, 10.0, face_color);

    ui.painter().rect_stroke(
        rect,
        10.0,
        Stroke::new(
            1.0,
            if hovered {
                Color32::from_white_alpha(80)
            } else {
                Color32::from_white_alpha(32)
            },
        ),
    );

    // Top gloss.
    ui.painter().rect_filled(
        Rect::from_min_max(
            rect.left_top() + Vec2::new(3.0, 3.0),
            Pos2::new(rect.right() - 3.0, rect.top() + 15.0),
        ),
        7.0,
        Color32::from_white_alpha(if pressed { 10 } else { 22 }),
    );

    ui.painter().text(
        rect.center(),
        Align2::centered(),
        label,
        FontId::proportional(19.0),
        Color32::WHITE,
    );

    response.clicked()
}

fn handle_keyboard(
    ctx: &egui::Context,
    calculator: &mut Calculator,
    now: f64,
) {
    let mut action = None;

    ctx.input_mut(|input| {
        for event in &input.events {
            if let egui::Event::Key {
                key,
                pressed: true,
                repeat: false,
                ..
            } = event
            {
                action = match key {
                    Key::Num0 => Some(KeyAction::Digit('0')),
                    Key::Num1 => Some(KeyAction::Digit('1')),
                    Key::Num2 => Some(KeyAction::Digit('2')),
                    Key::Num3 => Some(KeyAction::Digit('3')),
                    Key::Num4 => Some(KeyAction::Digit('4')),
                    Key::Num5 => Some(KeyAction::Digit('5')),
                    Key::Num6 => Some(KeyAction::Digit('6')),
                    Key::Num7 => Some(KeyAction::Digit('7')),
                    Key::Num8 => Some(KeyAction::Digit('8')),
                    Key::Num9 => Some(KeyAction::Digit('9')),
                    Key::Plus => Some(KeyAction::Add),
                    Key::Minus => Some(KeyAction::Subtract),
                    Key::Asterisk => Some(KeyAction::Multiply),
                    Key::Slash => Some(KeyAction::Divide),
                    Key::NumDecimal => Some(KeyAction::Decimal),
                    Key::Enter | Key::Equals => Some(KeyAction::Equals),
                    Key::Backspace => Some(KeyAction::Backspace),
                    Key::Delete | Key::Escape => Some(KeyAction::Clear),
                    Key::OpenBracket => Some(KeyAction::OpenParen),
                    Key::CloseBracket => Some(KeyAction::CloseParen),
                    _ => None,
                };
            }
        }
    });

    if let Some(action) = action {
        calculator.press(action, now);
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([920.0, 680.0])
            .with_min_inner_size([360.0, 560.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Mood Calc — Cinematic Edition",
        options,
        Box::new(|_creation_context| Box::new(MoodCalc::default())),
    )
}
